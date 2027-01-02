//! 组件工厂模块
//! 提供视图注册、组件管理、事件处理和渲染的核心功能
//! 是 UI 系统的中枢模块，负责协调视图、组件和渲染之间的关系

/// `expand_repeaters_in` 的参数包，避免长参数列表。
/// `repeater_incremental_plan` 的参数包，避免长参数列表。
/// `build_widgets_recursive` 的参数包，避免长参数列表。
struct BuildWidgetsRecursiveArgs<'a> {
    components: &'a [Component],
    layout_results: &'a [LayoutResult],
    registry: &'a mut WidgetRegistry,
    callback_handlers: &'a mut HashMap<(u64, EventType), String>,
    bindings: &'a mut HashMap<String, u64>,
    reverse_bindings: &'a mut HashMap<u64, String>,
    options_bindings: &'a mut Vec<(String, u64)>,
    attr_bindings: &'a mut HashMap<u64, Vec<(String, String)>>,
    layout_bindings: &'a mut HashMap<u64, Vec<(String, String)>>,
    dpi: f32,
    bg_map: &'a HashMap<u64, crate::component::widget::label::BgSource>,
    parent_id: Option<u64>,
}

pub struct RepeaterIncrementalPlanArgs<'a> {
    pub updates: &'a [(u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>)],
    pub old_sigs: &'a HashMap<u64, String>,
    pub old_index: &'a HashMap<u64, (u64, usize)>,
    pub new_index: &'a HashMap<u64, (u64, usize)>,
    pub enclosing: &'a HashMap<u64, (u64, usize)>,
    pub state: &'a HashMap<u64, RepeaterRenderState>,
    pub components: &'a [Component],
    pub page_size: usize,
}

struct ExpandRepeatersInArgs<'a> {
    children: &'a mut Vec<Component>,
    source: &'a ItemSource<'a>,
    repeater_state: &'a mut HashMap<u64, RepeaterRenderState>,
    parent_tag: Option<&'a str>,
    depth: usize,
    enclosing: Option<(u64, usize)>,
    changed: &'a mut bool,
    index_map: &'a mut HashMap<u64, (u64, usize)>,
    enclosing_map: &'a mut HashMap<u64, (u64, usize)>,
    items_log: &'a mut HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>>,
}

pub struct RegisterDialogInnerBindingsArgs<'a> {
    pub components: &'a [Component],
    pub bindings: &'a mut HashMap<String, u64>,
    pub reverse_bindings: &'a mut HashMap<u64, String>,
    pub options_bindings: &'a mut Vec<(String, u64)>,
    pub callback_handlers: &'a mut HashMap<(u64, EventType), String>,
    pub attr_bindings: &'a mut HashMap<u64, Vec<(String, String)>>,
    pub layout_bindings: &'a mut HashMap<u64, Vec<(String, String)>>,
    pub include_click: bool,
}

use std::sync::Arc;
use std::sync::{Mutex, RwLock};
use std::collections::{HashMap, HashSet};
use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicU64, Ordering};
use huiyu_gui_ui::tree::tokenizer::{Component, AttrValue};
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::attr_enum::{Direction, KeywordEnum};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::{WidgetRegistry, create_widget};
use crate::ui::view::View;
use crate::event::callback::CallbackHandler;
use crate::event::{EventType, Event, Shortcut};
use async_trait::async_trait;
use tokio::sync::Mutex as AsyncMutex;
// Phase 2 · D3：渲染侧让路锁（try_lock）的守卫类型，见 [`WidgetFactory::lock_for_render`]。
use tokio::sync::MutexGuard as AsyncMutexGuard;
// [未使用] use tracing::{debug, info};

/// 视图 ID 计数器（全局原子计数器）
static VIEW_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// 启动期「孤儿视图」的 `on_create()` 延后投递表（advice #31）。
///
/// 四端 `load_ui` 先经 `create_view` 建出共享模型、再经 `register_startup_orphan_view`
/// 注册一棵**仅供取 `ViewRef` 的孤儿组件树**；随后 `resumed` 会 `remove_orphan_view`
/// 扔掉孤儿树，并用同一个 `ViewRef` 为真正渲染的窗口另建 `ViewInfo`。
/// 若 `on_create()` 在孤儿树上执行，其中所有 `global_api::with_*_by_id` 命令式调用
/// 都只落到即将被销毁的孤儿注册表（Tab 动态页等无声明式通道的控件态永久丢失）。
/// 因此启动孤儿入口**不调用 `on_create`**，只把 `(孤儿 view_id, ViewRef 指针, ViewRef)`
/// 暂存于此；当 `register_view_with_components_and_view_ref` 收到同一个 `ViewRef` 时，
/// 在真正窗口视图注册完毕后从此表取走并只调用一次 `on_create()`。
/// 这样 `on_create()` 恰好执行一次，且命中最终窗口的组件树，也避免孤儿/窗口双次执行副作用。
static PENDING_STARTUP_ON_CREATE: std::sync::Mutex<Vec<(ViewId, usize, ViewRef)>> =
    std::sync::Mutex::new(Vec::new());

/// 视图 ID 类型别名
pub type ViewId = u64;

/// 视图引用类型（线程安全的异步互斥锁包装）
pub type ViewRef = Arc<AsyncMutex<Box<dyn View>>>;

/// 一次**回调本体**的可装箱 future 形态。
///
/// 为何需要单独一个别名：派发末端现在有三条分支（宿主成员方法 / 进程级共享实现 /
/// 宏的 `_ =>` 兜底臂），三条分支返回的 future **具体类型不同**，必须先装成同一个
/// `dyn Future` 才能写成一个 `let`。`Send` 维度随目标切换，与 [`crate::platform::BoxFuture`]
/// 和 `async_trait` 的 cfg 口径逐字一致（wasm 的 `?Send` 回调可 await web-sys 的 !Send future）。
#[cfg(not(target_arch = "wasm32"))]
type CallbackBody<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'a>>;
#[cfg(target_arch = "wasm32")]
type CallbackBody<'a> = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + 'a>>;



// ========== 渲染作用域 ==========

// 当前正在被渲染的 `(view_id, window_id)`；`-1` 表示该层未知。
//
// 存在的理由：`Button::render called: x=1420, y=229, …, label='删除'` 与另一块里的
// `label='导出'` 报了**完全相同的矩形**（它们分属两个不同 view 的
// `Rendering tree for view N`），而日志行自身不带 view id ⇒ 拼在一起看就像「两个按钮重叠」，
// 对自动化点击是真实风险（误点「删除」直接改数据）。此前只有块头那一行带 id。
//
// 为何记在 thread_local 而不是 `Render` 上：渲染入口分散（整树 / 增量脏件 / 常驻层 rail /
// overlay / 通知），逐个改签名要波及全部后端；而 `Render` trait 属 graphics 层，本就不该
// 知道 view 概念。渲染全程跑在同一线程（主线程 / UI 循环线程），故 thread_local 足够。
// 嵌套安全：守卫 `Drop` 时恢复前值 ⇒ 常驻层与子树渲染完自动回落到宿主 view。
// （本段故意用 `//` 而非 `///`：宏调用前的 doc 注释会被 rustdoc 丢弃并报 unused_doc_comments。）
thread_local! {
    static RENDER_SCOPE: std::cell::Cell<(i64, i64)> = const { std::cell::Cell::new((-1, -1)) };
}

/// [`enter_render_scope`] 的 RAII 守卫：离开作用域（含 `?`/panic 展开）即恢复上一层读数。
pub struct RenderScopeGuard {
    prev: (i64, i64),
}

impl Drop for RenderScopeGuard {
    fn drop(&mut self) {
        RENDER_SCOPE.with(|c| c.set(self.prev));
    }
}

/// 进入一段渲染作用域，返回守卫。两个参数都可传 `None` 表示「本层拿不到」，
/// 日志对应位置打 `-`（宁缺毋假：把未知渲染成 `view=0` 会造出一个看似合法的错误归属）。
#[inline]
pub fn enter_render_scope(view_id: Option<ViewId>, window_id: Option<u64>) -> RenderScopeGuard {
    let next = (
        view_id.map(|v| v as i64).unwrap_or(-1),
        window_id.map(|w| w as i64).unwrap_or(-1),
    );
    let prev = RENDER_SCOPE.with(|c| c.replace(next));
    RenderScopeGuard { prev }
}

/// 当前渲染中的 view id（非渲染上下文调用返回 `None`）。
#[inline]
pub fn current_render_view() -> Option<ViewId> {
    RENDER_SCOPE.with(|c| {
        let v = c.get().0;
        if v < 0 { None } else { Some(v as ViewId) }
    })
}

/// 拼成日志用前缀串 `view=3 window=1`（未知位打 `-`）。
///
/// 只应在 `tracing::debug!` 等宏的**实参位置**调用：宏展开把实参求值放在 callsite 启用判定
/// 之内，故日志级别关掉时一次分配也不会发生（本函数在每帧每组件都会被引到）。
#[inline]
pub fn render_scope_tag() -> String {
    let (v, w) = RENDER_SCOPE.with(|c| c.get());
    format!(
        "view={} window={}",
        if v < 0 { "-".to_string() } else { v.to_string() },
        if w < 0 { "-".to_string() } else { w.to_string() }
    )
}

/// [`WidgetFactory::dispatch_event_status`] 的返回值：回报本次派发**走到了哪一步**。
///
/// 为什么需要三态而不是 [`WidgetFactory::dispatch_event`] 那个 `bool`（命中与否）：Phase 2 起
/// 路由命中即入队，`true` 只代表「已受理」，回调体还没跑。调用点若照旧在 `true` 之后立刻做
/// `sync_view_data` + 渲染，做的全是**回调前**的状态——白花一次整表数据回灌（并把目标组件标脏，
/// 逼出一帧陈旧重绘），而回调后的终态本就由任务收尾负责
/// （见 `app::callback_pump::run_round`）。故泵侧那步收尾只该在
/// [`DispatchOutcome::RanInline`]（无 TaskOps 槽位的串行兜底，回调已就地跑完）时保留。
#[derive(Debug)]
pub(crate) enum DispatchOutcome {
    /// 该件未注册此事件的回调（调用方据此决定是否继续冒泡）。
    Miss,
    /// 已入该视图的 FIFO（或已为其起任务），回调体**尚未**执行完。
    Enqueued,
    /// 平台未注入 [`TaskOps`](crate::platform::TaskOps) 槽 → 回调（含收尾）已在本调用内串行跑完。
    RanInline,
}

/// 单个 Repeater 的展开记账，供按 index 增量复用。
///
/// 存在理由：Repeater 的委托模板母版常驻在 Repeater 锚点节点的 children 里（未烘值），
/// 每次展开需要「按序号稳定 id」——长度 3→5 时前 3 项应复用旧注入节点（保留其 id，使
/// 事件回调、聚焦、后续按 id 的增量重绘不至整批错位），只在尾部增删。若每次从母版重新
/// `assign_new_ids`，全部 id 都会翻新，序号复用无从谈起。故把每份注入项的**骨架**（已换发
/// id、但仍保留 `{{字段}}` 未烘值形态）快照在此；展开时从骨架 clone 再烘当前项值（骨架恒
/// pristine，可反复重烘）。
#[derive(Default, Clone)]
pub struct RepeaterRenderState {
    /// 每个注入项的骨架（已 `assign_new_ids`、未烘值），下标即 item index。
    pub slots: Vec<Vec<Component>>,
    /// 上一次展开实际构建所用的变更签名（项数 + 各项被模板引用字段的值拼接）。
    /// 与本次一致时跳过整树重建——否则每次点击驱动的 `sync_view_data` 都会重排稳定的 Repeater。
    pub signature: String,
    /// 最近一次展开的数据项快照（Arc 复用）。整树重建会清空 Repeater widget 实例的内部 items，
    /// 故事件回调反查「该项字段值」改读本快照，与 widget 生命周期解耦。
    pub items: Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>,
    /// 委托模板静态分析缓存：模板引用到的字段名（`index` 除外，字典序）。
    ///
    /// 模板来自静态 DSL，视图生命周期内不变；每轮 sync 重走一遍模板纯属白付
    /// （128 卡场景下每轮都要重建 BTreeSet + 字符串）。故首次展开时算一次并记在这里。
    pub fields: Vec<String>,
    /// 模板是否含更内层 `Repeater`（含内层时外层签名覆盖不到内层数据，禁用快路径）。
    pub nested: bool,
    /// `fields` / `nested` 是否已分析（首次展开前为 `false`）。
    pub template_scanned: bool,
}

/// Repeater 展开时的数据源上下文：顶层与嵌套内层走两套解析路径。
///
/// - [`ItemSource::View`]：顶层——按 Repeater 源组件 id 从 [`WidgetFactory::sync_view_data`] 预取的
///   `update_map` 取视图 `Vec` 字段数据。
/// - [`ItemSource::Outer`]：内层——按 `model` 字段名就地读「外层当前项」的子列表（无需锁）。
enum ItemSource<'a> {
    View(&'a HashMap<u64, &'a [std::sync::Arc<dyn crate::component::widget::list::ListItemData>]>),
    Outer(&'a std::sync::Arc<dyn crate::component::widget::list::ListItemData>),
}

/// 一轮 Repeater 展开的**槽位差分**产物：`created / survivor / removed` 三列 + 两份自检。
///
/// 存在理由（M106·B）：增量建件要回答的不是「哪些行的值变了」，而是**哪些 id 该新建、哪些 id
/// 上一轮就活着、哪些 id 已随旧树消失**。左右两集同取 `ViewInfo.repeater_item_index`
/// （`id → (repeater_id, item_index)`，登记注入项的**全部后代**），而这张表每轮展开都是新建、
/// 建件后才整体覆盖回 `ViewInfo` ⇒ 展开前读到的天然就是上轮注入全集，不必另存快照。
///
/// ⚠ 算法是**集合比 + `index_aligned` 自检**，而不是「按槽数算一个前缀长度」：后者等于把今天
/// 「前缀保号 + 尾部增删」这条复用策略硬编码进 diff。一旦复用策略改成按业务 key（G7/G8 方向），
/// 整体位移就会被静默算成保号，增量路径据此把 widget 复用给错行——画面不报错，只是数据串门。
///
/// ⚠ 本结构**刻意不接线、也不加 `#[allow(dead_code)]` 消音**：那条未使用警告就是 C 的待办标记。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RepeaterDelta {
    /// 本轮新出现的注入 id（右有左无）：C 侧走全路径建件并登记四张绑定表。
    pub created: Vec<u64>,
    /// 两侧都在的 id。⚠ 它**只代表 id 层面可复用**——件表里有没有实例要 C 用 `registry.get(id)`
    /// 复核，内容有没有变更要 A 的烘值指纹才知道（口径见 `WidgetFactory::diff_repeater_slots`）。
    pub survivor: Vec<u64>,
    /// 左有右无的 id：C 侧摘 registry 条目与 attr/options/layout/data 四张绑定表登记。
    pub removed: Vec<u64>,
    /// 右集里每个 id 落在哪一槽（`id → item_index`）。建完件要把骨架补记回 `repeater_state.slots`，
    /// 本表让 C 无需重扫组件树就能定位行位（`removed` 不在此表内——右集已无其踪迹）。
    pub slot_of: HashMap<u64, usize>,
    /// 右集是否仍与左集**逐槽对齐**：任一 survivor 换了槽位、或右集自身不自洽（同 id 出现在两处）
    /// 即置 `false`。调用方见此必须整轮回落全量，不得按本 diff 增量建件。
    pub index_aligned: bool,
    /// **M106·X1**：锚点所在的**直接父宿主**节点 id（仅 `ScrollView`；`None` = 锚点不在任何宿主内层）。
    ///
    /// 由闸门判据⑧ 沿祖先链算出后随差分交下来，C 据此决定走不走「通知宿主」那条腿（见
    /// `Self::build_widgets_incremental_for_view_sync`）。放进本结构而不是让 C 自己重算，是因为
    /// 「能不能增量」与「怎么落地」必须是**同一个判定**的两半：两处各自 `find_host_chain` 一旦漂移
    /// （一边收表、一边不收），出来的不是慢一点的等价画面，而是两档不等价的画面。
    /// ⚠ 只由闸门填充：绕过闸门手造一个 `RepeaterDelta` 的调用方拿到的是 `None`，即「按顶层件表做」。
    pub host: Option<u64>,
}

/// [`WidgetFactory::repeater_incremental_plan`]（M106·D）一次树遍历集齐的**三个拒因位**。
///
/// 为什么折成结构体而不是几个早退的 `bool`：注入子树与模板母版是**两批不同的节点**（前者已烘值、
/// 后者绑定原样都在），两类判据各自递归、最后合并，一趟树遍历就够，不必为每条判据各走一遍。
///
/// **M106·X2b 起本表只剩两位**：原第三位 `uncovered_binding`（⑤b/⑤c）随「模板布局族 / 四张伪类表带行
/// 绑定」改由 C 的 [`WidgetFactory::reconcile_style_churn`] 整行原地重建而撤销 —— 那条判据是「增量档
/// 推不动这批属性」的止血，如今止血变成了正治，拦下它反而白付一整页重建。
#[derive(Default)]
struct GateHits {
    /// 闸门④⑥：子树里有浮层宿主 tag（`is_floating_component`）或 B 通道自定义组件。
    host_or_custom: bool,
    /// 闸门⑤：**已烘值**的注入节点上仍残留绑定形态 ⇒ 本轮还得走视图级绑定重放（RE-SYNC）。
    residual_binding: bool,
    /// 闸门⑧b（**M106·X1 新增，只在宿主轮次累加**）：行子树里又出现任一内层宿主 tag。
    ///
    /// 与锚点自己住进宿主（判据⑧）不是一回事：那批件的实例在宿主账上，复用臂
    /// （`ScrollView::reuse_or_build`）命中后只刷矩形 + 补推烘值，**不会换它的 `content_template` 快照**
    /// ⇒ 行里那个嵌套宿主永远画的是上一轮的行集。全量档重造宿主、快照跟着换新，两档就此分叉（判据 3 红）。
    /// 故宿主轮次一律拒这类行；锚点不在宿主时本位恒 `false`（行里嵌 `ScrollView` 照旧合法，
    /// 宿主由全量档重建，语义与改造前逐字相同）。
    inner_host: bool,
}

/// **M106·X2b**：一个节点的**样式面**指纹 —— 增量档判「这一行要不要原地重造」的唯一依据。
///
/// 与 A 阶段那张指纹账（`widget_trait.rs` 的 `BakedFingerprint`）的分工：后者管「survivor 的哪些值能经
/// `set_attr` 文本口重推」，本表专管它**覆盖不到**的那一批 —— 布局族里既非几何轴亦非可见性轴的那些键
/// （`padding*`/`margin*`/`space`/`gap`/`weight`/`min_*`/`max_*`/`opacity`，见
/// [`WidgetFactory::is_style_axis_attr`]）加上**四张伪类表的全部键**。前一组被 `is_non_attr_channel_key`
/// 整族排除在属性通道外，后一组 `baked_attrs_of` 根本不看（只读根表）；`opacity` 更是全局表 `ALPHA_OWN`
/// 的私有账。于是行数据一改它们，survivor 腿**注定画不出新值**，唯一与全量档等价的落点就是重造这一行。
///
/// 为什么存 [`AttrValue`] 而不是像 `BakedFingerprint` 那样存文本：本表要比的是**烘完的字面值本身**，
/// `Number(0.0, None)` 与 `String("0")` 折成文本会撞成同一个串（那边是靠先折算单位才没踩这类歧义），
/// 而 `AttrValue` 自带 `PartialEq`，直接比就是逐变体、逐数值比，不必再造第二套折算口径。
///
/// ⚠ 键必须带**表序号前缀**（`0:` = 根属性表，`1..4` = hover / clicked / pressed / active）：五张表各自
/// 是 `HashMap`，同名属性可以同时出现在两张表里，不带前缀就会互相覆盖，把「伪类里改了值」读成没改。
type StyleFingerprint = Vec<(String, AttrValue)>;

///  一轮装载决策的产物：要把哪个 `Loader` 改成什么装载态。
///
/// 为什么折成结构体而不是让 [`WidgetFactory::sync_loaders`] 直接改树：求值必须持视图锁、
/// 改树必须持注册表锁，两者**不能叠**（`build_widgets_for_view_sync` 内部会 `try_lock`
/// 同一个 `view_ref`，叠着持就把它自己的回注阶段跳掉了）。于是中间必须有一份可搬出锁外的
/// 决定记录 —— 这与 Repeater 的 `updates` 入参是同一个结构性理由。
struct LoaderChange {
    id: u64,
    /// 目标装载态（同时决定 `loader_settled` 怎么写）。
    outcome: LoaderOutcome,
    /// 待挂片段（仅 [`LoaderOutcome::Mount`] 用，其余恒空）。
    nodes: Vec<Component>,
    /// 本轮**边沿**要派发的回调名（`on-loaded` / `on-unloaded`）。
    ///
    /// 换源只派 `on_loaded`：这两个回调描述的是「这块界面出现/消失了」，不是「挂的是哪一份」；
    /// 换源期间界面一直都在，硬派一次 unloaded→loaded 反而让业务以为整块被撤过。
    /// 判据与口径写进 `documents/zh/loader.md`。
    on_loaded: Option<String>,
    on_unloaded: Option<String>,
}

/// `LoaderChange` 的目标装载态。三态而不是「挂/不挂」两态，是为了让**失败**留下明确的账：
/// 记成 `Failed(source)` 之后同一个坏源不会再重试读盘（判据 5），换源才会再试。
enum LoaderOutcome {
    /// 挂上 `source` 这一份（含换源：旧内容由 `nodes` 整体顶掉）。
    Mount { source: String },
    /// `active` 翻假 ⇒ 清空子树并摘除装载结论。
    Unmount,
    /// 装载失败 ⇒ 清空子树并记失败。撤下旧内容是**故意**的：留着就是「屏幕显示上一份、
    /// 账上写这一份」的半旧态（口径同 [`WidgetFactory::apply_rail_visible_expr`] 的「求值失败
    /// 绝不下发半旧值」），而 Loader 自身仍按声明尺寸占位，视觉上是「等它加载」而非「凭空少一块」。
    Failed { source: String },
}

/// 一轮**属性绑定重放**的记账结果（落地， 复用同一形状）。
///
/// 存在的理由：A0 要先量出「全量重放里有多少是白付的」，才能决定 B 组（字段级最小回灌）值不
/// 值得做、做到哪一档。两个计数都只在 `HYGUI_PERF` 门内累加，门关时恒 0（不取样，见
/// [`crate::common::perf::now_opt`] 的同一条铁律）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReplayOutcome {
    /// 实际下发的绑定条数（值有变化，或该属性本就没有 memo 记录）。
    pub calls: u64,
    /// 同值短路的绑定条数（memo 命中 ⇒ `set_widget_attr` 只下发不标脏）。
    /// 求值失败而**整条跳过**（缺字段 / 表达式诊断）的不计入此处 —— 那类连 `set_widget_attr`
    /// 都没调用，算进「短路」会把仪表读数虚高。
    pub skipped: u64,
}

/// 一轮回调的**分段耗时**读数，供 `app::callback_pump::run_round` 汇总成单行 `perf|callback`。
///
/// 为什么要把数据交回调用方在这里记账，而不是 `invoke_callback` 自己打印（改造前的形态）：
/// 收尾三段里的 ③ `sync_view_data` 本就发生在 `invoke_callback` **返回之后**，落在计时窗之外
/// ——这正是 A0 立项要修的盲区（「回灌到底占收尾成本多少」此前无法回答）。把三段读数折成一个
/// 结构体、由 `run_round` 补上第四段再统一输出，四栏才能落在**同一行**上供 grep 聚合。
#[derive(Debug, Default)]
pub(crate) struct CallbackRound {
    /// 回调本体墙钟（us）。⚠ 该取样**不进门控**（慢回调护栏必须默认可见，见 perf 模块头）。
    pub cb_us: u128,
    /// 回调本体的 CPU 占比片段（`,cpu=..,cpu%=..,scope=..`；门关为空串）。
    pub cb_cpu_extra: String,
    /// 回调体让出次数（慢回调护栏判据）。
    pub yields: usize,
    /// ① 属性绑定重放墙钟（us，门关为 0）。
    pub attr_us: u128,
    /// ② 布局绑定重放墙钟（us，门关为 0）。
    pub layout_us: u128,
    /// ① 的下发/短路计数。 起回调收尾走最小重放，故此处装 [`MinReplay`]
    /// （其 `calls/skipped` 与 [`ReplayOutcome`] 同口径，可与全量读数直接对比）。
    pub replay: MinReplay,
    /// L3 限流早退：本轮**没有**跑回调，`perf|callback` 不该输出这一行（否则与
    /// `callback.throttled` 重复计数，污染按节点名的聚合）。
    pub throttled: bool,
}

impl CallbackRound {
    /// 限流早退的占位读数（全部为 0，且带「别记账」的显式标记）。
    fn throttled() -> Self {
        Self {
            cb_us: 0,
            cb_cpu_extra: String::new(),
            yields: 0,
            attr_us: 0,
            layout_us: 0,
            replay: MinReplay::default(),
            throttled: true,
        }
    }
}

///  字段倒排索引的一项：某个字段被绑到了哪个组件的哪个属性上。
///
/// 第三列存**绑定原文**而不是省掉它：最小重放要知道「这条绑定怎么求值」才能下发值
/// （`{{w * 0.6}}` 与裸 `w` 落到同一个 `(widget, attr)` 上结果是 60 与 100 的差别）。
/// 回表去 `attr_bindings` 反查原文要扫全表，而多存一份短字符串只在建表时付一次
/// ——建表每视图一生只几次，回放每轮都要读。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BoundAttr {
    /// 目标组件 ID
    pub widget_id: u64,
    /// 目标属性名（与 `attr_bindings` 里同一条的写法一致，不做二次归一）
    pub attr: String,
    /// 绑定原文（裸字段名 / `{{表达式}}` / 反引号模板），交给 [`WidgetFactory::eval_binding_expr`]
    pub expr: String,
    /// `true` = 来自 `layout_bindings`：该字段参与「有没有变」的判定（B3 的前置门），
    /// 但**不经 [`set_widget_attr`] 下发** —— 布局属性由 locate 在组件构建前消费，
    /// 走 ② 的独立通道（`apply_layout_bindings`），在此下发等于绕过重排。
    ///
    /// [`set_widget_attr`]: crate::component::widget::widget_trait::WidgetRegistry::set_widget_attr
    pub layout: bool,
}

///  最小重放的一轮读数。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MinReplay {
    /// 实际下发的绑定条数（与 [`ReplayOutcome::calls`] 同口径，可直接对比降幅）。
    pub calls: u64,
    /// 短路的绑定条数：字段值未变而**整条跳过**的，加上门内 memo 命中的。
    pub skipped: u64,
    /// 下发了但**被控件拒收**的条数（`calls` 的子集，当前只有编辑态护栏会拒）。
    ///
    /// **advice §8.1**：拒收等于「没送达」——这些字段的求值快照必须**不推进**，
    /// 否则模型下次改回同一个值时会因为「快照说推过了」而整条跳过，框内永久停在旧值。
    pub refused: u64,
    /// `false` = 本轮一条都没推（渲染让路 / 重入降级）⇒ 快照未动，调用方须按「未知」
    /// 退回全量语义（`changed_layout` 此时不可信）。
    pub applied: bool,
    /// 本轮是否有**被布局绑定引用的字段**发生变化（B3 的前置门）。
    /// 保守口径：只要有一条变化字段挂在布局绑定上就为 `true`。
    pub changed_layout: bool,
}

/// 视图信息结构体
/// 存储一个视图的完整信息，包括组件树、布局结果、回调绑定等
/// 已应用的布局快照：`(属性覆盖表, 窗口宽, 窗口高)`。
pub type AppliedLayout = (HashMap<u64, Vec<(String, String)>>, u32, u32);
/// 重建后 survivor 分类：`(可复用 id, 待重建 id, 宿主内层 id)`。
type RebuildSurvivorIds = (Vec<u64>, Vec<u64>, Vec<u64>);
/// 定位结果：`(布局列表, 可选的 persistent inset)`。
type LocateContentResult = (Vec<huiyu_gui_ui::tree::locate::LayoutResult>, Option<(f32, f32, f32, f32)>);
pub struct ViewInfo {
    /// 视图唯一标识符
    pub id: ViewId,
    /// 视图类型名称
    pub view_name: String,
    /// UI 布局名称
    pub ui_name: String,
    /// 解析后的组件树（运行期会被布局绑定 / Repeater 展开逐轮烘值）
    pub components: Vec<Component>,
    /// 视图首次解析时的原始组件树（未经布局绑定与 Repeater 烘值）。
    /// 供浮层宿主（Dialog 等）在显式打开时重建内容子件，避免把上一轮展开的字面值带入新一轮。
    pub original_components: Vec<Component>,
    /// 布局计算结果列表
    pub layout_results: Vec<LayoutResult>,
    /// 组件注册表
    pub widget_registry: Arc<Mutex<WidgetRegistry>>,
    /// 视图的运行时引用
    pub view_ref: Option<ViewRef>,
    /// 内容视图的所属窗口；不依赖窗口 Mutex 的反查，重排持锁时仍可确定归属。
    pub owner_window: Option<u64>,
    /// 事件回调处理器映射表：(widget_id, event_type) -> handler_name
    pub callback_handlers: HashMap<(u64, EventType), String>,
    /// 数据绑定映射：字段名 -> 组件 ID
    pub bindings: HashMap<String, u64>,
    /// 选项绑定映射：[(字段名, 组件 ID)]（用于 Select/List/Tree/Table 组件）
    /// 用 Vec 而非 HashMap：允许多个组件绑定同一字段（如页内两个 Select 共用 {{options}}）。
    pub options_bindings: Vec<(String, u64)>,
    /// 属性绑定映射：组件 ID -> [(属性名, 字段名)]
    /// 记录每个 widget 的哪些属性绑定了哪个字段，用于 View→Widget 数据推送
    pub attr_bindings: HashMap<u64, Vec<(String, String)>>,
    /// 布局属性绑定映射：组件 ID -> [(布局属性名, 表达式)]
    /// 记录 width/height/padding/margin/x/y/weight 等**布局类**属性的 `{{}}` 绑定，供
    /// [`WidgetFactory::apply_layout_bindings`] 在模型变化时解析取值、写回组件属性树并重跑
    /// locate 重排。与 `attr_bindings` 分离：布局属性由 locate 在组件构建前消费，走
    /// `set_widget_attr` 只改控件自身矩形、不会重排兄弟/父容器，故须独立通道。
    /// 与 attr_bindings 不同，本表**不随组件重建清空**（写回后组件属性已变具体值、
    /// 不会再被识别为绑定），故为布局绑定的唯一真源，跨 resize/重建保留以便再解析。
    pub layout_bindings: HashMap<u64, Vec<(String, String)>>,
    /// 上一次 [`WidgetFactory::apply_layout_bindings`] 实际应用的布局绑定解析值 + 当时的窗口尺寸。
    /// 用于变更检测：解析值与窗口尺寸均未变时跳过「整树重建」——否则每帧回调（如常驻帧 tick）
    /// 后都会触发一次全量重排/重建，造成严重性能损耗与交互态抖动。
    pub applied_layout: Option<AppliedLayout>,
    ///  **字段倒排索引**：字段名 → 绑它的 (组件, 属性, 原文) 列表。
    ///
    /// 与 `attr_bindings`/`layout_bindings` 的关系是**派生**，不是并列维护：本表由
    /// [`Self::ensure_attr_index`] 从两张绑定表一次性算出，四处登记点无需感知它的存在
    /// （Roadmap B1 的「建表点与失效点必须成对」据此落成一个建表点 + 三个失效点，
    /// 而不是八个各自维护的入口 ⇒ 漏一处即「属性推给已销毁 widget」的静默 bug）。
    /// 求值口径与 [`WidgetFactory::eval_binding_expr`] 同源，字段抽取用
    /// `huiyu_gui_ui::tree::interp::bound_fields`（三形态：裸字段 / `{{表达式}}` / 模板）。
    pub(crate) field_attrs: HashMap<String, Vec<BoundAttr>>,
    ///  全部被引用的标量字段名（= `field_attrs` 的键集，判据 3 的对照面）。
    /// 单列一份是为了让「视图到底绑了哪些字段」在读锁内一次可查，不必再克隆键集。
    pub(crate) bound_scalar_fields: HashSet<String>,
    ///  上次求值快照：字段名 → 上次**推送之后**的字段值。
    ///
    /// `None`（键存在但值为 `None`）= 该字段取不到（视图没这个字段）；
    /// **键不存在** = 本轮之前没观测过 ⇒ 最小重放必须当作「已变化」推一次。
    /// 这条区分是判据 5（最小重放 ≡ 全量重放）成立的关键：首轮没有快照 ⇒ 全推。
    /// ⚠ 让路（`lock_for_render` 失败）时绝不写快照——写了就等于把「没推」固化成「已推」。
    pub(crate) field_stamp: HashMap<String, Option<String>>,
    ///  派生索引是否已与两张绑定表对齐。
    ///
    /// 默认 `false` ⇒ 新建视图 / 搬表之后都会在下一次最小重放前重建（自愈优先于省事）。
    pub(crate) attr_index_ready: bool,
    ///  advice #56：属性选择器依赖的运行期 `{{}}` 求值覆盖层（widget_id → 属性名 → 字面值）。
    ///
    /// 只参与选择器匹配与换肤重放，**绝不写回 `components`**；否则 `data-status: {{data_status}}`
    /// 会被冲成静态串，`apply_layout_bindings` 整树重建重登 `attr_bindings` 时该绑定永久丢失。
    /// 按 widget_id 建键（DSL 组件 id 稳定），故跨整树重建保留；摘件时按 id 清理。
    pub(crate) runtime_selector_attrs: huiyu_gui_ui::tree::style::RuntimeAttrOverrides,
    ///  advice #56：最近一次按运行期选择器覆盖层推给活件的样式值（widget_id → 样式键 → 值）。
    /// 局部样式重算以此作 diff 基线而非 `view.components`——后者保留原始 `var(--token)` /
    /// `{{}}` 形态、不含运行期命中结果，直接当基线会让「err → ok」这类回落零 diff。
    pub(crate) runtime_style_applied: HashMap<u64, HashMap<String, String>>,
    ///  上次重建绑定索引时的 `style_tokens_version()`（换肤时用于作废旧 token 绑定快照）。
    pub(crate) token_stamp: u64,
    ///  **增量建件（M106·C）的烘值指纹账**：`widget_id → 上次推给该件的字面属性集`。
    ///
    /// 为何必须跨轮存下来：`survivor` 的实例从头到尾没被销毁，要判断“这轮的重烘是不是白付”，
    /// 只能拿**上一轮推过的值**跟当前已烘完毕的组件树比（ [`apply_baked_attrs_if_changed`] 的 `prev` 入参）。
    /// 不存会怎样：`prev = None` 被判为“可能变过”⇒ 每轮无条件重推，而 `Image::set_src` /
    /// `Button::set_icon` 这类**方法型 setter** 同值重推并不幂等（清解码缓存 / 起重解码线程），
    /// 直接还原成“A 阶段单测钉住的那张图一闪一闪”。
    ///
    /// 只在增量路径读写；整树重建把所有实例换成全新对象后本表一律作废（清空即可，下轮首碰
    /// 按 `prev = None` 多推一次——而刚重建完的实例本来也是冷的，不亏）。
    ///
    /// [`apply_baked_attrs_if_changed`]: crate::component::widget::widget_trait::apply_baked_attrs_if_changed
    pub(crate) baked_fingerprints: HashMap<u64, Vec<(String, String)>>,
    /// 保存 List 组件的数据（用于 resize 重建后恢复）
    /// 存储 Arc&lt;dyn ListItemData&gt; 保留原始类型信息，恢复时调用原始类型的 clone_any()
    pub list_data_cache: HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>>,
    /// 保存 Tree 组件的数据（用于 resize 重建后恢复）
    pub tree_data_cache: HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>>>,
    /// 保存 Table 组件的数据（用于 resize 重建后恢复）
    pub table_data_cache: HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::table::TableItemData>>>,
    /// 每个 Repeater 的展开记账（注入项骨架 + 变更签名），供按 index 增量复用。
    pub repeater_state: HashMap<u64, RepeaterRenderState>,
    /// 注入子 widget_id → (repeater_id, item_index)：供事件回调反查「点的是第几项/该项数据」。
    /// 登记时包含注入项的**全部后代** id（点按钮落在后代节点上也能反查到所属项）。
    /// 嵌套时为**就近**（最内层）Repeater 的 (rid, item_index)。
    pub repeater_item_index: HashMap<u64, (u64, usize)>,
    /// 内层 Repeater id → (外层 Repeater id, 外层 item_index)：嵌套时记录每一层 Repeater 的
    /// 直接外层归属，供 `repeater_context_path` 从就近 rid 逐层上溯还原 outer→inner 完整链。
    pub repeater_enclosing: HashMap<u64, (u64, usize)>,
    /// 每一层 Repeater（含嵌套内层）本轮展开的数据项快照：`repeater_id → items`。
    /// 与 `repeater_item_index`/`repeater_enclosing` 同步重建（不跨轮累加、无泄漏）；
    /// 供 `repeater_item_field` 按就近 rid 反查内层项字段（顶层另有 `repeater_state.items` 可回退）。
    pub repeater_items: HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>>,
    /// GridView 真实件档（`delegate-mode: widgets`）注入单元的**数据下标**反查表：
    /// `widget_id → (grid_id, 源数据下标)`。登记范围与 `repeater_item_index` 同口径——注入项的
    /// 全部后代都进表，故点到卡片里的 Button 也能反查「这是第几项」。
    /// 与 Repeater 那张表分开：两套注入可以同页共存，混在一张表里就只能靠 id 空间不重叠来赌。
    pub grid_item_index: HashMap<u64, (u64, usize)>,
    /// 每个真实件档网格「当前组件树里实际注入着什么」的账：`grid_id → (start, end, 数据签名)`。
    ///
    /// **必须记在 ViewInfo 上而不是记在 widget 里**：`build_widgets_for_view_sync` 每次都造一批全新
    /// 控件实例，记在实例上的窗口/签名会随旧实例一起丢弃，于是「刚烘完的账」在下一帧读回来永远是
    /// 空的 ⇒ `sync_action` 每帧都判成 `Rebake` ⇒ 每帧一次整树重建（比自绘档卡得多，且永不收敛）。
    /// 本表跨重建存活；widget 侧的 `injected_window` 只用来回答「这份实例是否已被工厂接管」。
    pub grid_baked: HashMap<u64, (usize, usize, String)>,
    ///  每个 Loader 的装载结论：`loader 组件 id → 已挂载/已失败的来源`。
    ///
    /// 记在视图上而不是记在 `Loader` 控件里，是因为控件实例会被每一次整树重建丢弃重造；
    /// 换源、幂等、失败不重复读盘三条判据都只比这一个来源串（见 `loader::LoaderSettled`）。
    /// 卸载即整条摘除 ⇒ 表大小恒等于「当前活跃 Loader 数」，不随装卸次数增长（判据 2）。
    pub loader_settled: HashMap<u64, crate::component::widget::loader::LoaderSettled>,
    ///  已投递读取、正在等 [`LoaderLoaded`](crate::event::event::UiMessage::LoaderLoaded)
    /// 回投的 Loader：`loader 组件 id → 当次发起装载的来源串`。
    ///
    /// 它是「仍在期待」的**唯一权威位**：回投到达时只比这一条（`id` 在不在、来源串对不对），
    /// **不**去拿视图锁复核模型——UI 泵上 await 视图锁正是停摆的形态。
    /// 值里为什么要带来源串而不只是一个 id 集合：`source` 是绑定时，一轮在途还没落地、
    /// 下一轮已经换成另一个源。只记 id 的话，旧源的结果会被当成「正期待的那个」照挂，
    /// 而新源的请求又被 id 挡住不再发起 ⇒ 停在错的那一份上。按源比对待：不匹配即整包丢弃、
    /// 且**保留**在途登记（新源仍在等），两条请求各自收敛，不会互相顶掉。
    /// `sync_loaders` 见到 `active` 翻假会摘除本条 ⇒ 迟到的结果自然作废。
    pub loader_pending: HashMap<u64, String>,
    /// 是否已完成首次渲染
    pub first_render_done: bool,
    /// 窗口宽度
    pub window_width: u32,
    /// 窗口高度
    pub window_height: u32,
    /// DPI 缩放因子
    pub dpi: f32,
}

impl ViewInfo {
    /// 创建新的视图信息（基础版本）
    pub fn new(id: ViewId, view_name: String, ui_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>, widget_registry: Arc<Mutex<WidgetRegistry>>) -> Self {
        // 此刻的 `components` 已过构建期结构性 pass、尚未被 Repeater 展开或布局绑定烘值：
        // 正是 Dialog 显式打开时重建内容子件所需的原始 DSL 模板。
        // 同步把其中的 Dialog 宿主按主注册表 id 登记到 registry，复用弹框时不会带入上一轮字面值。
        if let Ok(mut reg) = widget_registry.try_lock() {
            reg.set_original_components(&components);
        }
        Self {
            id,
            view_name,
            ui_name,
            original_components: components.clone(),
            components,
            layout_results,
            widget_registry,
            view_ref: None,
            owner_window: None,
            callback_handlers: HashMap::new(),
            bindings: HashMap::new(),
            options_bindings: Vec::new(),
            attr_bindings: HashMap::new(),
            layout_bindings: HashMap::new(),
            applied_layout: None,
            field_attrs: HashMap::new(),
            bound_scalar_fields: HashSet::new(),
            field_stamp: HashMap::new(),
            attr_index_ready: false,
            runtime_selector_attrs: huiyu_gui_ui::tree::style::RuntimeAttrOverrides::new(),
            runtime_style_applied: HashMap::new(),
            token_stamp: crate::ui::style_sheet::style_tokens_version(),
            baked_fingerprints: HashMap::new(),
            list_data_cache: HashMap::new(),
            tree_data_cache: HashMap::new(),
            table_data_cache: HashMap::new(),
            repeater_state: HashMap::new(),
            repeater_item_index: HashMap::new(),
            repeater_enclosing: HashMap::new(),
            repeater_items: HashMap::new(),
            grid_item_index: HashMap::new(),
            grid_baked: HashMap::new(),
            loader_settled: HashMap::new(),
            loader_pending: HashMap::new(),
            first_render_done: false,
            window_width: 800,
            window_height: 600,
            dpi: 96.0,
        }
    }

    /// 设置视图引用和绑定信息（builder 风格）
    pub fn with_view_data(mut self, view_ref: Option<ViewRef>, callback_handlers: HashMap<(u64, EventType), String>, bindings: HashMap<String, u64>, options_bindings: Vec<(String, u64)>, attr_bindings: HashMap<u64, Vec<(String, String)>>) -> Self {
        self.view_ref = view_ref;
        self.callback_handlers = callback_handlers;
        self.bindings = bindings;
        self.options_bindings = options_bindings;
        self.attr_bindings = attr_bindings;
        // 失效点：绑定表整体换掉 ⇒ 派生索引与快照一律作废（下一次最小重放前重建）。
        self.attr_index_ready = false;
        self
    }

    /// 设置布局属性绑定（builder 风格，紧接 `with_view_data` 调用）。
    pub fn with_layout_bindings(mut self, layout_bindings: HashMap<u64, Vec<(String, String)>>) -> Self {
        self.layout_bindings = layout_bindings;
        // 失效点：布局绑定的字段集也进了倒排索引（B3 的前置门要用），一并作废。
        self.attr_index_ready = false;
        self
    }

    ///  **失效点**：就地改写 `attr_bindings` / `layout_bindings` 后调用
    /// （整树重建的 `clear` + 就地重登记、`UpdateRegion` 的 `retain` 与局部重登记）。
    ///
    /// 只需翻一个布尔：真正的重建推迟到下一次最小重放的写锁窗口里做（[`Self::ensure_attr_index`]），
    /// 于是「建表点」全框架只有一处，而「失效点」与绑定表的改写点一一对应——Roadmap B1 要求的
    /// 「成对」即以此形态成立，避免八处登记点各自维护一份会漂移的索引。
    pub(crate) fn invalidate_attr_index(&mut self) {
        self.attr_index_ready = false;
    }

    ///  **建表点**：把倒排索引与两张绑定表对齐（未失效时零成本返回）。
    ///
    /// 三个口径要点：
    /// 1. 字段集来自 `interp::bound_fields`，与求值出口 `eval_binding_expr` 同源 ⇒ 模板/表达式
    ///    引用的**全部**字段都会登记（判据 3：漏登一个字段就是「改了字段画面不动」）；
    /// 2. `layout_bindings` 的字段也进索引，但标 [`BoundAttr::layout`] ⇒ 只参与「变了没有」的
    ///    判定，不在 ① 里下发（布局属性必须走 ② 的重排通道）；
    /// 3. 重建即清空 `field_stamp`：绑定集变了，旧快照不可复用——尤其「新增一条绑定」的情形，
    ///    沿用旧快照会把这条新绑定判成「字段没变」而永不推送。
    pub(crate) fn ensure_attr_index(&mut self) {
        let version = crate::ui::style_sheet::style_tokens_version();
        if version != self.token_stamp {
            // 换肤替换了 token 表：`{{}}` 表达式中 `var(--token)` 的取值随之改变，
            // 即使它引用的字段（如 `side_active`）没变，最小重放也必须重新求值这些绑定，
            // 否则侧栏选中竖条 / 隔离环这类只依赖选中索引的绑定会停在旧主题色。
            let token_fields: Vec<String> = self
                .field_attrs
                .iter()
                .filter(|(_, bs)| bs.iter().any(|b| b.expr.contains("var(--")))
                .map(|(field, _)| field.clone())
                .collect();
            for field in token_fields {
                self.field_stamp.remove(&field);
            }
            self.token_stamp = version;
        }
        if self.attr_index_ready {
            return;
        }
        self.field_attrs.clear();
        self.bound_scalar_fields.clear();
        self.field_stamp.clear();
        for (widget_id, attrs) in &self.attr_bindings {
            for (attr_name, expr) in attrs {
                let fields = huiyu_gui_ui::tree::interp::bound_fields(expr);
                for field in fields.iter() {
                    self.field_attrs.entry(field.clone()).or_default().push(BoundAttr {
                        widget_id: *widget_id,
                        attr: attr_name.clone(),
                        expr: expr.clone(),
                        layout: false,
                    });
                }
            }
        }
        for (widget_id, attrs) in &self.layout_bindings {
            for (attr_name, expr) in attrs {
                let fields = huiyu_gui_ui::tree::interp::bound_fields(expr);
                for field in fields.iter() {
                    self.field_attrs.entry(field.clone()).or_default().push(BoundAttr {
                        widget_id: *widget_id,
                        attr: attr_name.clone(),
                        expr: expr.clone(),
                        layout: true,
                    });
                }
            }
        }
        self.bound_scalar_fields = self.field_attrs.keys().cloned().collect();
        self.token_stamp = version;
        self.attr_index_ready = true;
    }

    /// 把倒排索引与求值快照**搬到栈上**（返回 `(索引, 快照)`），供一轮最小重放使用。
    ///
    /// 为什么搬而不是克隆：这两张表是页面级规模（几十~几百条绑定 × 每条的原文副本），
    /// 每轮回调收尾都要读，逐轮克隆会把 B2 省下的分配原样吃回去。搬出—算完—放回全程
    /// **无 `.await`**（取值走 [`WidgetFactory::lock_for_render`] 的同步 `try_lock`），
    /// 同一视图不可能有第二个执行者插进来读到空表。
    /// 搬出期间把 `attr_index_ready` 置回 `false` ⇒ 万一中途 panic 未放回，下一轮会自动重建
    /// （快照同步清空 ⇒ 退化为一次全量重放），不会留下空索引长期静默不推。
    pub(crate) fn take_attr_index(&mut self) -> (HashMap<String, Vec<BoundAttr>>, HashMap<String, Option<String>>) {
        self.attr_index_ready = false;
        (
            std::mem::take(&mut self.field_attrs),
            std::mem::take(&mut self.field_stamp),
        )
    }

    /// [`Self::take_attr_index`] 的反操作：放回索引与（可能已就地更新的）快照。
    pub(crate) fn put_attr_index(
        &mut self,
        field_attrs: HashMap<String, Vec<BoundAttr>>,
        field_stamp: HashMap<String, Option<String>>,
    ) {
        self.field_attrs = field_attrs;
        self.field_stamp = field_stamp;
        self.attr_index_ready = true;
    }

    pub fn get_id(&self) -> ViewId {
        self.id
    }

    pub fn get_view_name(&self) -> &str {
        &self.view_name
    }

    pub fn get_ui_name(&self) -> &str {
        &self.ui_name
    }

    pub fn get_components(&self) -> &[Component] {
        &self.components
    }

    pub fn get_layout_results(&self) -> &[LayoutResult] {
        &self.layout_results
    }

    pub fn get_widget_registry(&self) -> Arc<Mutex<WidgetRegistry>> {
        Arc::clone(&self.widget_registry)
    }

    pub fn get_view_ref(&self) -> Option<ViewRef> {
        self.view_ref.clone()
    }

    pub fn get_callback_handler(&self, widget_id: u64, event_type: EventType) -> Option<&String> {
        self.callback_handlers.get(&(widget_id, event_type))
    }
}

impl Clone for ViewInfo {
    fn clone(&self) -> Self {
        // Arc 廉价克隆，无需深拷贝
        let list_data_cache = self.list_data_cache.iter()
            .map(|(wid, items)| (*wid, items.clone()))
            .collect();
        let tree_data_cache = self.tree_data_cache.iter()
            .map(|(wid, items)| (*wid, items.clone()))
            .collect();
        let table_data_cache = self.table_data_cache.iter()
            .map(|(wid, items)| (*wid, items.clone()))
            .collect();
        Self {
            id: self.id,
            view_name: self.view_name.clone(),
            ui_name: self.ui_name.clone(),
            original_components: self.original_components.clone(),
            components: self.components.clone(),
            layout_results: self.layout_results.clone(),
            widget_registry: self.widget_registry.clone(),
            view_ref: self.view_ref.clone(),
            owner_window: self.owner_window,
            callback_handlers: self.callback_handlers.clone(),
            bindings: self.bindings.clone(),
            options_bindings: self.options_bindings.clone(),
            attr_bindings: self.attr_bindings.clone(),
            layout_bindings: self.layout_bindings.clone(),
            applied_layout: self.applied_layout.clone(),
            // 派生索引随两张绑定表一起克隆：克隆本身就是深拷贝（见 `ViewRegistry::clone`
            // 的告警），且绑定表已被完整复制 ⇒ 索引与快照在副本里同样自洽，直接沿用 ready 标记。
            field_attrs: self.field_attrs.clone(),
            bound_scalar_fields: self.bound_scalar_fields.clone(),
            field_stamp: self.field_stamp.clone(),
            attr_index_ready: self.attr_index_ready,
            runtime_selector_attrs: self.runtime_selector_attrs.clone(),
            runtime_style_applied: self.runtime_style_applied.clone(),
            token_stamp: self.token_stamp,
            // 烘值指纹账同理随克隆沿用：`widget_registry` 是 `Arc` 共享的同一件表，
            // 本表描述的是那批**活体实例**推过的值，与视图快照是否被拷过无关。
            baked_fingerprints: self.baked_fingerprints.clone(),
            list_data_cache,
            tree_data_cache,
            table_data_cache,
            repeater_state: self.repeater_state.clone(),
            repeater_item_index: self.repeater_item_index.clone(),
            repeater_enclosing: self.repeater_enclosing.clone(),
            repeater_items: self.repeater_items.clone(),
            grid_item_index: self.grid_item_index.clone(),
            grid_baked: self.grid_baked.clone(),
            loader_settled: self.loader_settled.clone(),
            loader_pending: self.loader_pending.clone(),
            first_render_done: self.first_render_done,
            window_width: self.window_width,
            window_height: self.window_height,
            dpi: self.dpi,
        }
    }
}

/// 视图注册表结构体
/// 管理所有已注册的视图，提供按 ID 或 UI 名称查找的功能
///
/// ⚠ 本类型的 `Clone` 是**深拷贝**（经 `ViewInfo::clone` 递归拷下每视图的整棵
/// `components` DSL 树与全部绑定表），只该用于「快照出去、读完即弃」的场景；
/// 把它当事件派发入口（旧 `get_view_registry()` 写法）会让每个事件都付一次全应用组件树
/// 的拷贝成本，且对副本的写入静默丢失。派发请走 `WidgetFactory::dispatch_event`。
pub struct ViewRegistry {
    /// 视图 ID 到视图信息的映射
    views: HashMap<ViewId, ViewInfo>,
    /// UI 名称到视图 ID 的映射（用于快速查找）
    ui_name_map: HashMap<String, ViewId>,
}


impl Clone for ViewRegistry {
    fn clone(&self) -> Self {
        #[cfg(test)]
        VIEW_REGISTRY_CLONES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            views: self.views.clone(),
            ui_name_map: self.ui_name_map.clone(),
        }
    }
}

impl ViewRegistry {
    /// 创建新的空视图注册表
    pub fn new() -> Self {
        Self {
            views: HashMap::new(),
            ui_name_map: HashMap::new(),
        }
    }

    pub fn register(&mut self, view_info: ViewInfo) -> ViewId {
        let id = view_info.get_id();
        let ui_name = view_info.get_ui_name().to_string();
        self.ui_name_map.insert(ui_name, id);
        self.views.insert(id, view_info);

        // 为新视图回注已存在的编程式全局快捷键：`register_global_shortcut` 仅覆盖当时已存在的视图，
        // 之后新建/ navigate 出来的视图若不在此回注，其内部编程式快捷键将不生效。
        // 锁序为 VIEW(调用方持写锁) -> GLOBAL(read) -> widget，与既有路径一致，无锁序反转；
        // 且新视图的 widget_registry 刚创建、无并发持有者，锁竞争可忽略。
        let shortcuts: Vec<(u64, Shortcut, String)> = GLOBAL_SHORTCUTS.read().unwrap().iter().cloned().collect();
        if !shortcuts.is_empty()
            && let Some(vi) = self.views.get_mut(&id) {
                for (synth_id, combo, handler) in &shortcuts {
                    vi.callback_handlers
                        .insert((*synth_id, EventType::GlobalKeyDown), handler.clone());
                    let wr = vi.widget_registry.clone();
                    if let Ok(mut reg) = wr.lock() {
                        reg.add_global_shortcut(combo.clone(), *synth_id);
                    }
                }
            }

        id
    }

    pub fn unregister(&mut self, id: ViewId) -> Option<ViewInfo> {
        if let Some(view_info) = self.views.remove(&id) {
            self.ui_name_map.remove(view_info.get_ui_name());
            // 视图没了，它欠的那笔键入回写也就无人补做——摘掉条目，别让它占着表
            // （`view_id` 会被复用，留着更会让下一个拿到该 id 的页面凭空继承旧快照）。
            drop_pending_input_sync(id);
            return Some(view_info);
        }
        None
    }

    pub fn get(&self, id: ViewId) -> Option<&ViewInfo> {
        self.views.get(&id)
    }

    /// 根据 ID 获取视图信息的可变引用
    pub fn get_mut(&mut self, id: ViewId) -> Option<&mut ViewInfo> {
        self.views.get_mut(&id)
    }

    pub fn get_by_ui_name(&self, ui_name: &str) -> Option<&ViewInfo> {
        self.ui_name_map.get(ui_name).and_then(|id| self.views.get(id))
    }

    pub fn get_id_by_ui_name(&self, ui_name: &str) -> Option<ViewId> {
        self.ui_name_map.get(ui_name).copied()
    }

    pub fn get_widget_registry(&self, id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
        self.views.get(&id).map(|v| v.get_widget_registry())
    }

    /// 兼容旧入口：派发已改为只认**全局**注册表（见 [`WidgetFactory::dispatch_event`]），
    /// 本方法不再读取 `self` 副本里的路由表——副本是快照，注册/重建后的最新
    /// `callback_handlers` 可能不在里面，这正是旧写法「模型已变、画面等下一次点击」类问题的来源。
    #[deprecated(note = "改走 WidgetFactory::dispatch_event / trigger_event（短读锁快照，不依赖本副本）")]
    pub async fn trigger_event(&self, view_id: ViewId, widget_id: u64, event_type: EventType) -> bool {
        let _ = self;
        WidgetFactory::trigger_event(view_id, widget_id, event_type).await
    }

    /// 兼容旧入口，语义与 [`Self::trigger_event`] 一致：一律按 `view_id` 回查**全局**注册表。
    #[deprecated(note = "改走 WidgetFactory::dispatch_event（短读锁快照，不依赖本副本）")]
    pub async fn trigger_event_with_callback(&self, view_id: ViewId, event: Event) -> bool {
        let _ = self;
        WidgetFactory::dispatch_event(view_id, event).await
    }

    pub fn clear(&mut self) {
        // 整表清空 ⇒ 各视图欠下的键入回写快照一并作废（口径同 [`Self::unregister`]，
        // 见 `PENDING_INPUT_SYNC` 的立项说明）。
        PENDING_INPUT_SYNC.write().unwrap_or_else(|p| p.into_inner()).clear();
        PENDING_INPUT_SYNC_ANY.store(false, std::sync::atomic::Ordering::Relaxed);
        self.views.clear();
    }

    pub fn len(&self) -> usize {
        self.views.len()
    }

    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }

    /// 快照当前所有存活视图的 `view_id`（供 i18n `set_locale` 等**全视图**重放遍历）。
    pub fn all_ids(&self) -> Vec<ViewId> {
        self.views.keys().copied().collect()
    }
}

impl Default for ViewRegistry {
    fn default() -> Self {
        Self::new()
    }
}

static VIEW_REGISTRY: Lazy<Arc<RwLock<ViewRegistry>>> = Lazy::new(|| {
    Arc::new(RwLock::new(ViewRegistry::new()))
});

/// 全局快捷键合成 widget id 分配器：从一个极高基数递减，与真实组件 layout.id（低位递增）不重叠。
static GLOBAL_SHORTCUT_ID_COUNTER: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0x0000_FFFF_FFFF_FFFF);

/// 编程式全局快捷键的进程级持久登记表：`Vec<(合成 widget id, 组合编码, 处理函数名)>`。
/// 各视图整体重建（resize/热重载）会 `callback_handlers.clear()` 抹掉合成 id 的回调路由，
/// 据此表在重建后回注，使 `register_global_shortcut` 注册的快捷键不随重建丢失。
static GLOBAL_SHORTCUTS: Lazy<RwLock<Vec<(u64, Shortcut, String)>>> = Lazy::new(|| RwLock::new(Vec::new()));

// 回调体内「即时阻断本次冒泡」的运行期标志（线程局部，随 UI 派发线程走）。
//
// `stop_current_propagation()` 置位、点击派发链在两次派发之间读取命中即跳过更外层祖先、开链前复位。
// 只在串行兜底路径（回调就地跑完）能即时生效——并发回调路径下祖先事件先于回调体入队，本循环读不到，
// 故确定性阻断请走配置通道（DSL `stop-propagation` / `set_widget_stop_propagation`），见相关方法文档。
thread_local! {
    static CURRENT_PROP_STOP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 一个真实件档网格本轮**该注入什么**：可视区间 `[start, end)` + 区间内每个单元的屏幕矩形 +
/// 该网格当前的数据项快照。`rects.len()` 可以小于 `end - start`（项数比可视格数少时按项数截断），
/// 但记账用的窗口一律取 `visible_cells()` 的原值——两者不一致会让 `GridView::sync_action` 每帧都
/// 判成 `Rebake`（它比的是区间边界，不是注入条数）。
type GridBakePlan = (
    usize,
    usize,
    Vec<(f32, f32, f32, f32)>,
    Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>,
);

type ViewFactory = fn() -> Box<dyn View>;

static VIEW_FACTORY_REGISTRY: Lazy<RwLock<HashMap<String, ViewFactory>>> = Lazy::new(|| {
    RwLock::new(HashMap::new())
});

// ==================== F5 运行期「内容视图」（零回归增量） ====================

/// 运行期按「UI 文本内容」登记的轻量只读视图：供设计器「打开预览」把任意 `.ui` 片段
/// 当作独立顶层窗口呈现，无需为其预先写一个 `#[view]` 结构体（编译期工厂注册）。
///
/// 只读语义：不含字段绑定 / 回调路由（[`CallbackHandler`] 与 [`View`] 的异步生命周期方法
/// 全走默认空实现），仅暴露 [`View::get_ui_content`] / [`View::get_ui_name`] 供框架解析布局并渲染。
pub struct ContentView {
    ui_name: String,
    ui_str: String,
}

impl ContentView {
    fn new(ui_name: &str, ui_str: String) -> Self {
        Self { ui_name: ui_name.to_string(), ui_str }
    }
}

#[async_trait]
impl CallbackHandler for ContentView {}

#[async_trait]
impl View for ContentView {
    fn get_ui_content(&self) -> &str {
        &self.ui_str
    }
    fn get_ui_name(&self) -> &str {
        &self.ui_name
    }
}

/// 运行期内容视图登记表：`ui_name → UI 文本`。[`WidgetFactory::create_view`] 在编译期工厂
/// 未命中时回查此表，据此即时构造 [`ContentView`]。设计器每次预览用**唯一名**登记以穿透
/// `parse_cache`（与截屏唯一命名同理）。
static CONTENT_VIEWS: Lazy<RwLock<HashMap<String, String>>> = Lazy::new(|| RwLock::new(HashMap::new()));

/// 「导航目标在两张登记表里都查无此名」的去重告警表。
///
/// 键只取 `ui_name`：同一名字反复导航只报一次。口径同 `locate::warn_floating_position_once`
/// ——绝不把 `Component::id` 之类会翻新的量放进表，否则进程跑久了表无界增长、日志也会刷屏。
static UNREGISTERED_VIEW_WARNED: Lazy<RwLock<HashSet<String>>> = Lazy::new(|| RwLock::new(HashSet::new()));

/// 未登记视图名的点名告警（同一名字只报一次）。
///
/// 立项原话：「只写 `#[view]` 不写 `#[view_impl]` ⇒ 工厂表里没有这条 `ui_name` ⇒
/// `create_view` 恒 `None` ⇒ `navigate_to_view` 两条分支各自静默落到函数尾 `None`，
/// 全链路一行日志都没有」。本条只把**静默**改成**点名**，不改任何返回值与控制流。
fn warn_unregistered_view_once(ui_name: &str) {
    let need_warn = UNREGISTERED_VIEW_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(ui_name.to_string());
    if need_warn {
        tracing::warn!(
            "导航目标「{ui_name}」既不在编译期视图工厂表、也不在运行期内容视图登记表里，\
             navigate_to_view 按「什么都不做」返回 None（界面不会有任何变化）。\
             最常见成因是该视图结构体只写了 `#[view]` 而漏写 `#[view_impl]` —— \
             `ui_name → 工厂` 的登记项由 `#[view_impl]` 生成；其次才是名字拼写与 `#[view(ui)]` 文件名不符。"
        );
    }
}

/// 模态入口（`open_modal_view` / `open_modal_view_from`）的未登记点名告警。
///
/// 与 [`warn_unregistered_view_once`] **共用** `UNREGISTERED_VIEW_WARNED` 去重表（同一个 `ui_name`
/// 进程内只报一次），但文案针对「开模态窗」这一发起点：此处早退还额外避免了 `modal::request_open`
/// 留下一条永不兑现的悬挂归属（父窗会被一条等不到的子窗永久挡死），所以值得在入口单独定性。
pub(crate) fn warn_unregistered_open_modal(ui_name: &str) {
    let need_warn = UNREGISTERED_VIEW_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(format!("modal\u{1}{ui_name}"));
    if need_warn {
        tracing::warn!(
            "open_modal_view 目标「{ui_name}」既不在编译期视图工厂表、也不在运行期内容视图登记表里，\
             已在入口处同步早退（不登记模态归属、不投递导航，父窗不会被悬挂挡死）。\
             最常见成因是该视图结构体只写了 `#[view]` 而漏写 `#[view_impl]`（工厂登记项由 `#[view_impl]` 生成）；\
             其次才是名字拼写与 `#[view(ui)]` 文件名不符。"
        );
    }
}

/// 把 Action 定义 / 引用属性折成文本字符串——兼容引号串（`String`）与裸标识符
/// （`Interpolation`）、反引号模板（`Template`）、表达式（`Expression`）四种形态；数字/布尔等
/// 非文本形态返回 `None`（Action 的 `id`/`text`/`shortcut`/`on-trigger` 恒为文本）。
fn attr_text(map: &HashMap<String, AttrValue>, key: &str) -> Option<String> {
    match map.get(key) {
        Some(AttrValue::String(s))
        | Some(AttrValue::Interpolation(s))
        | Some(AttrValue::Template(s))
        | Some(AttrValue::Expression(s)) => Some(s.clone()),
        _ => None,
    }
}

// ==================== 7.1 键入回写让路后的无条件补做（advice §7.1） ====================

/// 「上一次 widget→model 键入回写被渲染让路丢掉」的待补做表：`view_id → 最近一次全量快照`。
///
/// 台账原话（7.1）：让路失败的既有口径是「等下一次键入补上」，而用户**打完字就不再打了** ⇒
/// 模型永久停在旧值，下一次低频回调收尾的全量重放还会把旧值盖回框里（即 7.2 的现场）。
/// 现改为「让路即把快照记入 pending，下一轮（回调拿到视图锁的那一刻）**无条件**补一次」。
///
/// 存的是 [`WidgetRegistry::get_input_bindings`] 的**整表快照**而非增量：那条路径每次取的都是
/// 组件当时的全量现值，故后一次记入天然覆盖前一次，每视图恒只有一条、恒为最新。
///
/// 锁序：本表是**叶子锁**——临界区内只碰 `HashMap`，绝不取 `VIEW_REGISTRY` / `view_ref` /
/// `widget_registry`（补做的 `set_field` 在锁外做），故与任何既有锁嵌套都不构成反转。
type PendingInputSync = HashMap<ViewId, Vec<(String, String)>>;
static PENDING_INPUT_SYNC: Lazy<RwLock<PendingInputSync>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

/// 「表里是否可能有条目」的原子旁路：常态为空 ⇒ 每轮回调只付一次 relaxed 读，不去抢表锁。
/// 只有**曾让路过路**的视图才会把它置真，故零输入改动的页面完全不受本次改动影响。
static PENDING_INPUT_SYNC_ANY: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// 记入一次让路失败的键入快照（同视图覆盖旧值）。空快照不建条目——该页根本没有可回写的
/// 绑定输入件，绝大多数页面走这一支直接返回。
fn note_pending_input_sync(view_id: ViewId, bindings: Vec<(String, String)>) {
    if bindings.is_empty() {
        return;
    }
    PENDING_INPUT_SYNC.write().unwrap_or_else(|p| p.into_inner()).insert(view_id, bindings);
    PENDING_INPUT_SYNC_ANY.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// 回写**成功**即作废该视图的待补做：本轮推的是组件的全量现值，必然不比记着的快照旧。
fn clear_pending_input_sync(view_id: ViewId) {
    // 快速旁路：全局无条目时连读锁都不取（常态）。
    if !PENDING_INPUT_SYNC_ANY.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let mut table = PENDING_INPUT_SYNC.write().unwrap_or_else(|p| p.into_inner());
    if table.remove(&view_id).is_some() && table.is_empty() {
        PENDING_INPUT_SYNC_ANY.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// 取走并清除某视图的待补做快照（补做现场）。无条目返回空 `Vec`。
fn take_pending_input_sync(view_id: ViewId) -> Vec<(String, String)> {
    if !PENDING_INPUT_SYNC_ANY.load(std::sync::atomic::Ordering::Relaxed) {
        return Vec::new();
    }
    let mut table = PENDING_INPUT_SYNC.write().unwrap_or_else(|p| p.into_inner());
    let Some(taken) = table.remove(&view_id) else { return Vec::new() };
    // 表空了就把旁路位收回，让后续所有回调重新回到「一次原子读」的剖面。
    if table.is_empty() {
        PENDING_INPUT_SYNC_ANY.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    taken
}

/// 视图注销时摘除条目（防 id 复用与无界增长）。由 [`ViewRegistry::unregister`] /
/// [`ViewRegistry::clear`] 调用——那是视图生命周期的唯一收口。
fn drop_pending_input_sync(view_id: ViewId) {
    let mut table = PENDING_INPUT_SYNC.write().unwrap_or_else(|p| p.into_inner());
    if table.remove(&view_id).is_some() && table.is_empty() {
        PENDING_INPUT_SYNC_ANY.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// 当前待补做的视图条数（常驻单测用；也供自检工具观察是否有条目泄漏）。
pub fn pending_input_sync_len() -> usize {
    PENDING_INPUT_SYNC.read().unwrap_or_else(|p| p.into_inner()).len()
}

// ==================== 7.2 绑定重放作用域（advice §7.2） ====================

// 「当前正处于 `{{}}` 属性绑定重放」的深度计数（线程局部，先例同 [`CURRENT_PROP_STOP`]）。
//
// （本段故意用 `//` 而非 `///`：宏调用前的 doc 注释会被 rustdoc 丢弃并报 unused_doc_comments。）
//
// 为什么靠作用域而不是给 `set_widget_attr` 加一个 `from_replay` 参数：那条方法是全框架共用的
// 属性下发出口（应用侧也在直接调），改签名会波及二十来处调用点；而「该不该尊重用户的编辑态」
// 只与**调用来源**有关，与目标属性无关。故只给三条重放路径套作用域，其余调用点语义逐字不变
// ——应用主动 `set_widget_attr` 仍能强制盖框（这正是需要强制归一时的逃生通道）。
//
// 用深度计数而非 `Cell<bool>` + prev 快照：支持任意嵌套（`apply_attr_bindings` 与视觉态覆盖
// 会叠着调），且 Drop 天然还原，不会因中途 return 把标志漏在外层。
//
// ⚠ 作用域内**不得 `await`**（thread_local 会跨任务串味）。三条重放路径的取值与下发全程同步
// （`lock_for_render` 是 `try_lock`），故成立；新增调用点若要在其中 await，必须改为把待推值
// 收集到栈上、出作用域后再下发。
thread_local! {
    static ATTR_REPLAY_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 绑定重放作用域守卫。见 [`ATTR_REPLAY_DEPTH`]。
pub(crate) struct AttrReplayScope;

impl AttrReplayScope {
    pub(crate) fn new() -> Self {
        ATTR_REPLAY_DEPTH.with(|d| d.set(d.get() + 1));
        AttrReplayScope
    }
}

impl Drop for AttrReplayScope {
    fn drop(&mut self) {
        ATTR_REPLAY_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

/// 当前是否处于绑定重放作用域内（供 `Input` / `TextArea` 的 `set_attr` 判护栏）。
pub fn in_attr_replay() -> bool {
    ATTR_REPLAY_DEPTH.with(|d| d.get() > 0)
}

/// 「焦点内正在编辑的框不被绑定重放盖回」护栏旋钮（原 `HYGUI_INPUT_EDIT_GUARD` 环境变量通道已固化删除）。
///
/// 恒开：它修的是「用户刚打的字被陈旧模型值抹掉、光标跳走」这类静默丢输入，是护栏而非新语义。
/// 进程内旁路仍可切档（见 [`WidgetFactory::set_input_edit_guard`]）——常驻单测正是靠它
/// 在同一进程里跑两档对照。
static INPUT_EDIT_GUARD: huiyu_gui_common::knob::TriKnob =
    huiyu_gui_common::knob::TriKnob::fixed(true);

/// 文本输入控件是否应在此刻**拒绝**一次 model→widget 的覆盖。
///
/// 三个条件缺一不可，各自挡掉一类误伤：
/// - `INPUT_EDIT_GUARD` 关 ⇒ 一律放行（逃生阀，行为与改动前逐字一致）；
/// - 不在重放作用域 ⇒ 应用主动 `set_widget_attr` / DSL 构建期初值一律照旧生效（零回归）；
/// - 控件自报「焦点内且自上次推入后有过编辑」⇒ 才跳过（失焦即解除，见各控件 `set_focused`）。
pub fn should_guard_text_edit(editing_and_focused: bool) -> bool {
    let skip = editing_and_focused && in_attr_replay() && INPUT_EDIT_GUARD.get();
    if skip {
        // **advice §8.1**：把「这一条被护栏拒了」记在旁路计数上，最小重放据此不推进
        // 该字段的求值快照（拒收 = 没送达）。只在真拒时 +1，常态零成本。
        GUARD_SKIPS.with(|c| c.set(c.get() + 1));
    }
    skip
}

// 「本轮重放有多少条被编辑态护栏拒收」的线程局部记账。
//
// 与 [`should_guard_text_edit`] 同一处发生（拒收的唯一决策点），故不需要给 `set_widget_attr`
// 加返回值、也不用改 `Input`/`TextArea` 的签名：最小重放在下发前后各读一次计数，
// 差值非零即「这条没落笔」。放在 thread_local 而非全局原子：重放全程同步、单线程完成
// （见 `ATTR_REPLAY_DEPTH` 的作用域约束），用原子只会多付跨核同步的代价。
thread_local! {
    static GUARD_SKIPS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// 当前护栏拒收计数（只增不减；最小重放读差值）。
fn guard_skip_count() -> u32 {
    GUARD_SKIPS.with(|c| c.get())
}

pub struct WidgetFactory;

impl WidgetFactory {
    pub(crate) fn register_view_factory(ui_name: &str, factory: ViewFactory) {
        let mut registry = VIEW_FACTORY_REGISTRY.write().unwrap();
        registry.insert(ui_name.to_string(), factory);
    }

    /// 运行期登记一个「内容视图」（F5）：把任意 `.ui` 文本以 `ui_name` 注册，之后
    /// `navigate_to_view(ui_name)` / `create_view(ui_name)` 即据此建视图（`Window` 根 → 新顶层窗口）。
    /// 同名覆盖。供设计器只读预览等「无预定义结构体、按内容即时呈现」的场景使用。
    pub(crate) fn register_content_view(ui_name: &str, ui_str: &str) {
        CONTENT_VIEWS.write().unwrap().insert(ui_name.to_string(), ui_str.to_string());
    }

    pub(crate) fn create_view(ui_name: &str) -> Option<Box<dyn View>> {
        if let Some(f) = VIEW_FACTORY_REGISTRY.read().unwrap().get(ui_name) {
            return Some(f());
        }
        // F5：编译期工厂未命中 → 回查运行期内容视图登记表（读锁内 clone，不嵌套持锁）。
        CONTENT_VIEWS
            .read()
            .unwrap()
            .get(ui_name)
            .cloned()
            .map(|c| Box::new(ContentView::new(ui_name, c)) as Box<dyn View>)
    }

    /// 该 `ui_name` 能否建出视图（编译期工厂表 ∪ 运行期内容视图表）。
    ///
    /// 与 [`Self::create_view`] 的区别只在**不构造**对象：给导航链路一个可点名的前置判定
    /// 判定顺序必须与 `create_view` 逐字一致，否则「查得到却建不出」
    /// 会让告警把合法导航也判成漏登记。
    pub(crate) fn is_view_registered(ui_name: &str) -> bool {
        if VIEW_FACTORY_REGISTRY.read().unwrap().contains_key(ui_name) {
            return true;
        }
        CONTENT_VIEWS.read().unwrap().contains_key(ui_name)
    }

    /// 快照当前**编译期已注册**的全部视图 `ui_name`（`#[view]` 宏经 ctor 登记的工厂表）。
    ///
    /// 存在的意义：验收「全部组件是否可建可解析」时应以**实际注册表**为准，而不是各测试里
    /// 手写的名单——手写名单会与被测集合漂移（新增页面漏登记、门禁却仍绿）。返回按名字排序，
    /// 便于跨次读数比对。仅含工厂注册表，不含设计器运行期登记的 `CONTENT_VIEWS` 临时预览名。
    pub fn registered_view_names() -> Vec<String> {
        let mut names: Vec<String> = VIEW_FACTORY_REGISTRY.read().unwrap().keys().cloned().collect();
        names.sort();
        names
    }

    /// 快照当前所有**存活视图**的 `view_id`（区别于 [`Self::registered_view_names`] 的工厂名表）。
    ///
    /// 供 i18n 语言切换等「对已渲染的全部视图做一次绑定重放」的遍历入口（见 `global_api::set_locale`）。
    pub(crate) fn all_view_ids() -> Vec<ViewId> {
        VIEW_REGISTRY.read().unwrap().all_ids()
    }

    /// **应用级全局热键的目标视图集**（`advice §8.2`）：全部存活视图里登记了 `key` 的那些。
    ///
    /// 为何不按「收到按键的窗口所属 view」派发：全局键的语义是**应用级**而不是窗级。按窗口归属
    /// 派发的后果是：模态子窗（设置框）开着时按键全进子窗，父窗的 `Ctrl+M` 之类整条静默丢弃——
    /// 既没生效也没日志，足以让人误判「热键坏了」。
    /// 本函数只回答「谁登记了」，不管窗口归属；派发（含未绑定时的 debug 日志）在 `app::app`。
    pub(crate) fn global_key_views(key: &Shortcut, ty: EventType) -> Vec<ViewId> {
        let ids = Self::all_view_ids();
        ids.into_iter()
            .filter(|vid| {
                let registry = {
                    let vreg = VIEW_REGISTRY.read().unwrap();
                    vreg.get(*vid).map(|vi| vi.widget_registry.clone())
                };
                match registry {
                    Some(r) => r.lock().map(|g| g.has_global_key(key, ty)).unwrap_or(false),
                    None => false,
                }
            })
            .collect()
    }

    /// 已弃用：返回的是全局注册表的**整体深拷贝**（逐视图递归拷下整棵 DSL 组件树与全部绑定表）。
    ///
    /// 旧调用点清一色是「克隆一份 → lock → 按 view_id 派发回调」，等于每个事件都付一次全应用
    /// 组件树的拷贝成本，且该成本落在 `perf|callback` 计时窗**之外**（量不到）；对副本的写入还会
    /// 静默丢失（历史上滚动条「外挂」、窗口尺寸回写两处回归皆源于此）。派发请改走
    /// [`Self::dispatch_event`] / [`Self::trigger_event`]——它们只做短读锁快照，不拷表。
    #[deprecated(note = "返回整体深拷贝快照；事件派发请改走 WidgetFactory::dispatch_event / trigger_event")]
    pub fn get_view_registry() -> Arc<AsyncMutex<ViewRegistry>> {
        let registry = VIEW_REGISTRY.read().unwrap().clone();
        Arc::new(AsyncMutex::new(registry))
    }

    /// 在**短读锁**窗口内快照一次派发所需的最小信息：回调 handler 名 + 视图运行时引用。
    ///
    /// 返回即释放 `VIEW_REGISTRY` 读锁——锁序铁律要求不得持全局锁跨 `.await` 再去锁 `view_ref`。
    /// 只取路由两项，绝不 `clone()` 注册表或 `ViewInfo`，故每个事件的固定成本与全 app 组件数无关。
    /// `callback_route` 的**纯解析**内核——按优先级择一 handler 名，不碰任何注册表/锁。
    ///
    /// 优先级：① `child`（行模板子件专用 handler，压过路由表）→ ② `routed`（`(widget_id,event_type)` 命中）
    /// ③ `value_handler`（`event.value` 兜底）。三者皆无 ⇒ `None`。抽成自由纯函数便于无头单测钉住这三档次序
    /// （core lib 无头不能构造真实 `ViewRef`/`VIEW_REGISTRY`）。
    fn resolve_handler_name(
        child: Option<String>,
        routed: Option<String>,
        value_handler: Option<String>,
    ) -> Option<String> {
        child.or(routed).or(value_handler)
    }

    /// `event.value` 能否当 handler 名参与第三档兜底——**只有 `Click`**。
    ///
    /// 背景：`value` 里塞 handler 名是 List / Tree / Table / Dialog / Drawer / Splitter / Tab
    /// 等「子件点击冒泡」的专用约定（生产点全部是 `Event::new(EventType::Click, …)`）。
    /// 而 `KeyDown` / `KeyUp` 的 `value` 是**按键名**、`Input` 是全文、`Change` 是新值……
    /// 旧实现无条件取 `value` 当 handler ⇒ 打字时把 `s` / `Backspace` / 键入文本当 handler 名，
    /// 逐键打「回调无人处理」并污染停摆快照键名（键按 `(handler, view_id)` 建，逐键变化）。
    /// 全局快捷键走 `(合成 id, GlobalKeyDown)` 路由表直查，不依赖本兜底，收口不影响它。
    ///
    /// 抽成自由纯函数便于无头单测钉住白名单（`callback_route` 需真实 registry）。
    fn value_is_handler_name(event_type: EventType) -> bool {
        matches!(event_type, EventType::Click)
    }

    fn callback_route(view_id: ViewId, event: &Event) -> Option<(String, ViewRef)> {
        let registry = VIEW_REGISTRY.read().unwrap();
        let view_info = registry.get(view_id)?;
        // ① 行模板子件 handler（Tree/Table 子件事件专有，压过路由表）；
        // ② 优先通过 (widget_id, event_type) 查找注册的回调（行级 @click 走这一档）。
        //    Dialog 缺省去掉内置「取消」按钮后，×/遮罩/Esc 派发 EventType::Close；
        //    只声明 `@cancel` 而未声明 `@close` 的弹框自动回落到 `@cancel`，
        //    保证关闭路径仍能清理输入态（`@close` 优先，二者兼有时不重复触发）。
        let routed = view_info
            .get_callback_handler(event.widget_id, event.event_type)
            .or_else(|| {
                if event.event_type == EventType::Close {
                    view_info.get_callback_handler(event.widget_id, EventType::Cancel)
                } else {
                    None
                }
            })
            .cloned();
        // ③ 兜底：仅 Click 的 value 才算 handler 名（List 子件点击 / Dialog 子件路由等）。
        //    键盘 / 输入 / 变化等事件的 value 是按键名或数据，不得当 handler——逐键打
        //    「回调无人处理」并污染停摆快照键名。收口判据见 `value_is_handler_name`。
        let value_handler = if Self::value_is_handler_name(event.event_type) {
            event
                .value
                .as_ref()
                .and_then(|v| v.as_str())
                .and_then(|s| {
                    // 浮层关闭（Dialog/Drawer/Popup 等）以 `Event::new(Click, id).with_value("close")`
                    // 携带「关闭原因」，并另发语义化 @close；Dialog 的确定/取消同样以
                    // `with_value("confirm" | "cancel")` 携带结果枚举并另发 @confirm/@cancel。
                    // 这些串是原因/结果枚举而非业务 handler 名：若 `(widget_id, Click)` 无路由，
                    // 不得把它当 handler 查找并误报「回调无人处理」（advice #63 复现中实测）。
                    if matches!(s, "close" | "confirm" | "cancel") && routed.is_none() {
                        None
                    } else {
                        Some(s.to_string())
                    }
                })
        } else {
            None
        };
        let handler_name = Self::resolve_handler_name(event.child_handler.clone(), routed, value_handler)?;
        let view_ref = view_info.get_view_ref()?;
        Some((handler_name, view_ref))
    }

    /// 事件派发入口：按 `(widget_id, event_type)`（`event.value` 兜底）查**全局**注册表的回调路由，
    /// 再**交钥匙式**地把它交给回调并发调度器（Phase 2 · D1/D4），本方法随即返回。
    ///
    /// 改造前这里是 `invoke_callback(...).await`——回调多久，整条 UI 消息泵就停多久（画面、
    /// 其它窗口的输入、定时器全被拖住）。现在路由命中即入该视图的 FIFO，泵不再 await 回调体。
    ///
    /// **为何不动三十来处调用点**：`dispatch_event` 是全框架唯一的回调执行入口（`trigger_event`
    /// 也走它），改这一处即四端全链覆盖。返回的 `bool` 语义由「已执行完」变为「已受理」，
    /// 冒泡判断只看命中与否，与此正交，故绝大多数调用点无需改动。
    ///
    /// ⚠ **唯一需要区分「受理 / 跑完」的是泵侧紧接着要做收尾的地方**（点击派发后的
    /// `sync_view_data` + 渲染）：那种收尾在已入队的事件上做的全是「回调前」的状态，白付一次
    /// 整表数据回灌并逼出一帧陈旧重绘。这类调用点请改用 `Self::dispatch_event_status`，
    /// 只在 `DispatchOutcome::RanInline`（无 TaskOps 槽位的串行兜底）时保留原有收尾。
    ///
    /// 返回是否命中 handler（false = 该件未注册此事件回调，调用方据此决定是否继续冒泡）。
    pub async fn dispatch_event(view_id: ViewId, event: Event) -> bool {
        !matches!(
            Self::dispatch_event_status(view_id, event).await,
            DispatchOutcome::Miss
        )
    }

    /// [`Self::dispatch_event`] 的**三态**版本：额外区分「已入队」与「已就地跑完」。
    ///
    /// 存在的意义见 [`DispatchOutcome`]。判定来源是 `callback_pump::CallbackScheduler::submit` 的
    /// 返回值：`Some(..)` = 平台未注入 TaskOps 槽（core 单测 / headless），调度器不接管，本方法
    /// 就地串行执行完毕，语义与改造前逐字一致。
    /// 事件上下文补全（advice §15 / §20）：Repeater 行 key/index/data 与鼠标落点所属 Tree 节点。
    /// 全部走 `try_lock`，拿不到锁即让路，绝不把回调派发阻塞在渲染热路径的锁上。
    fn enrich_event_context(view_id: ViewId, event: &mut Event) {
        if event.repeater_item_index.is_none()
            && let Some((key, index, data)) = Self::repeater_item_snapshot(view_id, event.widget_id)
        {
            event.repeater_item_key = key;
            event.repeater_item_index = Some(index);
            event.repeater_item_data = Some(data);
        }
        if event.target_node_key.is_none()
            && let Some((x, y)) = event.pointer_pos
        {
            let reg = VIEW_REGISTRY
                .read()
                .unwrap()
                .get(view_id)
                .map(|vi| vi.widget_registry.clone());
            if let Some(reg) = reg
                && let Ok(reg) = reg.try_lock()
                && let Some((key, data)) = reg.tree_node_at_point(x, y)
            {
                event.target_node_key = Some(key);
                event.target_node_data = Some(data);
            }
        }
    }

    pub(crate) async fn dispatch_event_status(view_id: ViewId, mut event: Event) -> DispatchOutcome {
        // 派发入口统一回填「宿主视图 id」，回调因此能拿到精确寻址坐标
        // （`with_*_by_id_in_view`）。此处是**唯一**回填点：上方十几个调用点、
        // `trigger_event`、DSL 注入、后台回投全部经由它进入回调。已显式指定
        // （`with_view_id`，如后台任务回投原视图）则不覆盖。
        if event.view_id.is_none() {
            event.view_id = Some(view_id);
        }
        Self::enrich_event_context(view_id, &mut event);
        let Some((handler_name, view_ref)) = Self::callback_route(view_id, &event) else {
            return DispatchOutcome::Miss;
        };
        let item = crate::app::callback_pump::PendingCallback {
            handler: handler_name,
            view_ref,
            event,
            // 普通事件派发不带「显式跳过回灌」的结论：该维度只由 -B 的后台任务回投
            // （`app::background_task::dispatch`）设置，判据见 PendingCallback 字段文档。
            skip_data_sync: false,
        };
        // `Some(item)` = 未接管，就地跑完；`None` = 已起任务或已入该视图的 FIFO。
        if let Some(item) = crate::app::callback_pump::CallbackScheduler::submit(view_id, item) {
            crate::app::callback_pump::CallbackScheduler::run_one(view_id, item).await;
            return DispatchOutcome::RanInline;
        }
        DispatchOutcome::Enqueued
    }

    /// [`Self::dispatch_event`] 的按件构造形式（对应旧 `ViewRegistry::trigger_event`）。
    pub async fn trigger_event(view_id: ViewId, widget_id: u64, event_type: EventType) -> bool {
        Self::dispatch_event(view_id, Event::new(event_type, widget_id)).await
    }

    /// **按 handler 名直投**一次回调（结果回抛通道）。
    ///
    /// 与 [`Self::dispatch_event`] 的唯一差别在**寻址**：后者查 `(widget_id, event_type)` 路由表，
    /// 本方法直接给定名字。为什么需要它：路由表会在视图整体重建（resize / 热重载）时被
    /// `callback_handlers.clear()` 抹掉（全局快捷键因此专门维了一张回注表）；模态期间父窗
    /// 恰好 resize 一次就会把结果静默丢进 `Miss`。按名直投不依赖任何会被重建抹掉的状态。
    ///
    /// 执行段完全复用既有链路（[`Self::invoke_callback`] 的三级回落 / 限流 / 收尾回灌），
    /// 故宿主成员方法与 `register_global_callback` 的共享实现两条接法都成立。
    /// 返回 `false` 仅表示**视图不存在**（已销毁）；视图存在但未实现该名字仍返 `true`
    /// （与 `dispatch_event` 的「已受理」语义同口径，末端由 `warn_unhandled_callback` 点名）。
    pub(crate) async fn dispatch_named_callback(view_id: ViewId, handler_name: &str, mut event: Event) -> bool {
        // 与 [`Self::dispatch_event_status`] 同一口径——按名直投同样要带上
        // 宿主视图 id，否则回调里的「视图内精确寻址」在这一路上会退化成全局首个命中。
        if event.view_id.is_none() {
            event.view_id = Some(view_id);
        }
        Self::enrich_event_context(view_id, &mut event);
        let Some(view_ref) = Self::get_view_ref(view_id) else {
            return false;
        };
        let item = crate::app::callback_pump::PendingCallback {
            handler: handler_name.to_string(),
            view_ref,
            event,
            skip_data_sync: false,
        };
        if let Some(item) = crate::app::callback_pump::CallbackScheduler::submit(view_id, item) {
            crate::app::callback_pump::CallbackScheduler::run_one(view_id, item).await;
        }
        true
    }

    /// 进程内注入出口的**寻址**一半：把 `.ui` 里的字符串 `id:` 换成
    /// 派发所需的数值 widget id（转发 [`WidgetRegistry::resolve_dsl_widget_id`]）。
    ///
    /// 只查**该视图**的注册表：多视图 Include 同一 `.ui`（或导航残留旧视图）时，全局遍历会
    /// 命中陈旧那份（与 [`Self::with_widget_by_id_in_view`] 同一理由）。
    pub(crate) fn dsl_widget_id(view_id: ViewId, dsl_id: &str) -> Option<u64> {
        let registry = Self::get_widget_registry_sync(view_id)?;
        registry.lock().unwrap().resolve_dsl_widget_id(dsl_id)
    }

    /// 进程内注入出口的**派发**一半：按 DSL `id:` 直接跑一次已注册的
    /// 事件回调，**完全不碰系统输入队列**。
    ///
    /// 立项理由见 `documents/zh/ui_automation.md`：向窗口 `PostMessage` 合成鼠标消息不会进本框架的
    /// 输入路径，于是无人值守的界面回归只剩两条路 —— 真输入（`SendInput`，必须前台且会接管
    /// 用户鼠标）或本条进程内注入。本函数只做 id 换算 + [`Self::dispatch_event`]，与真实点击
    /// 汇在**同一个**回调入口，故行为口径（限流 / 收尾回灌 / 补投重绘）与鼠标路径逐字一致。
    ///
    /// 返回 `false` 的三种情形：该视图不存在 / 该 `id:` 当前寻不到（未写 `id:`、宿主缓存未建、
    /// 已被整树重建淘汰）/ 该件未注册这一事件的回调。后一种与 [`Self::trigger_event`] 同语义，
    /// **不**代表失败（真实鼠标点上去同样不会跑回调）；需要区分请改走 `Self::dispatch_event_status`。
    pub async fn trigger_event_by_dsl_id(view_id: ViewId, dsl_id: &str, event_type: EventType) -> bool {
        if let Some(widget_id) = Self::dsl_widget_id(view_id, dsl_id) { Self::trigger_event(view_id, widget_id, event_type).await } else {
            tracing::debug!("trigger_event_by_dsl_id: view={view_id:?} 内未找到 DSL id `{dsl_id}`，本次注入未派发");
            false
        }
    }

    /// 派发执行段：持 `view_ref` 锁跑回调，结束后重放绑定。
    ///
    /// Phase 2 起本方法**不再由泵直接 await**，而是 [`Self::dispatch_event`] 交给
    /// `app::callback_pump` 起的并发任务体调用（拆成两步正是为了让调度器只负责排队、
    /// 执行细节仍留在这里）。路由段绝不能跨 await 持全局锁，见 [`Self::callback_route`]。
    ///
    /// 返回值由 `bool` 改为 [`CallbackRound`] 分段读数，`perf|callback` 那一行改由
    /// `callback_pump::run_round` 统一输出——本方法只能量到 ①②，③ `sync_view_data` 在
    /// 调用方手里，留在此处打印就永远缺最后一栏。
    pub(crate) async fn invoke_callback(view_id: ViewId, view_ref: ViewRef, handler_name: &str, event: &Event) -> CallbackRound {
        // -A 处置分级的**执行点**（L3）：必须问在入口而不是跑完再问——限流丢的是
        // 「新到达」的事件，等回调跑完再判断，那一帧的成本已经付掉了，等于没限流。
        // 判据与记账侧共用同一张表（见 `perf::check_admission`），故无第二份状态需要同步。
        // 档位在此算一次、两处共用：入口的丢弃判定与尾部的诊断建议/升级。
        let cb_high_freq = crate::app::callback_pump::is_high_frequency(event.event_type);
        if let crate::common::perf::CallbackAdmission::Throttled { first } =
            crate::common::perf::check_admission(handler_name, view_id, cb_high_freq)
        {
            if first {
                // 绝不静默丢交互：本窗口首次丢弃必须让用户在场看见（与 wasm 上 `task::spawn`
                // 静默失败同一个教训）。通知走 UiMessage，本处已在 UI 线程、未持任何视图锁。
                crate::app::app::Application::notification(
                    "回调过于频繁",
                    &format!(
                        "处理器 `{}` 近期反复阻塞渲染，其新到达事件已被临时限流；请改用后台执行形态（HYGUI_CALLBACK_GATE=warn 可回到只报不限流）。",
                        handler_name
                    ),
                    crate::component::widget::common::MessageType::Warning,
                    5000,
                );
            }
            // 本轮按「已受理但没执行」处理：读数全 0 且带 `throttled` 标记，`run_round` 据此
            // 不输出 `perf|callback`（限流的成本压根没付，计进回调链会把聚合拉低成假象）。
            // 注意调用方 [`Self::dispatch_event`] 仍返回 `true`：`false` 的语义是「该件未注册此
            // 事件回调」，会被当作未命中继续向上冒泡——那会让被限流的子件事实上改由父组件处理。
            return CallbackRound::throttled();
        }
        // CPU 时间起点：与 cb 墙钟相除即「在等（墙钟高/CPU 低）vs 在烧（两者同高）」的分类判据，
        // 是本改造各项验收的依据（详见 common::perf 模块头）。门关时 `cpu_start()` 返回 None。
        // 收尾三段不再共用一个 `perf_on` 布尔——每段用 [`crate::common::perf::now_opt`]
        // 自门控（门关连时钟都不触碰），③ 的那一段在 `callback_pump::run_round` 里。
        let c0 = crate::common::perf::cpu_start();
        // ⚠ 墙钟取样**不进门内**（与上一行刻意不同）：慢回调护栏必须在默认日志里看得见——
        // 性能问题最坏的形态就是静默。成本是每次回调 2 次时钟读（native 走 vDSO、web 走
        // `performance.now`，都是常量级、无 syscall）；真正花钱的 CPU 采样仍严格留在门内。
        let t0 = crate::common::time_compat::Instant::now();
        // Phase 1（D6）契约护栏：回调必须跑在 UI 消息泵线程上——视图的交互态靠 thread_local
        // 承载，跑错线程即静默读到空状态（历史上 IME/Html/CloseRequested 三条路径正是如此）。
        // `on_ui_thread()` 在泵未登记时恒真，故 core 单测与 headless 路径不受影响。
        debug_assert!(
            crate::common::perf::on_ui_thread(),
            "回调必须只在 UI 消息泵线程执行，thread_local 视图态会因跨线程丢失：handler={handler_name}, view={view_id:?}"
        );
        let cb_yields = {
            // 归类：回调本体 → 必须 `lock().await`（借用检查：`&mut Box<dyn View>` 只能来自 guard）。
            // 「持锁跨 await」正是 D3 要求渲染侧改 try_lock 的原因；同视图不重叠由 D4 的 FIFO 保证，
            // 故此处不会再与自己的视图并发。
            // 把「等这把锁」与「跑回调体」拆成两个读数——这是本框架里唯一
            // 能区分两者的位置。「回调卡死而画面照常」的第一候选病因就是这把 `view_ref` 锁
            // （上一轮忘了释放 / 跨视图锁环），而只量「回调总长」根分不清「在等」还是「在烧」。
            // 阈值与 [`crate::app::callback_pump`] 的停摆自检共用
            // [`crate::common::perf::stall_callback_ms`]，两个读数才能对上账（否则「锁等了 2s」
            // 与「停摆 3s」会互相矛盾）。
            let lock_wait = crate::common::time_compat::Instant::now();
            let mut view = view_ref.lock().await;
            let lock_wait_us = lock_wait.elapsed().as_micros();
            // **advice §7.1**：上一轮键入的回写若因渲染让路被丢弃，此刻已确实持有视图锁 ⇒
            // **无条件**补做一次，不再等「下一次键入」。必须排在回调体**之前**：
            // ① 回调读到的应是「用户已经打进框里」的值（否则 `@input` 拿到的是旧文本）；
            // ② 排在之后则本方法尾部的 model→widget 重放已先拿旧模型盖过框（`advice §7.2`）。
            // 无待补做时这里只有一次原子读（`PENDING_INPUT_SYNC_ANY`），常态零成本。
            let synced = take_pending_input_sync(view_id);
            if !synced.is_empty() {
                for (field_name, value) in &synced {
                    view.set_field(field_name, value);
                }
                tracing::debug!(
                    "Pending input sync flushed: view={view_id};handler={handler_name};fields={}",
                    synced.len()
                );
            }
            // 拿到锁即转入「用户代码执行中」：回调体里所有的 await（fetch、sleep、别人的 future）
            // 全部算在这一档，停摆快照里看到 `phase=in-callback` 就表示卡点在用户侧而不是框架侧。
            crate::app::callback_pump::note_phase(view_id, crate::app::callback_pump::Phase::InCallback);
            if lock_wait_us >= crate::common::perf::stall_callback_us() {
                crate::common::perf::warn_mark(
                    "callback.lockwait",
                    lock_wait_us,
                    &format!("view={view_id};handler={handler_name}"),
                );
            }
            // **三级回落**定位「这个名字到底由谁实现」。
            // 1. 宿主自己认领（`#[view_impl]` 宏据 `#[callback]` 方法名生成的 `matches!`）⇒ 走宿主成员方法；
            // 2. 宿主没认领但进程级共享表里有同名实现 ⇒ 把宿主视图本身交给共享实现跑（`Include` 片段
            //    因此能自带逻辑，宿主不必逐页抄转发壳）；「宿主同名方法优先」由此保证；
            // 3. 两者都没有 ⇒ 仍按原路进宏的 `_ =>` 兜底臂（**不改** -A 的 perf 计数与 debug），
            // 只额外补一次去重 `warn!`（派发侧对应项）。
            //
            // ⚠ 为何**不**在 [`DispatchOutcome::Miss`]（路由表里根本查不到这个 `(widget_id, event_type)`）
            // 告警：`dispatch_event` 返回 `false` 的语义是「该件未注册此事件回调」，调用方据此
            // **继续向上冒泡**（子件没绑 click 就交给父容器）——那是正常语义，在此 warn 会被
            // hover / move 一类每帧都来的事件刷屏。本节告警只盖住真正的静默失效形态：
            // **路由命中了名字、末端却没人实现**（正是  描述的「按钮按下去毫无反应」）。
            let body: CallbackBody<'_> = if view.handles_callback(handler_name) {
                Box::pin(view.handle_callback(handler_name, event))
            } else if let Some(shared) =
                crate::event::callback::lookup_global_callback(handler_name)
            {
                // `async move` 把 `Arc` **移进** future：若写成 `shared.handle(..)` 直接分支，
                // 返回的 future 会借用 `shared`，而 `shared` 的作用域随 `if let` 块结束——借不到命。
                Box::pin(async move { shared.handle(&mut **view, event).await })
            } else {
                Self::warn_unhandled_callback(view_id, handler_name, event);
                Box::pin(view.handle_callback(handler_name, event))
            };
            // Phase 3（重入降级）：只把**回调本体**包进「本任务正在为 view_id 跑回调」的
            // task-local 作用域。下面的绑定重放与 `run_round` 的收尾三步必须留在作用域外——
            // 它们是框架自己的收尾，被误判为重入就会永远差一帧。
            // 第二个返回值 = 回调体让出过几次，是慢回调护栏「有没有占着线程」的判据来源。
            let ((), yields) = crate::app::callback_pump::scoped(view_id, body).await;
            yields
        };
        let t1 = crate::common::time_compat::Instant::now();
        let cb_wall_us = (t1 - t0).as_micros();
        // 占比必须在绑定重放**之前**折算：`c0` 的对照窗口是回调体本身，往后取样会把 bindings
        // 的 CPU 混进 cb 的占比里，判据即失真。门关时直接得空串（见 cpu_ratio_extra 首行判定）。
        let cb_cpu_extra = crate::common::perf::cpu_ratio_extra(c0, cb_wall_us);
        // 慢回调护栏（warn 级、不受门控）：墙钟超阈且回调体一次都没让出 = 全程占着 UI 线程在烧，
        // 默认日志里必须点名。判据为何不是「CPU 占比 > 50%」见 perf::callback_slow 的文档。
        // 第三个入参 `high_freq` 决定诊断建议措辞与「能不能进 L3 处置」，判据与收尾回灌表同源
        // （`callback_pump::is_high_frequency`），不在这里另立一张会漂移的表。
        crate::common::perf::callback_slow(
            handler_name,
            view_id,
            cb_wall_us,
            cb_yields,
            &cb_cpu_extra,
            cb_high_freq,
        );
        // 回调可能修改了模型字段：回调结束后把 {{}} 绑定属性的最新值推送回组件
        // （model→widget 方向），使 Badge.value 等绑定属性随计数等状态动态更新；
        // set_widget_attr 支持穿透 ScrollView 内部组件，视图未重建时也能生效
        // ①② 分段计时 + 下发计数，读数交给 `run_round` 与 ③ 合并成一行
        // ① 由全量重放换为**字段级最小重放**（回调收尾是每帧都跑的热路径）；
        // 全量入口 `apply_attr_bindings` 保留，仍供 UpdateRegion / SyncViewData / 对照测试使用。
        // 两档的分派收在 `apply_callback_replay` 里，`strict` 由 `HYGUI_REPLAY_STRICT`
        // 决定（同一个 exe 里交叉跑 before/after，消除跨进程与机器热度差异；也是 B2/B3 的
        // 运行期回退路径）。门关时两档的计时都是 0，不多付一次时钟读。
        let (replay, attr_us, layout_us) = {
            // 收尾 ①② 单独一个阶段——它不取 `view_ref` 锁（走 `lock_for_render` 让路版），
            // 因此卡在 `in-replay` 与卡在 `in-callback` 是两个完全不同的嫌疑人。
            crate::app::callback_pump::note_phase(view_id, crate::app::callback_pump::Phase::InReplay);
            WidgetFactory::apply_callback_replay(view_id, crate::common::perf::replay_strict()).await
        };
        // -V5：回调可能改了模型字段 ⇒ 重评各宿主视觉状态、按跃变把覆盖块下发到宿主自身。
        // 高频判据复用本轮已算的 `cb_high_freq`（唯一高频表）：高频轮内状态过渡与隐式动画
        // 一律落立即赋值、零补间（此门由 `reconcile_states` 内部读 `in_high_freq_round` 执行）。
        {
            // 阶段1：短读 VIEW_REGISTRY 一次性快照（view_ref / widget_registry Arc / (widget,attr) 绑定集）后释放。
            let (re_view_ref, re_widget_registry, bound_attrs) = {
                let vreg = VIEW_REGISTRY.read().unwrap();
                match vreg.get(view_id) {
                    Some(vi) => {
                        let bound: HashSet<(u64, String)> = vi
                            .attr_bindings
                            .iter()
                            .flat_map(|(id, list)| list.iter().map(move |(a, _)| (*id, a.clone())))
                            .collect();
                        (vi.get_view_ref(), Some(vi.widget_registry.clone()), bound)
                    }
                    None => (None, None, HashSet::new()),
                }
            };
            if let (Some(view_ref), Some(widget_registry)) = (re_view_ref, re_widget_registry) {
                // 阶段2：让路版取视图锁（此刻回调体已结束、锁应空闲）——供 `when` 与动态覆盖值
                // 均复用唯一求值器 `eval_binding_expr`，注册表不自建第二求值器。
                if let Some(v) = Self::lock_for_render(view_id, &view_ref) {
                    let mut eval = |expr: &str| -> Option<String> {
                        WidgetFactory::eval_binding_expr(&**v, expr)
                    };
                    let is_bound =
                        |id: u64, attr: &str| bound_attrs.contains(&(id, attr.to_string()));
                    if let Ok(mut reg) = widget_registry.lock() {
                        reg.in_high_freq_round = cb_high_freq;
                        let _ = reg.reconcile_states(&mut eval, &is_bound);
                        reg.in_high_freq_round = false;
                    }
                }
            }
        }
        CallbackRound {
            cb_us: cb_wall_us,
            cb_cpu_extra,
            yields: cb_yields,
            attr_us,
            layout_us,
            replay,
            throttled: false,
        }
    }

    /// 获取指定视图的运行时引用
    pub(crate) fn get_view_ref(view_id: ViewId) -> Option<ViewRef> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get(view_id).and_then(|v| v.get_view_ref())
    }

    /// 按 `ui_name` 反查**当前存活**视图的 id。
    ///
    /// 存在理由：跨视图写模型要拿目标视图的 `ViewRef`，而 `view_id` 是注册表复用的 `u64`——
    /// 业务把它缓存着隔一轮导航再用就可能指向另一个页面。`ui_name_map` 是**单值**映射
    /// （同名后注册者覆盖前者，与 [`Self::view_ui_name`] 的反向读法一致），故同名多开时
    /// 本函数给出的是「最近那一个」；要精确指名某个实例，请仍用导航返回的 id 并按
    /// [`Self::view_ui_name`] 复核存活。未注册返回 `None`。
    pub(crate) fn view_id_by_ui_name(ui_name: &str) -> Option<ViewId> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get_id_by_ui_name(ui_name)
    }

    pub(crate) fn get_widget_registry_sync(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get_widget_registry(view_id)
    }

    pub(crate) async fn get_widget_registry(view_id: ViewId) -> Option<Arc<Mutex<WidgetRegistry>>> {
        Self::get_widget_registry_sync(view_id)
    }

    // ====================  冒泡阻断（代码通道·按件预设，折叠进注册表配置） ====================

    /// 运行期给某视图的某组件登记「冒泡阻断」范围（等价 DSL `stop-propagation` 的动态版，可反复覆盖）。
    ///
    /// `events` 为空切片 = 阻断全部可冒泡事件；否则仅阻断列出的事件类型。落点与 DSL 通道共用注册表的
    /// `stop_propagation_config`（判据唯一、不分叉），冒泡检测在 `bubble_events` 折叠祖先前即读该表。
    pub(crate) fn set_widget_stop_propagation(view_id: ViewId, widget_id: u64, events: &[EventType]) {
        let range = if events.is_empty() { None } else { Some(events.to_vec()) };
        if let Some(reg) = Self::get_widget_registry_sync(view_id)
            && let Ok(mut r) = reg.lock() {
                r.mark_widget_stop(widget_id, range);
            }
    }

    /// 撤销某组件的冒泡阻断预设（[`Self::set_widget_stop_propagation`] 的反操作），回到「照旧上抛父链」。
    pub(crate) fn clear_widget_stop_propagation(view_id: ViewId, widget_id: u64) {
        if let Some(reg) = Self::get_widget_registry_sync(view_id)
            && let Ok(mut r) = reg.lock() {
                r.clear_widget_stop(widget_id);
            }
    }

    // ==================== P1-4 单节点增量更新（patch_widget_attrs） ====================

    /// P1-4：按 widget id 反查其所属视图（只查主注册表；多视图并存时取首个命中）。
    ///
    /// 锁序：先短读 `VIEW_REGISTRY` 快照各视图注册表 Arc 并释放，再逐个锁 `widget_registry`
    /// （遵守 `VIEW_REGISTRY → widget_registry` 的全局锁序，不持 VIEW 锁取 widget 锁）。
    pub(crate) fn find_view_id_for_widget(widget_id: u64) -> Option<ViewId> {
        let snapshot: Vec<(ViewId, Arc<Mutex<WidgetRegistry>>)> = {
            let registry = VIEW_REGISTRY.read().unwrap();
            registry
                .views
                .iter()
                .map(|(id, v)| (*id, v.widget_registry.clone()))
                .collect()
        };
        for (view_id, reg) in snapshot {
            if reg.lock().map(|r| r.contains(widget_id)).unwrap_or(false) {
                return Some(view_id);
            }
        }
        None
    }

    /// P1-4 单节点增量更新门面：直接在当前 widget 实例上应用几何/显示类属性
    /// （`x`/`y`/`width`/`height`/`visible`/`opacity`），不走 `update_region` 文本重解析。
    ///
    /// 成功（返回 `true`）时已标脏并请求所属视图重绘；任一属性不受支持、值非法或
    /// widget id 无效则返回 `false` 且不改树，调用方应回退整篇重建。
    pub(crate) fn patch_widget_attrs(widget_id: u64, attrs: &[(&str, &str)]) -> bool {
        let Some(view_id) = Self::find_view_id_for_widget(widget_id) else {
            return false;
        };
        let Some(reg) = Self::get_widget_registry_sync(view_id) else {
            return false;
        };
        let ok = reg
            .lock()
            .map(|mut r| r.patch_widget_attrs(widget_id, attrs))
            .unwrap_or(false);
        if ok {
            crate::app::app::Application::request_redraw_for_view(view_id);
        }
        ok
    }

    /// P1-4 配套：按「DSL `id:` 根节点 + 子索引路径」在指定视图中查出对应 widget id。
    ///
    /// 供 designer 预览插槽这类「运行期 `update_region` 解析出的组件树」把模型侧的
    /// 节点路径映射回真实 widget id，再交给 [`Self::patch_widget_attrs`] 局部更新。
    /// 路径每一段是父节点 `children` 的下标；查不到/该件未进主注册表返回 `None`。
    pub(crate) fn widget_id_at_dsl_path(
        view_id: ViewId,
        root_dsl_id: &str,
        path: &[usize],
    ) -> Option<u64> {
        fn find_root<'a>(comps: &'a [Component], dsl_id: &str) -> Option<&'a Component> {
            for c in comps {
                if matches!(c.attributes.get("id"), Some(AttrValue::String(s)) if s == dsl_id) {
                    return Some(c);
                }
                if let Some(found) = find_root(&c.children, dsl_id) {
                    return Some(found);
                }
            }
            None
        }
        // 直接持 VIEW_REGISTRY 读锁定位组件 id 并快照注册表 Arc（不克隆整棵组件树，拖拽帧高频调用）。
        let (id, reg) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            let view = registry.get(view_id)?;
            let mut node = find_root(&view.components, root_dsl_id)?;
            for &idx in path {
                node = node.children.get(idx)?;
            }
            (node.id, view.widget_registry.clone())
        };
        let exists = reg.lock().map(|r| r.contains(id)).unwrap_or(false);
        if exists { Some(id) } else { None }
    }

    /// P1-4 配套：按「DSL `id:` 根节点 + 子索引路径」取该 widget 当前绝对几何
    /// `(x, y, width, height)`。供 designer 拖拽帧以按下基准 + 增量换算目标几何
    /// （抹平布局偏移/缩放差异），再交给 [`Self::patch_widget_attrs`] 局部更新。
    pub(crate) fn widget_geometry_at_dsl_path(
        view_id: ViewId,
        root_dsl_id: &str,
        path: &[usize],
    ) -> Option<(f32, f32, f32, f32)> {
        let id = Self::widget_id_at_dsl_path(view_id, root_dsl_id, path)?;
        let reg = Self::get_widget_registry_sync(view_id)?;
        
        reg.lock().ok()?.widget_geometry(id)
    }

    // ====================  冒泡阻断（回调体内即时阻断，运行期标志） ====================

    /// 置位「当前正在派发的这条事件不再向父链上抛」。供 `#[callback]` 处理体内按条件调用
    /// （handler 形参为 `&Event` 不可变，故不能直接改 event 字段，改走本进程级即时标志）。
    ///
    /// 消费点在 `app::app` 的点击派发循环：每次派发之间 [`Self::is_current_propagation_stopped`]，
    /// 命中即跳过链中更外层祖先事件。因标志随线程走、且并发回调路径下祖先事件在同循环里**先于**回调体
    /// 被入队，故本即时阻断**仅在串行兜底路径**（无 TaskOps 槽位、回调就地跑完，如 core 单测/headless）
    /// 能即时生效；产品并派发路径请改用确定性的 [`Self::set_widget_stop_propagation`] / DSL 属性。
    pub(crate) fn stop_current_propagation() {
        CURRENT_PROP_STOP.with(|c| c.set(true));
    }

    /// 读取即时阻断标志（不消费）。
    pub(crate) fn is_current_propagation_stopped() -> bool {
        CURRENT_PROP_STOP.with(|c| c.get())
    }

    /// 复位即时阻断标志：点击派发循环在**开链之前**调用，防止上一次的置位泄漏到本次交互。
    pub(crate) fn reset_current_propagation_stop() {
        CURRENT_PROP_STOP.with(|c| c.set(false));
    }

    /// 分阶段加锁辅助：在**短 VIEW_REGISTRY 读锁**窗口内仅快照各视图 `widget_registry` 的 Arc，
    /// 返回即释放读锁；调用方随后逐个锁 `widget_registry` 时**不再持有 VIEW_REGISTRY 锁**。
    ///
    /// 目的：根除「持 VIEW_REGISTRY 锁的同时再锁 widget_registry」的嵌套。全局锁层级约定为
    /// `windows(tokio) → window → VIEW_REGISTRY → widget_registry → 单 widget`；一旦某路径「持 widget
    /// 再取 VIEW」即与嵌套路径构成 ABBA 锁序反转死锁。范式参见 [`Self::register_global_shortcut`]。
    pub(crate) fn snapshot_widget_registries() -> Vec<Arc<Mutex<WidgetRegistry>>> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.views.values().map(|v| v.widget_registry.clone()).collect()
    }

    /// [`snapshot_widget_registries`] 的**让路版**：拿不到 `VIEW_REGISTRY` 读锁就返回 `None`，
    /// 绝不 park。
    ///
    /// 为什么不阻塞：整树重建（resize / 换主题 / `apply_layout_attr`）持 VIEW **写锁**，
    /// 期间可能是数百毫秒到数秒。而高频推帧通道（视频 Surface 的 `update_surface*`、
    /// `surface_stream_handle`）正跑在 UI 泵的 `on_render_tick` 回调里——在那里阻塞等写锁，
    /// 就是 advice 10.10 的现场（主线程 `resize-rebuild` 与泵互等，UI 冻十几秒）。
    /// 视频推帧丢一拍无害（下一帧 33ms 后就来），故「让路丢这一拍」是正确语义。
    ///
    /// ⚠ 一次性 API（挂接流层、写文本）**不能**沿用「忙就跳过」，见
    /// [`Self::attach_surface_stream`] 的有界重试。
    pub(crate) fn snapshot_widget_registries_try() -> Option<Vec<Arc<Mutex<WidgetRegistry>>>> {
        let registry = VIEW_REGISTRY.try_read().ok()?;
        Some(registry.views.values().map(|v| v.widget_registry.clone()).collect())
    }

    pub fn clear_registry_sync() {
        let mut registry = VIEW_REGISTRY.write().unwrap();
        registry.clear();
    }

    pub async fn clear_registry() {
        Self::clear_registry_sync();
    }

    pub(crate) fn get_view_components(view_id: ViewId) -> Option<Vec<Component>> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get(view_id).map(|v| v.components.clone())
    }

    pub(crate) fn set_first_render_done(view_id: ViewId) {
        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = registry.get_mut(view_id) {
            view_info.first_render_done = true;
        }
    }

    /// 回退「首帧已渲染」标志。
    ///
    /// 专供 [`Self::render_tree_for_view_async`] 的让路分支使用：`on_render` 是**一次性事件投递**
    /// （标志先消费再执行），若因拿不到锁而早退却不重新武装，该视图的 `@render` 回调就永久丢了。
    fn clear_first_render_done(view_id: ViewId) {
        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = registry.get_mut(view_id) {
            view_info.first_render_done = false;
        }
    }

    /// 取视图锁的**让路版**（Phase 2 · D3）：`try_lock` 失败说明该视图正被回调（或某条生命周期
    /// 路径）持锁，本函数记一条 `perf|render.skip|view_busy` 后返回 `None`，调用方本帧早退。
    ///
    /// 为什么必须让路而不是 `lock().await`：本次改造的目标是「回调等多久，画面照旧按节拍更新」，
    /// 而回调体执行期间一直握着这把锁（借用检查要求 `&mut Box<dyn View>` 只能来自 guard）。
    /// 渲染路径若在此 await，并发只是把「泵死等」换成「渲染排队等锁」，节拍指标依然不达标。
    ///
    /// 为什么早退不丢终态：跳帧可测（上面的 perf 节点），且回调任务的收尾
    /// （`app::callback_pump::run_round`）**无条件**补投一次脏渲染 + 数据重注入，被让路的那一帧
    /// 一定会被补回来。
    ///
    /// 分类铁律（Phase 2 逐处注释即据此）：
    /// - **渲染 / 只读取值路径**（属性绑定重放、布局绑定解析、模型数据回推、画布读取）走本函数；
    /// - **生命周期 / 结果不可丢路径**（`on_create` / `on_destroy` / `on_leave`、视图注册、导航、
    ///   模型重排）继续 `lock().await`——它们没有「下一帧自动补做」，跳过即永久丢状态。
    ///
    /// `try_lock` 本就不阻塞，故写成同步函数，同步/异步上下文皆可复用。
    fn lock_for_render<'a>(view_id: ViewId, view_ref: &'a ViewRef) -> Option<AsyncMutexGuard<'a, Box<dyn View>>> {
        if let Ok(guard) = view_ref.try_lock() { Some(guard) } else {
            crate::common::perf::render_skip("view_busy", view_id);
            None
        }
    }

    /// 整树重建「回注」阶段的视图锁尝试：拿不到就返回 `None`，由调用方**登记延后**。
    ///
    /// 与 [`Self::lock_for_render`] 的区别在语义而不是实现：渲染跳一帧可以由「下一帧」补回来，
    /// 回注**没有下一帧**——回调任务在整轮内跨 await 持着 `view_ref`，resize / 热重载撞上它就会
    /// 「新树 options 恒 0、`{{}}` 属性停回初值」，且此后没有任何路径再同步一次（ 第 4 项）。
    ///
    /// 为什么不复用 `lock_for_render`：那里的 `render_skip` 计数口径是「跳了一帧」，把回注失败
    /// 混进去会让 V1/V2 的跳帧读数失真（同一个视图会被记成既跳帧又丢注）。
    fn lock_for_resync<'a>(view_ref: &'a ViewRef) -> Option<AsyncMutexGuard<'a, Box<dyn View>>> {
        view_ref.try_lock().ok()
    }

    /// 通过 ui_name 显示 Popup
    /// 遍历所有 view 查找包含 Popup 的 widget_registry 并显示
    pub(crate) fn show_popup_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(popup_id) = reg.find_popup_id() {
                reg.show_popup(popup_id);
            }
        }
    }

    /// 在指定窗口坐标弹出命名上下文菜单（名为 `name` 的 ContextMenu 组件）。
    /// 供 `@contextmenu` 回调解析出右键坐标后调用，在光标处弹出一个可点击菜单。
    /// 返回是否命中并弹出。
    pub(crate) fn show_context_menu(name: &str, x: f32, y: f32) -> bool {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.find_context_menu_id_by_name(name).is_some() {
                return reg.show_context_menu_at(name, x, y);
            }
        }
        false
    }

    /// 编程式注册一条**应用内全局快捷键**：当 `combo` 精确命中时调用当前视图的
    /// `#[callback]` 方法 `handler`（与 DSL `@globalkeydown` 同构，事件 value=组合编码）。
    ///
    /// 实现：分配一个高位合成 widget id（不与真实组件 id 冲突），将
    /// `(合成 id, GlobalKeyDown) -> handler` 登记到各视图的 `callback_handlers`，并把
    /// `(combo, 合成 id)` 存入各视图 `WidgetRegistry::global_shortcuts`。键盘事件只会在
    /// 前台窗口的视图注册表上派发，因此仅活动视图会命中。
    ///
    /// `combo` 接受组合键枚举或 DSL 文本（文本经 [`Shortcut::parse`] 解析，规范编码与
    /// `@keydown` 一致：前缀固定 `Ctrl+Shift+Alt+`、字母小写，如 `"Ctrl+s"`、
    /// `"Ctrl+Shift+d"`、`"Alt+F4"`、`"Ctrl+Enter"`）。内部一律以枚举比较/去重。
    pub(crate) fn register_global_shortcut(combo: impl Into<Shortcut>, handler: &str) {
        let combo: Shortcut = combo.into();
        // 合成 id 从一个极高的高位区间递减，避开真实 layout.id（由低位递增）。
        let synth_id = GLOBAL_SHORTCUT_ID_COUNTER.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);

        // 持久登记：按组合键枚举去重后追加 (合成 id, 组合键, 处理函数名)，供整体重建后回注。
        {
            let mut gs = GLOBAL_SHORTCUTS.write().unwrap();
            gs.retain(|(_, c, _)| c != &combo);
            gs.push((synth_id, combo.clone(), handler.to_string()));
        }

        // 分阶段加锁，杜绝「持有 VIEW_REGISTRY 锁的同时再去锁 widget_registry」的跨注册表嵌套锁：
        // 该嵌套会与其他「先锁 widget 再锁 VIEW」的路径形成潜在锁序反转，埋下死锁隐患。
        // 阶段1：读锁仅快照各视图 widget_registry 的 Arc 后立刻释放，锁窗口内不做任何二次加锁。
        let widget_registries: Vec<Arc<Mutex<WidgetRegistry>>> = {
            let registry = VIEW_REGISTRY.read().unwrap();
            registry.views.values().map(|v| v.widget_registry.clone()).collect()
        };
        // 阶段2：完全不持 VIEW_REGISTRY 锁，逐个仅锁 widget_registry 登记「组合 -> 合成 id」。
        for wr in &widget_registries {
            if let Ok(mut reg) = wr.lock() {
                reg.add_global_shortcut(combo.clone(), synth_id);
            }
        }
        // 阶段3：写锁仅登记 callback_handlers，锁窗口内不再触碰 widget_registry。
        {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            for view_info in registry.views.values_mut() {
                view_info
                    .callback_handlers
                    .insert((synth_id, EventType::GlobalKeyDown), handler.to_string());
            }
        }
    }

    /// 通过 ui_name 隐藏 Popup
    /// 遍历所有 view 查找包含 Popup 的 widget_registry 并隐藏
    pub(crate) fn hide_popup_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(popup_id) = reg.find_popup_id() {
                reg.hide_popup(popup_id);
            }
        }
    }

    /// 通过 ui_name 显示 Dialog
    /// 遍历所有 view 查找包含 Dialog 的 widget_registry 并显示
    pub(crate) fn show_dialog_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(dialog_id) = reg.find_dialog_id() {
                reg.show_dialog(dialog_id);
            }
        }
    }

    /// 通过 ui_name 隐藏 Dialog
    /// 遍历所有 view 查找包含 Dialog 的 widget_registry 并隐藏
    pub(crate) fn hide_dialog_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(dialog_id) = reg.find_dialog_id() {
                reg.hide_dialog(dialog_id);
            }
        }
    }

    /// 按 Dialog 的 `name` 显示对话框：遍历所有 view 的 widget_registry，
    /// 命中同名 Dialog 则注册其 Overlay。
    pub(crate) fn show_dialog_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_dialog_id_by_name(name) {
                reg.show_dialog(id);
            }
        }
    }

    /// 按 Dialog 的 `name` 隐藏对话框（注销 Overlay）。
    pub(crate) fn hide_dialog_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_dialog_id_by_name(name) {
                reg.hide_dialog(id);
            }
        }
    }

    /// 按 Dialog 的 `name` 切换对话框显隐。
    pub(crate) fn toggle_dialog_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_dialog_id_by_name(name) {
                reg.toggle_dialog(id);
            }
        }
    }

    /// 通过 ui_name 显示 Drawer（侧滑抽屉）
    /// 遍历所有 view 查找包含 Drawer 的 widget_registry 并显示
    pub(crate) fn show_drawer_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(drawer_id) = reg.find_drawer_id() {
                reg.show_drawer(drawer_id);
            }
        }
    }

    /// 通过 ui_name 隐藏 Drawer（侧滑抽屉）
    /// 遍历所有 view 查找包含 Drawer 的 widget_registry 并隐藏
    pub(crate) fn hide_drawer_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(drawer_id) = reg.find_drawer_id() {
                reg.hide_drawer(drawer_id);
            }
        }
    }

    /// 按 FloatLayout 的 `name` 显示悬浮窗：遍历所有 view 的 widget_registry，
    /// 命中同名 FloatLayout 则注册其 Overlay。
    pub(crate) fn show_float_layout_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_float_layout_by_name(name) {
                reg.show_float_layout(id);
            }
        }
    }

    /// 按 FloatLayout 的 `name` 隐藏悬浮窗（注销 Overlay）。
    pub(crate) fn hide_float_layout_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_float_layout_by_name(name) {
                reg.hide_float_layout(id);
            }
        }
    }

    /// 按 FloatLayout 的 `name` 切换悬浮窗显隐。
    pub(crate) fn toggle_float_layout_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_float_layout_by_name(name) {
                reg.toggle_float_layout(id);
            }
        }
    }

    /// 按 SpeedDial 的 `name` 显示悬浮按钮：遍历所有 view 的 widget_registry，
    /// 命中同名 SpeedDial 则注册其常驻浮层 Overlay。
    pub(crate) fn show_speed_dial_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_speed_dial_by_name(name) {
                reg.show_speed_dial(id);
            }
        }
    }

    /// 按 SpeedDial 的 `name` 隐藏悬浮按钮（注销 Overlay）。
    pub(crate) fn hide_speed_dial_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_speed_dial_by_name(name) {
                reg.hide_speed_dial(id);
            }
        }
    }

    /// 按 SpeedDial 的 `name` 切换悬浮按钮显隐。
    pub(crate) fn toggle_speed_dial_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_speed_dial_by_name(name) {
                reg.toggle_speed_dial(id);
            }
        }
    }

    /// 按 Dropdown 的 `name` 显示下拉菜单（展开面板并注册 Overlay）。
    pub(crate) fn show_dropdown_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_dropdown_by_name(name) {
                reg.show_dropdown(id);
            }
        }
    }

    /// 按 Dropdown 的 `name` 隐藏下拉菜单（收起面板并注销 Overlay）。
    pub(crate) fn hide_dropdown_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_dropdown_by_name(name) {
                reg.hide_dropdown(id);
            }
        }
    }

    /// 按 Dropdown 的 `name` 切换下拉菜单显隐。
    pub(crate) fn toggle_dropdown_by_name(name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_dropdown_by_name(name) {
                reg.toggle_dropdown(id);
            }
        }
    }

    /// 通过 ui_name 显示 FileDialog（注册 Overlay 模态浮层）。
    pub(crate) fn show_file_dialog_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_file_dialog_id() {
                reg.show_file_dialog(id);
            }
        }
    }

    /// 通过 ui_name 显示 MessageBox（注册 Overlay 模态浮层）。
    pub(crate) fn show_message_box_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_message_box_id() {
                reg.show_message_box(id);
            }
        }
    }

    /// 通过 ui_name 显示 ProgressDialog（注册 Overlay 模态浮层）。
    pub(crate) fn show_progress_dialog_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_progress_dialog_id() {
                reg.show_progress_dialog(id);
            }
        }
    }

    /// 通过 ui_name 显示 AnimalDialog（注册 Overlay 模态浮层）。
    pub(crate) fn show_animal_dialog_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(id) = reg.find_animal_dialog_id() {
                reg.show_animal_dialog(id);
            }
        }
    }

    /// 获取指定 view 中 Canvas 组件的可变引用，执行绘制操作并标记脏。
    /// 先查主注册表；找不到则回退到 ScrollView 内部缓存
    /// （update_region 片段创建的 Canvas 位于插槽 ScrollView 内部，不进主注册表）。
    /// 返回是否找到并绘制了 Canvas。
    pub(crate) fn update_canvas_by_ui_name<F>(_ui_name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        let widget_registries = Self::snapshot_widget_registries();
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            if let Some(canvas_id) = reg.find_canvas_id() {
                if let Some(widget_ptr) = reg.get(canvas_id)
                    && let Ok(mut w) = widget_ptr.lock()
                        && let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                            f(canvas);
                        }
                reg.mark_dirty(canvas_id);
                return true; // 只更新第一个找到的 Canvas
            }
        }
        // 兜底：主注册表无 Canvas → 在 ScrollView 内部缓存中查找并绘制
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_inner_canvas_mut(&mut f) {
                return true;
            }
        }
        false
    }

    /// 遍历所有视图中的**全部** Canvas（主注册表 + 插槽 ScrollView 内部缓存两路都扫），
    /// 每个 Canvas 各回调一次，供多画布场景按 `canvas.id` 分发各自的绘制逻辑。
    ///
    /// **自动触发重绘**：这是「内容已变、需整块重画」的绘制分发入口。命中的画布会被
    /// `mark_dirty`（插槽内部画布则标脏其宿主 ScrollView），同时把所属视图登记为
    /// `needs_full_render`——于是**回调派发结束后框架自动调用的 `render_dirty_window`**
    /// 直接走一次干净的全量渲染。`#[callback]` 回调**无需**再手动
    /// `Application::get_instance().request_redraw()`：既省去「增量 + 另排全量消息」的
    /// 二次提交（只渲染一次），又规避透明/半透明组件在增量路径下的叠印残影。
    /// 若确要增量局部刷新（配合 `damage_rects`），改用 [`update_all_canvases_incremental`]。
    /// 返回回调实际访问到的 Canvas 数量。
    pub(crate) fn update_all_canvases<F>(f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        Self::update_all_canvases_impl(None, f, true)
    }

    /// [`update_all_canvases`] 的**增量**变体：命中画布只 `mark_dirty`（含插槽宿主容器），
    /// **不**登记 `needs_full_render`，交由回调结束后的自动渲染走局部重画——配合
    /// [`Canvas::set_damage_rect`](crate::component::widget::canvas::Canvas::set_damage_rect)
    /// 把绘制裁剪收窄到脏子区，仅重绘变化区域。面向 Chart/ECG/框选等高频局部刷新场景。
    pub(crate) fn update_all_canvases_incremental<F>(f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        Self::update_all_canvases_impl(None, f, false)
    }

    /// [`update_all_canvases`] 的**限定视图**变体：仅在 `view_id` 对应视图的注册表内分发绘制，
    /// 不跨全部视图扫描。多视图并存（原地导航残留、多窗口）时避免误命中其它视图的同名/无 id 画布。
    pub(crate) fn update_canvases_in_view<F>(view_id: ViewId, f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        Self::update_all_canvases_impl(Some(view_id), f, true)
    }

    /// [`update_canvases_in_view`] 的增量变体（不强制全量渲染）。
    pub(crate) fn update_canvases_in_view_incremental<F>(view_id: ViewId, f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        Self::update_all_canvases_impl(Some(view_id), f, false)
    }

    /// 画布分发核心：`scope=Some(view_id)` 时只在**该视图**注册表内分发，`None` 时遍历全部视图；
    /// `force_full=true` 时把实际绘制到画布的视图登记为需全量渲染。
    fn update_all_canvases_impl<F>(scope: Option<ViewId>, mut f: F, force_full: bool) -> usize
    where
        F: FnMut(&mut crate::component::widget::canvas::Canvas),
    {
        // 限定视图：仅取该 view 的注册表（不存在则空）；否则快照全部视图注册表。
        let widget_registries: Vec<Arc<Mutex<WidgetRegistry>>> = match scope {
            Some(view_id) => Self::get_widget_registry_sync(view_id)
                .map(|r| vec![r])
                .unwrap_or_default(),
            None => Self::snapshot_widget_registries(),
        };
        let mut count = 0usize;
        // 逐视图：先扫主注册表 Canvas，再扫插槽 ScrollView 内部 Canvas（两路无交集，不重复绘制）。
        // 记录本视图实际绘制到的画布数，force_full 且命中时把该视图标记为需全量渲染，
        // 使回调后框架自动的 render_dirty_window 一次性干净重绘（替代手动 request_redraw）。
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            let mut painted_here = 0usize;
            for canvas_id in reg.find_all_canvas_ids() {
                if let Some(widget_ptr) = reg.get(canvas_id)
                    && let Ok(mut w) = widget_ptr.lock()
                        && let Some(canvas) = w.as_any_mut().downcast_mut::<crate::component::widget::canvas::Canvas>() {
                            f(canvas);
                            painted_here += 1;
                        }
                reg.mark_dirty(canvas_id);
            }
            // 插槽内部画布：with_all_inner_canvases_mut 绘制后已标脏各自宿主 ScrollView
            painted_here += reg.with_all_inner_canvases_mut(&mut f);
            count += painted_here;
            if force_full && painted_here > 0 {
                reg.request_full_render();
            }
        }
        count
    }

    /// 只读查询指定 `id` 的 Canvas 状态：命中第一个 id 相同的画布时以 `f` 读取并返回结果，
    /// 未找到返回 `None`。
    ///
    /// 与 [`update_all_canvases`] 的关键区别：**本方法绝不 `mark_dirty`**。
    /// `update_all_canvases` 会为遍历到的每个画布标脏（因为它用于「内容已改变、需重画」的绘制分发），
    /// 而 View 在 `on_update` 里往往只想读画布尺寸以检测 resize。若走 `update_all_canvases` 读取，
    /// 会作为副作用把整块画布标脏；而 `on_update` 在**每次**增量重绘后都会被回调（`on_dirty_update`），
    /// 于是「读一次尺寸 → 画布脏 → 下一次任意重绘（如鼠标移动）又全量重画画布 → on_update 再读 → 再脏 ……」
    /// 形成连锁无谓重绘，表现为持续掉帧、卡顿。纯读取请一律改用本方法。
    pub(crate) fn read_canvas_by_id<R, F>(id: &str, f: F) -> Option<R>
    where
        F: FnMut(&crate::component::widget::canvas::Canvas) -> R,
    {
        Self::read_canvas_by_id_scoped(None, id, f)
    }

    /// [`read_canvas_by_id`] 的**限定视图**变体：只在 `view_id` 对应视图的注册表内按 id 命中，
    /// 避免跨全部视图取第一个同名 id 而读到别的（残留）视图里的同名画布。
    pub(crate) fn read_canvas_by_id_in_view<R, F>(view_id: ViewId, id: &str, f: F) -> Option<R>
    where
        F: FnMut(&crate::component::widget::canvas::Canvas) -> R,
    {
        Self::read_canvas_by_id_scoped(Some(view_id), id, f)
    }

    /// 只读查询核心：`scope=Some(view_id)` 时仅扫该视图注册表，`None` 时遍历全部视图取首个命中。
    /// 绝不 `mark_dirty`（副作用契约见 [`read_canvas_by_id`]）。
    fn read_canvas_by_id_scoped<R, F>(scope: Option<ViewId>, id: &str, mut f: F) -> Option<R>
    where
        F: FnMut(&crate::component::widget::canvas::Canvas) -> R,
    {
        // 锁序规范（见 handle_inner_event / Application::get_window_id_by_view_id）：
        // **先取注册表句柄、再逐个 lock**。限定视图时经 get_widget_registry_sync 拿到该 view
        // 的真实共享 Arc<Mutex<WidgetRegistry>>（std 锁，非深拷贝）；snapshot 路径返回的已是
        // owned Vec，drop 空操作即消除持读锁期间锁 registry 与全量 draw()（持 registry 等 windows
        // 写锁）构成 ABBA 死锁的隐患。
        let widget_registries: Vec<Arc<Mutex<WidgetRegistry>>> = match scope {
            Some(view_id) => Self::get_widget_registry_sync(view_id)
                .map(|r| vec![r])
                .unwrap_or_default(),
            None => Self::snapshot_widget_registries(),
        };
        for widget_registry in widget_registries {
            let reg = widget_registry.lock().unwrap();
            // ① 主注册表顶层 Canvas
            for canvas_id in reg.find_all_canvas_ids() {
                if let Some(widget_ptr) = reg.get(canvas_id)
                    && let Ok(w) = widget_ptr.lock()
                        && let Some(canvas) = w.as_any().downcast_ref::<crate::component::widget::canvas::Canvas>()
                            && canvas.id == id {
                                return Some(f(canvas));
                            }
            }
            // ② 插槽 ScrollView 内部缓存 Canvas：放进滚动容器的画布不在主注册表顶层，
            // 仅扫 find_all_canvas_ids 会漏读；此处只读补扫内层缓存（不 mark_dirty）。
            if let Some(result) = reg.read_inner_canvas_by_id(id, &mut f) {
                return Some(result);
            }
        }
        None
    }

    /// 按 DSL `id` 命中 Canvas、登记本帧脏子矩形（绝对逻辑像素 `x,y,w,h`）并标脏，
    /// 供回调结束后框架自动的 `render_dirty_window` 走**增量**重绘——`Canvas::render` 会把
    /// 绘制裁剪收窄到该子区，仅重绘变化区域。**无需**再手动 `request_redraw_dirty()`。
    /// 面向 Chart/Surface/富交互画布「局部内容变化」的高性能场景。基于增量分发
    /// [`update_all_canvases_incremental`]（主注册表画布自动标脏、不强制全量）。
    pub(crate) fn set_canvas_damage_rect(id: &str, x: f32, y: f32, width: f32, height: f32) {
        let id = id.to_string();
        Self::update_all_canvases_incremental(|canvas| {
            if canvas.id == id {
                canvas.set_damage_rect(x, y, width, height);
            }
        });
    }

    /// 按 DSL `id` 命中 Canvas 并清空其脏子矩形，恢复整画布绘制路径（全量重绘前调用）。
    pub(crate) fn clear_canvas_damage_rects(id: &str) {
        let id = id.to_string();
        Self::update_all_canvases(|canvas| {
            if canvas.id == id {
                canvas.clear_damage_rects();
            }
        });
    }

    /// 只读获取指定视图当前记录的**窗口逻辑尺寸** `(宽, 高)`。
    ///
    /// 该值由 `handle_window_resize` 在每次窗口尺寸变化时写入 `VIEW_REGISTRY`。
    /// 面向应用侧的 **resize 重绘契约**：对于 `.ui` 中写成**固定尺寸**（如 `width:420px`）的
    /// Canvas/Surface，其 `canvas.width/height` 不随窗口最大化而变，故「比对画布尺寸」的 evenodd
    /// 式检测对它们无效；但 resize 会整树重建、清空画布 shapes 造成白屏。此时唯一可靠的 resize 信号
    /// 是**窗口尺寸**——用它做快照比对即可在 resize 后精准触发一次重绘，且不会像 `update_all_canvases`
    /// 那样误标脏引发连锁重绘。
    pub(crate) fn view_window_size(view_id: ViewId) -> Option<(f32, f32)> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get(view_id).map(|v| (v.window_width as f32, v.window_height as f32))
    }

    /// 遍历所有视图，按 `pub_name` 命中第一个同名 RichEditor，执行回调 `f` 并标脏宿主 widget 触发重绘。
    /// 供 View 命令式改写富文本内容（如内联插图、批量设置样式）后自动重绘。返回是否命中。
    pub(crate) fn richtext_hit_by_name<F>(name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::rich_text::RichEditor),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_richtext_by_name(name, &mut f) {
                return true;
            }
        }
        false
    }

    /// 向指定 `name` 的 RichEditor 在光标处内联插入一张图片（`path` 由原生文件选择器返回）。
    /// 便捷封装 [`richtext_hit_by_name`]，命中即插入并自动标脏重绘。返回是否命中该编辑器。
    pub(crate) fn richtext_insert_image(name: &str, path: &str) -> bool {
        Self::richtext_hit_by_name(name, |rich| rich.insert_image(path))
    }

    /// 按 DSL `id` **写文本**的唯一入口（`advice 10.9③` + `10.11` 路线 A）。
    ///
    /// 与 `with_widget_by_id(|l: &mut Label| l.set_text(..))` 的差别不只是省一行——那条路
    /// **直接改字段**，绕过了 [`WidgetRegistry::set_widget_attr`] 里那套 C8 判据
    /// （`Label::text_change_needs_full_render`：本件能否自擦净上一帧的像素）：既可能不登记脏
    /// （画面停在旧值），也可能该请整帧却只走增量（无底色 Label 的旧字形与新字形叠印）。
    /// 本函数把写文本折回**同一条腿**——判据、去重、标脏、`needs_full_render` 全按
    /// `set_widget_attr(id, "text", ..)` 的口径走，与 `{{}}` 绑定重放完全同源。
    ///
    /// 判据 ④ 段的「新文本宽上界」也因此能吃到渲染侧实测值（`label::text_ink_memo`）：
    /// 时钟/计数器这类循环文案一次画过之后不再请整帧（`render.full` 从每秒 1 条降到 0）。
    ///
    /// 命中范围：**主注册表内、DSL `id:` 已登记**的 Label。宿主内部件（Tab 页内容 / Splitter
    /// 面板内）本就没有 DSL 索引，且它们走 `set_inner_attr_penetrating` 一律请整帧（保守但
    /// 正确），无需也不该经本函数。
    /// 类型必须核对：同一个 `id:` 撞到别的控件上时静默写文本比不写更糟（`set_attr` 对不认识
    /// 的属性是无害 no-op，但这里会让调用方误以为「文案已换」）。
    pub fn set_label_text(id: &str, text: &str) -> bool {
        if id.is_empty() {
            return false;
        }
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            let Some((wid, ptr)) = reg.resolve_dsl_id(id) else { continue };
            let is_label = ptr
                .lock()
                .map(|w| w.as_any().is::<crate::component::widget::label::Label>())
                .unwrap_or(false);
            if !is_label {
                continue;
            }
            reg.set_widget_attr(wid, "text", text);
            return true;
        }
        Self::warn_id_miss::<crate::component::widget::label::Label>("任一视图", id);
        false
    }

    /// 通配版：按 DSL 字符串 `id` 命中任意组件类型 `T` 并执行回调（命中后自动标脏宿主 widget
    /// 触发重绘）。泛型参数 `T` 为带字符串 `id` 的组件类型（其 `Widget::dsl_id()` 由
    /// `create_widget` 从 `id:` 属性回填）。遍历所有视图注册表，命中一个即短路；需要精确
    /// 定位指定视图时改用 [`Self::with_widget_by_id_in_view`]。取代逐组件手写的 `with_xxx_by_id`。
    /// ```ignore
    /// WidgetFactory::with_widget_by_id::<Mask>("dim_mask", |m| m.visible = false);
    /// ```
    pub(crate) fn with_widget_by_id<T, F>(id: &str, mut f: F) -> bool
    where
        T: crate::component::widget::widget_trait::Widget + 'static,
        F: FnMut(&mut T),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_widget_by_id::<T, _>(id, &mut f) {
                return true;
            }
        }
        // 以前这里直接 `false` 返回、**完全静默**，业务只能自己猜
        // 「是 id 写错了，还是那个件根本不在寻址通道里」。
        Self::warn_id_miss::<T>("任一视图", id);
        false
    }


    /// 按 `(view_id, DSL id)` 通配命中视图内任意组件类型 `T`：只在指定视图注册表内查找，
    /// 规避多视图 Include 同一 `.ui`（或导航残留旧视图）时同名 `id` 命中错误视图的歧义。
    pub(crate) fn with_widget_by_id_in_view<T, F>(view_id: ViewId, id: &str, mut f: F) -> bool
    where
        T: crate::component::widget::widget_trait::Widget + 'static,
        F: FnMut(&mut T),
    {
        if let Some(widget_registry) = Self::get_widget_registry_sync(view_id) {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_widget_by_id::<T, _>(id, &mut f) {
                return true;
            }
        }
        Self::warn_id_miss::<T>(&format!("view {view_id}"), id);
        false
    }

    /// **只读**版按 DSL id 取组件并求值：不标脏、不改状态。
    /// 与 [`Self::with_widget_by_id`] 的分工：那条「改控件」（命中即标脏），本条「查几何/状态」。
    /// 逐视图注册表询问，首个命中即返回（与命令式入口同一寻址口径）。
    pub(crate) fn peek_widget_by_id<T, R, F>(id: &str, f: F) -> Option<R>
    where
        T: crate::component::widget::widget_trait::Widget + 'static,
        F: Fn(&T) -> R,
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let reg = widget_registry.lock().unwrap();
            if let Some(out) = reg.peek_widget_by_id::<T, R, _>(id, &f) {
                return Some(out);
            }
        }
        Self::warn_id_miss::<T>("任一视图", id);
        None
    }

    /// [`Self::with_widget_by_id`] 的**让路版**：`VIEW_REGISTRY` 或任一 `widget_registry`
    /// 正被占着就立刻返回 `false`，绝不 park。
    ///
    /// 语义是「这一拍跳过」，因此**只能用于可丢的通道**（视频推帧、只读探测）。返回 `false`
    /// 既可能是「撞锁」也可能是「id 未命中」，调用方若需要区分（一次性 API），用
    /// [`Self::snapshot_widget_registries_try`] + 有界重试自建语义，别指望这里报错。
    pub(crate) fn with_widget_by_id_try<T, F>(id: &str, mut f: F) -> bool
    where
        T: crate::component::widget::widget_trait::Widget + 'static,
        F: FnMut(&mut T),
    {
        let Some(registries) = Self::snapshot_widget_registries_try() else { return false };
        for widget_registry in registries {
            let Ok(mut reg) = widget_registry.try_lock() else { continue };
            if reg.with_widget_by_id::<T, _>(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// [`Self::peek_widget_by_id`] 的**让路版**：撞锁返回 `None`（不告警——高频路径每帧都会
    /// 撞，告警会刷屏；真·id 写错的诊断仍由阻塞版承担）。
    pub(crate) fn peek_widget_by_id_try<T, R, F>(id: &str, f: F) -> Option<R>
    where
        T: crate::component::widget::widget_trait::Widget + 'static,
        F: Fn(&T) -> R,
    {
        let registries = Self::snapshot_widget_registries_try()?;
        for widget_registry in registries {
            let Ok(reg) = widget_registry.try_lock() else { continue };
            if let Some(out) = reg.peek_widget_by_id::<T, R, _>(id, &f) {
                return Some(out);
            }
        }
        None
    }

    /// 按 DSL `id:` 寻址**全部视图都没命中**时的一次告警。
    ///
    /// 为何需要：`with_widget_by_id*` / `peek_widget_by_id` 返回的是 `bool`/`Option`，落空时
    /// 过去不留下任何痕迹 ⇒ 表现为「测试全绿、真机上那个控件就是不刷新」（的病例：
    /// 常驻层里被 Badge 包住的 `Label(user_label)` 永远显示静态文案）。本告警把两种可修正的成因
    /// 直接告知调用方：① `id:` 拼写不符；② 该件是宿主内部子件，而宿主未实现 `inner_dsl_entries`。
    ///
    /// 去重按 `(范围, 类型, id)`：命令式刷新常被重复调用（定时器 / 每帧 / 多个事件入口），
    /// 不去重会把日志刷满。空 `id` 不报——那是「按 id 寻址」已文档化的合法 no-op 口径。
    fn warn_id_miss<T: crate::component::widget::widget_trait::Widget + 'static>(scope: &str, id: &str) {
        if id.is_empty() {
            return;
        }
        static WARNED: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));
        let full = std::any::type_name::<T>();
        let short = full.rsplit("::").next().unwrap_or(full);
        let key = format!("{scope}|{short}|{id}");
        {
            let mut guard = WARNED.lock().unwrap_or_else(|e| e.into_inner());
            if !guard.insert(key) {
                return;
            }
        }
        tracing::warn!(
            "按 DSL id 寻址落空：{scope} 里找不到 id 为 '{id}' 的 {short} ⇒ 回调未执行。\
             请核对 `id:` 拼写；若该件写在宿主内部（Badge / ScrollView / Tab / Splitter / Dialog /\
             Drawer / FloatLayout），需宿主实现 `Widget::inner_dsl_entries` 才会进入这条寻址通道"
        );
    }

    /// 路由**已命中 handler 名**、但既没有宿主同名 `#[callback]` 方法
    /// 也没有共享实现时的一次告警。
    ///
    /// 立项形态很典型：测试全绿、日志一片空白、真机上「按钮按下去毫无反应」。过去只有
    /// `tracing::debug!` 一行（-A 只补了门控计数，没改默认可见性），而 `Include` 片段
    /// 内联后这个静默面会成倍放大（片段名进了宿主路由表、宿主却没抄那份转发壳）。
    ///
    /// 去重按 `(view_id, handler 名)`：一个没人实现的按钮可以被反复点，每次一条会刷屏。
    /// 共享表条数走廉价途径直读（`global_callback_count`）；宿主路由条数必须碰
    /// `VIEW_REGISTRY`，而本调用点**正持着该视图的异步锁**，故用 `try_read`——绝不在此
    /// 阻塞（拿不到就打 `-`，缺信息比死锁可取）。锁与回调同一 UI 线程，无真并发写。
    fn warn_unhandled_callback(view_id: ViewId, handler_name: &str, event: &Event) {
        static WARNED: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));
        let key = format!("{view_id}|{handler_name}");
        {
            let mut guard = WARNED.lock().unwrap_or_else(|e| e.into_inner());
            if !guard.insert(key) {
                return;
            }
        }
        // 只持**极短**读锁且 `try_read` 不阻塞；取完立即释放，不在锁内做格式化以外的任何事。
        let route_len = VIEW_REGISTRY
            .try_read()
            .ok()
            .and_then(|r| r.views.get(&view_id).map(|vi| vi.callback_handlers.len()))
            .map(|n| n.to_string())
            .unwrap_or_else(|| "-".to_string());
        tracing::warn!(
            "回调无人处理：view={view_id} widget={} event={:?} 的路由指向 handler `{handler_name}`，\
             但该视图既没有同名 `#[callback]` 方法、共享回调表里也未登记它 ⇒ 本次交互不会做任何事。\
             现场读数：该视图已登记路由 {route_len} 条、共享回调表 {} 条。二选一：给宿主补上同名\
             `#[callback]` 方法，或登记一次共享实现（`global_api::register_global_callback_fn`）。",
            event.widget_id,
            event.event_type,
            crate::event::callback::global_callback_count()
        );
    }

    /// 按 DSL id 只读查询表格某单元格的**屏幕矩形**。
    /// `None` = 未找到该 id 的表格，或该格当前不可见（越界 / 属折叠组）——
    /// 几何口径见 [`Table::cell_rect`](crate::component::widget::table::Table::cell_rect)。
    pub(crate) fn table_cell_rect(id: &str, row: usize, col: usize) -> Option<crate::component::widget::table::TableCellRect> {
        Self::peek_widget_by_id::<crate::component::widget::table::Table, _, _>(id, |t| t.cell_rect(row, col))
            .flatten()
    }

    /// 按 DSL id 只读取出表格**拉伸后实际生效的各列宽**（非 DSL 字面值）。
    /// `None` = 未找到该 id 的表格（空表为 `Some(vec![])`，与「找不到」可区分）。
    pub(crate) fn table_column_widths(id: &str) -> Option<Vec<f32>> {
        Self::peek_widget_by_id::<crate::component::widget::table::Table, _, _>(id, |t| t.column_widths())
    }

    /// 按 DSL 字符串 `id` 命中一个 Tree 并执行回调（如 expand_all / set_checked_synced），
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    /// 供 View 在数据绑定同步完成后命令式初始化/刷新树状态。
    pub(crate) fn with_tree_by_id<F>(id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tree::Tree),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_tree_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 `(view_id, DSL id)` 精确定位一个 Tree：只在指定视图的注册表内查找，规避多视图
    /// Include 同一 `.ui`（或导航残留旧视图）时同名 `id` 命中错误（非焦点/陈旧）视图的歧义。
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_tree_by_id_in_view<F>(view_id: ViewId, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tree::Tree),
    {
        if let Some(widget_registry) = Self::get_widget_registry_sync(view_id) {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_tree_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 Tab 并执行回调（如运行时切换 tab_position），
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_tab_by_id<F>(id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tab::TabControl),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_tab_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 `(view_id, DSL id)` 精确定位一个 Tab：只在指定视图的注册表内查找，规避多视图
    /// Include 同一 `.ui`（或导航残留旧视图）时同名 `id` 命中错误（非焦点/陈旧）视图的歧义。
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_tab_by_id_in_view<F>(view_id: ViewId, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::tab::TabControl),
    {
        if let Some(widget_registry) = Self::get_widget_registry_sync(view_id) {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_tab_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 导航 fragment 的目标视图内按 `TabPage.value` 选中对应页。
    pub(crate) fn select_tab_by_value(view_id: ViewId, value: &str) -> bool {
        let Some(reg) = Self::get_widget_registry_sync(view_id) else { return false };
        reg.lock().unwrap().select_tab_by_value(value)
    }

    /// 皮肤分组切换后，对**所有已建视图**重放 Style 样式属性（不重建 widget）。
    ///
    /// 组件树缓存的是「已烘样式」的版本，故这里先克隆、由 `style_sheet::apply_to_tree`
    /// 按 inline 快照 + 新分组重算，再逐属性 diff 下发到活 widget 并请求全量重绘。
    /// 换肤契约第 ①② 环：对已建视图重放声明式样式并刷新继承底色（见 `style_sheet::set_style_tokens`）。
    /// 单独调用不足以完成换肤——直读 token 的自绘组件还需第 ③ 环 `request_full_render_for_all_views`。
    pub(crate) fn reapply_styles_to_live_views() {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        for view in view_registry.views.values_mut() {
            let mut styled = view.components.clone();
            crate::ui::style_sheet::apply_to_tree_with_overrides(&mut styled, &view.runtime_selector_attrs);
            // 同步运行期选择器样式账，供后续 `refresh_selector_styles` 正确 diff 回落。
            let mut applied = HashMap::new();
            for c in &styled {
                Self::collect_styles(c, &mut applied);
            }
            view.runtime_style_applied = applied;
            let mut changes: Vec<(u64, String, String)> = Vec::new();
            fn collect(
                old: &[Component],
                new: &[Component],
                changes: &mut Vec<(u64, String, String)>,
            ) {
                for (o, n) in old.iter().zip(new.iter()) {
                    if o.id != n.id {
                        continue;
                    }
                    let ov = huiyu_gui_ui::tree::style::current_style_values(o);
                    let nv = huiyu_gui_ui::tree::style::current_style_values(n);
                    for (key, val) in &nv {
                        if ov.get(key) != Some(val) {
                            changes.push((n.id, key.clone(), val.clone()));
                        }
                    }
                    collect(&o.children, &n.children, changes);
                }
            }
            collect(&view.components, &styled, &mut changes);
            let mut reg = view.widget_registry.lock().unwrap();
            // 自绘组件模板子件不在主 widget 表内，统一经 Widget::sync_template_styles 同步。
            reg.reapply_template_styles(&styled);
            // 祖先纯色（如 .skin-bar 的 var(--bar-bg)）变了，透明子件渲染时用来铺底/擦除的
            // 构建期烘焙色也必须同步刷新，否则顶栏会出现旧皮肤色的条纹块。
            crate::component::widget::widget_trait::refresh_inherited_bg(&reg, &styled);
            if changes.is_empty() {
                continue;
            }
            // advice #53：`view.components` 必须保留原始 `var(--token)` 引用作为样式重放源；
            // 若将其覆盖为 token 展开后的 `styled`，下一次换肤便再也辨不出哪些属性随 token 变化
            //（表现为默认值→护眼绿正常，护眼绿→默认蓝侧栏等 Splitter 面板底色残留旧皮肤）。
            for (id, key, val) in changes {
                let widget_key = huiyu_gui_ui::tree::style::widget_attr_for_style_prop(&key);
                reg.set_widget_attr(id, widget_key, &val);
            }
            reg.request_full_render();
        }
    }

    /// 换肤时作废所有含 `var(--token)` 绑定的求值快照（不动视图数据锁，可与重放同帧调用）。
    ///
    /// 最小绑定重放按「字段值变没变」跳过未变字段；像侧栏选中竖条
    /// `{{side_active == index ? "var(--primary)" : "transparent"}}` 这类绑定只依赖
    /// `side_active`，换肤时该字段没变 ⇒ 不清快照就不会重新求值，活件停在旧皮肤色。
    pub(crate) fn invalidate_token_binding_stamps() {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        for view in view_registry.views.values_mut() {
            let token_fields: Vec<String> = view
                .field_attrs
                .iter()
                .filter(|(_, bs)| bs.iter().any(|b| b.expr.contains("var(--")))
                .map(|(field, _)| field.clone())
                .collect();
            for field in token_fields {
                view.field_stamp.remove(&field);
            }
        }
    }

    /// 换肤契约第 ③ 环：请求所有已建视图全量重绘（见 `style_sheet::set_style_tokens`）。
    /// 确保 Pagination / Table 图标等直读 token 的自绘组件同步换色；
    /// 即使本轮没有任何声明式属性变化也必须触发。
    pub(crate) fn request_full_render_for_all_views() {
        for reg in Self::snapshot_widget_registries() {
            if let Ok(mut reg) = reg.lock() {
                reg.request_full_render();
            }
        }
    }

    /// 按 DSL 字符串 `id` 命中一个 List 并执行回调（如命令式设置选中项索引以同步高亮），
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_list_by_id<F>(id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::list::List),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_list_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 `(view_id, DSL id)` 精确定位一个 List：只在指定视图的注册表内查找，规避多视图
    /// Include 同一 `.ui`（或导航残留旧视图）时同名 `id` 命中错误（非焦点/陈旧）视图的歧义。
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_list_by_id_in_view<F>(view_id: ViewId, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::list::List),
    {
        if let Some(widget_registry) = Self::get_widget_registry_sync(view_id) {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_list_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 ScrollView 并执行回调（程序化设置横/纵向滚动偏移等，
    /// 如分屏对比里两条滚动条同步联动）。命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_scrollview_by_id<F>(id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scrollview::ScrollView),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_scrollview_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 `(view_id, DSL id)` 精确定位一个 ScrollView：只在指定视图的注册表内查找，规避多视图
    /// Include 同一 `.ui`（或导航残留旧视图）时同名 `id` 命中错误（非焦点/陈旧）视图的歧义。
    /// 命中后自动标脏宿主 widget 触发重绘。返回是否命中。
    pub(crate) fn with_scrollview_by_id_in_view<F>(view_id: ViewId, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scrollview::ScrollView),
    {
        if let Some(widget_registry) = Self::get_widget_registry_sync(view_id) {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_scrollview_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 MenuBar 并执行回调（增删顶级菜单、改写其 submenu），
    /// 命中后自动标脏重绘。供 View 在 `on_create` / 回调中动态编辑菜单。
    /// ```ignore
    /// WidgetFactory::with_menu_bar_by_id("main_menu", |mb| {
    /// use huiyu_gui_core::component::widget::menu_bar::MenuItem;
    /// if let Some(top) = mb.menus_mut().iter_mut().find(|m| m.label == "文件") {
    /// let sub = top.submenu.get_or_insert_with(Vec::new);
    /// sub.push(MenuItem::new("另存为").with_click_handler("on_menu_save_as"));
    /// }
    /// });
    /// ```
    pub(crate) fn with_menu_bar_by_id<F>(id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::menu_bar::MenuBar),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_menu_bar_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 `(view_id, DSL id)` 精确定位一个 MenuBar：只在指定视图的注册表内查找，规避多视图
    /// Include 同一 `.ui`（或导航残留旧视图）时同名 `id` 命中错误（非焦点/陈旧）视图的歧义。
    /// 命中后自动标脏重绘。返回是否命中。
    pub(crate) fn with_menu_bar_by_id_in_view<F>(view_id: ViewId, id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::menu_bar::MenuBar),
    {
        if let Some(widget_registry) = Self::get_widget_registry_sync(view_id) {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_menu_bar_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 DSL 字符串 `id` 命中一个 Scene3D 并执行回调（命令式增删实体/改属性）。
    /// 命中后自动标脏宿主 widget，下帧 present 重新收集视口合成。仅 `3d` feature 下存在。
    /// ```ignore
    /// WidgetFactory::with_scene3d_by_id("main_scene", |s| {
    /// use huiyu_gui_core::component::widget::scene3d::EntityDesc;
    /// let mut e = EntityDesc::default();
    /// e.name = "new".to_string();
    /// e.position = [2.0, 0.0, 0.0];
    /// s.add_entity(e);
    /// });
    /// ```
    #[cfg(feature = "3d")]
    pub(crate) fn with_scene3d_by_id<F>(id: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::scene3d::Scene3D),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_scene3d_by_id(id, &mut f) {
                return true;
            }
        }
        false
    }

    /// 按 `name` 命中一个 ContextMenu 并执行回调（动态改写菜单树 items），命中后自动标脏。
    pub(crate) fn with_context_menu_by_name<F>(name: &str, mut f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::context_menu::ContextMenu),
    {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.with_context_menu_by_name(name, &mut f) {
                return true;
            }
        }
        false
    }

    /// 便捷：整体替换名为 `name` 的 ContextMenu 的菜单树（自动标脏；弹出中则重建 Overlay）。
    pub(crate) fn set_context_menu_items(name: &str, items: Vec<crate::component::widget::context_menu::ContextMenuItem>) -> bool {
        Self::with_context_menu_by_name(name, move |menu| menu.set_items(items.clone()))
    }

    /// 只读取指定 `name` 的 RichEditor 当前纯文本（不含样式标记），用于统计字数等。未找到返回 `None`。
    pub(crate) fn richtext_get_plain(name: &str) -> Option<String> {
        for widget_registry in Self::snapshot_widget_registries() {
            let reg = widget_registry.lock().unwrap();
            if let Some(plain) = reg.read_richtext_plain(name) {
                return Some(plain);
            }
        }
        None
    }

    /// 遍历所有视图中的**全部** Surface（主注册表 + 插槽 ScrollView 内部缓存两路都扫），
    /// 每个 Surface 各回调一次，供多曲面场景按 `surface.id` 分发各自的绘制逻辑。
    ///
    /// **自动触发重绘**：与 [`update_all_canvases`] 同构——命中的曲面会被 `mark_dirty`
    /// （插槽内部曲面则标脏其宿主 ScrollView），并把所属视图登记为 `needs_full_render`，
    /// 使回调结束后框架自动的 `render_dirty_window` 一次性干净重绘。`#[callback]` 回调
    /// **无需**再手动 `Application::get_instance().request_redraw()`。
    /// 返回回调实际访问到的 Surface 数量。
    pub(crate) fn update_all_surfaces<F>(mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface),
    {
        let widget_registries = Self::snapshot_widget_registries();
        let mut count = 0usize;
        // 逐视图：先扫主注册表 Surface，再扫插槽 ScrollView 内部 Surface（两路无交集）。
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            let mut painted_here = 0usize;
            for surface_id in reg.find_all_surface_ids() {
                if let Some(widget_ptr) = reg.get(surface_id)
                    && let Ok(mut w) = widget_ptr.lock()
                        && let Some(surface) = w.as_any_mut().downcast_mut::<crate::component::widget::surface::Surface>() {
                            f(surface);
                            painted_here += 1;
                        }
                reg.mark_dirty(surface_id);
            }
            // 插槽内部曲面：with_all_inner_surfaces_mut 绘制后已标脏各自宿主 ScrollView
            painted_here += reg.with_all_inner_surfaces_mut(&mut f);
            count += painted_here;
            if painted_here > 0 {
                reg.request_full_render();
            }
        }
        count
    }

    /// 连续帧源（如 Camera 帧上屏）的**增量**曲面分发：遍历全部视图的 Surface（主注册表 +
    /// 插槽内部），逐个回调；仅当回调返回 `true`（实际绘制）才标脏该曲面/其宿主 ScrollView。
    ///
    /// 与 [`update_all_surfaces`] 的关键区别：**不**登记 `needs_full_render`——命中的曲面
    /// 只随 `mark_dirty` 走增量重绘（只重画曲面那块矩形）。Surface::render 每帧先铺自身
    /// 背景再裁剪输出前台缓冲，增量路径无残影；而全量路径会把整窗所有组件（含全部文本）
    /// 随视频帧率重 raster，连续帧场景下 CPU 开销不可接受。返回命中曲面数。
    pub(crate) fn paint_surfaces_matching<F>(mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface) -> bool,
    {
        let widget_registries = Self::snapshot_widget_registries();
        let mut count = 0usize;
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            // 主注册表：先锁 widget 回调、释锁后再标脏（与原路径锁序一致）
            for surface_id in reg.find_all_surface_ids() {
                let mut hit = false;
                if let Some(widget_ptr) = reg.get(surface_id)
                    && let Ok(mut w) = widget_ptr.lock()
                        && let Some(surface) = w.as_any_mut().downcast_mut::<crate::component::widget::surface::Surface>() {
                            hit = f(surface);
                        }
                if hit {
                    reg.mark_dirty(surface_id);
                    count += 1;
                }
            }
            // 插槽内部曲面：谓词版仅命中时标脏宿主 ScrollView
            count += reg.paint_all_inner_surfaces_matching(&mut f);
        }
        count
    }

    /// **定向更新单个 Surface**：按 DSL `id` 精确命中一个曲面并回调，只标脏**该**曲面
    /// （走增量重绘、**不**登记 `needs_full_render`），避免 [`update_all_surfaces`] 那种
    /// 「一次 tick 遍历全应用所有曲面」的成本；随 UI 变重不再线性变贵。
    ///
    /// 寻址走 [`Self::with_widget_by_id`] 的 O(1) `dsl_index` 主路径，同时兼容插槽
    /// ScrollView / Tab / Splitter / Dialog 等宿主内部件（容器递归下钻），业务不必再
    /// 按 `surface.id.strip_prefix("…")` 字符串匹配定位。空 `id` 直接返回 `false`。
    /// 返回是否命中；命中即已标脏，回调结束后框架自动 `render_dirty_window` 一次干净重绘。
    /// ```ignore
    /// // 只更新一格视频：从采集队列取一帧贴上去
    /// global_api::update_surface("rtc_cell_0", |s| s.set_frame_premultiplied(frame, w, h));
    /// ```
    pub(crate) fn update_surface<F>(id: &str, f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::surface::Surface),
    {
        // 让路版：视频推帧跑在 UI 泵回调里，park 在 widget 锁上就是 10.10 的冻屏现场。
        // 丢一拍由下一帧（33ms 后）自然补上，不会留可见残影。
        Self::with_widget_by_id_try::<crate::component::widget::surface::Surface, _>(id, f)
    }

    /// [`update_surface`] 的**多 id 版**：按给定 id 列表逐个命中并回调，命中即各自标脏走
    /// 增量重绘；用于「同时更新 6 格视频 + 1 屏共享」这类**少量目标 + 高频 tick**的场景。
    /// 返回实际命中数量——为 0 时可据此回退 [`update_all_surfaces`] 全量兜底。
    pub(crate) fn update_surfaces<F>(ids: &[&str], mut f: F) -> usize
    where
        F: FnMut(&mut crate::component::widget::surface::Surface),
    {
        let mut count = 0usize;
        for id in ids {
            if Self::update_surface(id, &mut f) {
                count += 1;
            }
        }
        count
    }

    /// [`update_surface`] 的**限定视图**变体：只在 `view_id` 对应视图注册表内查找，规避
    /// 多视图 Include 同名 `id`（或导航残留旧视图）命中错误视图的歧义。
    pub(crate) fn update_surface_in_view<F>(view_id: ViewId, id: &str, f: F) -> bool
    where
        F: FnMut(&mut crate::component::widget::surface::Surface),
    {
        Self::with_widget_by_id_in_view::<crate::component::widget::surface::Surface, _>(view_id, id, f)
    }

    /// 便捷门面：按 DSL `id` 命中一个 Surface 并贴上一帧 RGBA 图像（**未预乘**），
    /// 缩放模式取该曲面 DSL 声明的 `fit`（未声明默认 `contain`）。命中即自动标脏、
    /// 走增量重绘，无需再手触 `request_redraw`。返回是否命中；配套 API 见
    /// [`Surface::set_frame`](crate::component::widget::surface::Surface::set_frame)。
    /// ```ignore
    /// // 应用采集线程把一帧画面直接甩给曲面：无 lock/clear/add_shape/post 四步样板
    /// global_api::set_surface_frame("preview", std::sync::Arc::new(rgba), w, h);
    /// ```
    pub(crate) fn set_surface_frame(id: &str, rgba: std::sync::Arc<Vec<u8>>, fw: u32, fh: u32) -> bool {
        Self::update_surface(id, move |s| s.set_frame(rgba.clone(), fw, fh))
    }

    /// [`set_surface_frame`] 的**已预乘**变体：跳过每帧整幅 alpha 转换（视频/摄像头帧
    /// alpha 常恒为 255，源像素即预乘结果）。参见
    /// [`Surface::set_frame_premultiplied`](crate::component::widget::surface::Surface::set_frame_premultiplied)。
    pub(crate) fn set_surface_frame_premultiplied(id: &str, rgba: std::sync::Arc<Vec<u8>>, fw: u32, fh: u32) -> bool {
        Self::update_surface(id, move |s| s.set_frame_premultiplied(rgba.clone(), fw, fh))
    }

    // ===== Surface 高频刷新（GPU 流层桥）=====
    //
    // 见 [`Surface::attach_stream`] 的注释：wgpu 后端下把视频帧从 CPU 双缓冲升级到
    // 层自持纹理直传，绕过 UI 光栅；其他后端静默回落 CPU，业务代码不分叉。

    /// 按 DSL `id` 挂接一个 Surface 的 GPU 流层（转发
    /// [`Surface::attach_stream`](crate::component::widget::surface::Surface::attach_stream)）。
    /// 返回 `true` = 命中且挂接成功；`false` = id 未命中或后端不支持（后者会自动回落
    /// CPU 双缓冲，`set_surface_frame_premultiplied` 依然有效）。同 id 幂等。
    /// 常见调用时机：`on_create` 后手动挂接；也可由 DSL `stream: "true"` 自动触发。
    pub(crate) fn attach_surface_stream(id: &str) -> bool {
        // 挂接是**一次性 API**：`attach_stream` 成功一次之后该曲面才走 GPU 直传，丢一次就永久
        // 回落 CPU 双缓冲——而现场没有任何报错（只表现为 CPU 高、帧率上不去），极难归因。
        // 所以这里不能沿用推帧通道的「忙就跳过」（`with_widget_by_id_try`）：撞锁时**记一次
        // 8ms 后的重试**（上限 [`ATTACH_RETRIES`] 轮 ≈160ms，覆盖一次 resize 全量重建）。
        //
        // 「撞锁」与「id 写错 / 后端不支持」由此区分开：后者每轮立刻得到确定结论
        // （`hit && !ok` 或 `!hit && !pending`），自行停账，不会空转。
        let mut ok = false;
        let mut hit = false;
        let mut pending = false;
        match Self::snapshot_widget_registries_try() {
            Some(registries) => {
                for widget_registry in registries {
                    let Ok(mut reg) = widget_registry.try_lock() else {
                        pending = true;
                        continue;
                    };
                    if reg.with_widget_by_id::<crate::component::widget::surface::Surface, _>(
                        id,
                        &mut |s: &mut crate::component::widget::surface::Surface| ok = s.attach_stream(),
                    ) {
                        hit = true;
                        break;
                    }
                }
            }
            None => pending = true,
        }
        if hit {
            Self::clear_attach_retry(id);
            return ok;
        }
        if pending {
            Self::retry_attach_stream_later(id);
        } else {
            Self::clear_attach_retry(id);
        }
        false
    }

    /// 挂接撞锁后的重试上限（轮）：8ms × 20 ≈ 160ms，覆盖一次 resize 全量重建的量级。
    const ATTACH_RETRIES: u32 = 20;

    /// 挂接重试账（按 id 计数）。
    ///
    /// **必须只有一份**：若在「排重试」与「清账」两个函数里各写一个 `static`，那是两张不同的
    /// 表——计数永远清不掉，该 id 累计撞够上限后就被永久判「已到上限」，从此再也不挂层，
    /// 且仍然零报错（与我们要修的隐患同型）。
    fn attach_retry_ledger() -> &'static Mutex<std::collections::HashMap<String, u32>> {
        static LEDGER: Lazy<Mutex<std::collections::HashMap<String, u32>>> =
            Lazy::new(|| Mutex::new(std::collections::HashMap::new()));
        &LEDGER
    }

    /// 8ms 后重试一次 [`Self::attach_surface_stream`]，按 id 记账防打转。
    fn retry_attach_stream_later(id: &str) {
        // 无任务通道（headless / web 无 spawn_ui）：等不到下一拍，直接清账退出，
        // 不留悬挂计数（否则该 id 永久占着账，后续重试被误判为「已到上限」）。
        if !crate::platform::has_task_ops() {
            Self::clear_attach_retry(id);
            return;
        }
        {
            let ledger = Self::attach_retry_ledger();
            let mut m = ledger.lock().unwrap_or_else(|e| e.into_inner());
            let n = m.entry(id.to_string()).or_insert(0);
            if *n >= Self::ATTACH_RETRIES {
                m.remove(id);
                return;
            }
            *n += 1;
        }
        let id_owned = id.to_string();
        crate::platform::spawn_ui(Box::pin(async move {
            crate::common::task::sleep_ms(8).await;
            // 返回值即结论：成功 / 命中但后端不支持 / 未命中都会在内部清账，撞锁则再排一轮。
            Self::attach_surface_stream(&id_owned);
        }));
    }

    /// 清掉某 id 的挂接重试账（成功、确定失败、无任务通道时都要清，避免计数悬挂）。
    fn clear_attach_retry(id: &str) {
        let ledger = Self::attach_retry_ledger();
        ledger.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
    }

    /// 按 DSL `id` 解挂一个 Surface 的 GPU 流层；后续 `set_surface_frame*` 回到
    /// CPU 双缓冲通路。幂等：未挂接时为无害 no-op。
    pub(crate) fn detach_surface_stream(id: &str) -> bool {
        Self::update_surface(id, |s| s.detach_stream())
    }

    /// 按 DSL `id` **只读**取出 Surface 的 GPU 流层句柄拷贝（不标脏、不逼出重绘）。
    /// 视频/摄像头生产者线程据此 `Arc::clone` 后即可**脱离 UI 锁**长期持有：
    /// 每帧直接 `layer.push_frame(&pixels, w, h)` +
    /// `Application::get_instance().request_redraw_dirty()`，无需再走
    /// `with_widget_by_id`/`update_surface` 那条要拿 widget 互斥锁的路径。
    /// 未挂接 / 后端不支持返回 `None`（调用方回落到 `set_surface_frame_premultiplied` 即可）。
    pub(crate) fn surface_stream_handle(
        id: &str,
    ) -> Option<std::sync::Arc<dyn huiyu_gui_graphics::render::StreamHandle>> {
        Self::peek_widget_by_id_try::<crate::component::widget::surface::Surface, _, _>(id, |s| s.stream_handle())
            .flatten()
    }

    /// 按 DSL `id` 只读探测：该 Surface 是否已挂接 GPU 流层。可用于业务在 tick 里判断
    /// 「走 GPU 直传成功」还是「回落 CPU」。未命中 id / 未挂接均返回 `false`。
    pub(crate) fn is_surface_stream_attached(id: &str) -> bool {
        Self::peek_widget_by_id_try::<crate::component::widget::surface::Surface, _, _>(id, |s| s.is_stream_attached())
            .unwrap_or(false)
    }

    /// 列出当前呈现面上**在册**的 GPU 流层 id（转发 `StreamSurface::layer_ids`，
    /// `advice §4.3` 要求的「枚举现存层」出口）。
    ///
    /// 用途是排查孤儿层：分支重建 / 切布局后，若某 id 仍出现在这里、而页面上已没有对应的
    /// Surface，说明有 Surface 之外的代码（典型是视频生产者线程）还长期握着句柄——它仍在占
    /// 名额。框架侧已把登记表改成弱持有、宿主 drop 即回收，因此本读数只反映**真实活着的**
    /// 宿主；不为空就一定是应用自己养的，一眼能看清。后端不支持流层 / 未起窗返回空表。
    pub(crate) fn stream_layers() -> Vec<String> {
        crate::app::app::Application::peek_stream_surface().map(|hub| hub.layer_ids()).unwrap_or_default()
    }

    /// 当前后端愿意承接的最大流层数（`advice §6.3`：上限可配，读的是实际生效档位而非编译期
    /// 常量）。与 [`stream_layers`] 配对即可判断「还能不能再挂一层」，不必靠申请失败来试错。
    /// 返回 `0` = 后端不支持流层（与「支持但名额为 0」区分开：后者不存在，档位至少夹到 1）。
    pub(crate) fn stream_layer_capacity() -> usize {
        crate::app::app::Application::peek_stream_surface().map(|hub| hub.max_layers()).unwrap_or(0)
    }

    /// 收集 `nodes` 及其**全部后代**里声明了 `id:` 的 `Surface` 节点，作为流层的「在册宿主名单」
    /// （`advice 10.6` 的取数体：纯函数、不碰任何锁，故可直接单测）。
    ///
    /// 为何取**组件树**而不是 widget 注册表：全框架只有 `Surface` 会申请流层，而 `Dialog`/`Drawer`/
    /// `Splitter`/`Tab` 这类宿主自持的内容子件根本不进主注册表（`build_widgets_recursive` 对它们只调
    /// `register_dialog_inner_bindings`）——只扫注册表就会把这类**还活着的层**误判成孤儿并摘掉，
    /// 表现为一次无关的整树重建把对话框里的视频打回 CPU 通路。而任何 `Surface.id` 都来自 DSL `id:`
    /// （`create_widget` 统一经 `set_dsl_id` 回填），所以组件树侧一份名单就能覆盖所有宿主形态，
    /// 也不必给 `WidgetRegistry` 新增一个遍历口，更不必碰任何单件锁（锁序天然安全）。
    ///
    /// 取值的属性形态与 `create_widget` 回填 `set_dsl_id` 用的 `get_attr_string` **保持同一口径**
    /// （`String`/`Color`/`Url` 三种）：少了后两种就会把 `id: #player` 这类声明漏名单，
    /// 而它确实是能挂上层的合法宿主名。`Interpolation`/`Expression` 形态不收：那种 `id:` 不会回填
    /// `dsl_id`，`attach_stream` 因 `self.id.is_empty()` 直接返回 `false`，本就无层可回收。
    fn collect_hosted_surface_ids(nodes: &[Component], out: &mut HashSet<String>) {
        for node in nodes {
            if node.tag == "Surface" {
                let name = match node.attributes.get("id") {
                    Some(AttrValue::String(s)) | Some(AttrValue::Color(s)) | Some(AttrValue::Url(s)) => s.as_str(),
                    _ => "",
                };
                if !name.is_empty() {
                    out.insert(name.to_string());
                }
            }
            // 递归进所有子节点，**包括委托模板母版与 `hidden` 子树**：Repeater 的注入项每轮换 id，
            // 但层名是按 DSL `id:` 记账的（同 `id` 重复申请返回同一句柄），模板里声明的宿主名恒定；
            // 而 `hidden` 子树里的 `Surface` 虽本轮不建件，其层名仍可能被上一轮留册，宁保守不误杀。
            Self::collect_hosted_surface_ids(&node.children, out);
        }
    }

    /// 从在册层名里挑出「活组件树上已无宿主」的那些；`hosted == None` 代表名单**拿不全**
    /// （`VIEW_REGISTRY` 被写锁占用，让路失败）⇒ 一个也不归还。
    ///
    /// 这条「未知即不动」的政策是本函数存在的核心而不是尾注：误杀一个活层的代价（正在播的视频
    /// 静默降级、要等下一次挂接才恢复）远高于晚一轮回收（层数上限很小、且下一轮重建/注销会自动补做）。
    /// 空串层名一并滤掉：`Surface` 挂接前就卡 `!self.id.is_empty()`，正常路径登记不出空名；
    /// 真出现了只可能是应用直接 `hub.acquire_layer("")` 自管的层，不归本回收路径处置。
    fn plan_stream_layer_release(layers: &[String], hosted: Option<&HashSet<String>>) -> Vec<String> {
        let Some(hosted) = hosted else { return Vec::new() };
        layers
            .iter()
            .filter(|id| !id.is_empty() && !hosted.contains(id.as_str()))
            .cloned()
            .collect()
    }

    /// 逐个归还给呈现面（[`StreamSurface::drop_layer`] 幂等：id 不存在时后端静默返回）。
    ///
    /// 单独拆出来是为了给「归还循环」一个可断言的出口：摘表与封层都在 `drop_layer` 里，
    /// 但「哪些名字会被送到那里」才是本改动的行为面（后端侧 `drop_layer` 同时摘项并对
    /// 仍可升级的层调 `release()`，故生产者还握着句柄时也不会继续参与合成）。
    ///
    /// **`advice §10.12`：摘层必须两头清**。`drop_layer` 只动呈现面侧的登记，够不到 core 的
    /// `Surface` widget；若宿主 widget 仍在（典型是被应用直接 `hub.drop_layer` 摘走，而非随树一起
    /// 消失的孤儿），widget 侧会残留一个已 `release()` 的失效句柄——`is_stream_attached()` 恒真、
    /// `below_ui` 打洞判据恒真，屏幕留一块永不自愈的黑洞。故这里在 `drop_layer` 之后补一次
    /// [`detach_surface_stream`](Self::detach_surface_stream) 清掉 widget 侧句柄：
    /// - 宿主已离树（§10.6 孤儿）时它命中不到 widget、是 no-op，`hub.drop_layer` 主干仍负责释放名额；
    /// - 宿主仍在时它把 `stream_layer` 置 `None`（其内部再次 `drop_layer` 幂等无害）。
    ///   两道防线互不替代：本条覆盖 `update_surface` 可达的主注册表宿主，punch 侧在册复核
    ///   （见 `Surface::render`）兜住内嵌宿主等本条命中不到的路径。
    ///
    /// [`StreamSurface::drop_layer`]: huiyu_gui_graphics::render::StreamSurface::drop_layer
    fn release_stream_layers(hub: &dyn huiyu_gui_graphics::render::StreamSurface, ids: &[String]) -> usize {
        for id in ids {
            hub.drop_layer(id);
            // 同步清 widget 侧残留句柄（§10.12）：detach_stream 会置 None 并再次幂等 drop_layer。
            Self::detach_surface_stream(id);
        }
        ids.len()
    }

    /// 回收「呈现面上还挂着、但活组件树上已无宿主」的 GPU 流层（`advice 10.6`）。
    ///
    /// 病灶：流层挂在**呈现面**而不是视图上，其寿命由「还有没有人握着 `Arc<StreamLayer>`」决定
    /// （`stream.rs` 的登记表存 `Weak`，`layer_ids()` 只报仍存活的层）。而视频/摄像头生产者线程会
    /// `Arc::clone` 长期持有句柄，于是整树重建、原地导航、甚至视图注销之后，只要生产者还握着句柄，
    /// 那块纹理就一直占着 `HYGUI_STREAM_MAX_LAYERS` 的名额并参与合成——而屏幕上早已没有对应的曲面。
    /// 框架侧此前只有「`Surface` 自己 `detach`/`destroy`」一条释放路径，宿主根本不进主表的场景
    /// （导航换页、孤儿视图、浮层随树一起被扔）就永远没人调它。本函数即在每个会改组件树的入口
    /// **收尾**处对照活树补一次归还。
    ///
    /// 锁序纪律：一律让路（`windows → window → VIEW_REGISTRY` 逐环 `try_read`/`try_lock`），
    /// 任一环拿不到即本轮放弃。绝不持窗口锁或 VIEW 写锁调用——`advice §10.10` 那条数十秒假死就是把
    /// 顺手活计挂在了锁上；本函数的「拿不到」后果仅「本轮不回收」（见
    /// [`Application::try_stream_surface_of_window`] 的同一条纪律）。无流层的应用在第一次
    /// `layer_ids()` 就返回，不碰注册表，重建热路径零额外成本。
    ///
    /// ⚠ 已知边界：应用若**绕开 `Surface` 组件**自行 `hub.acquire_layer("camera", ..)` 自管一层
    /// （`window.rs` 的文档示例、M105/M104「生产者直写」方向），该层名不在任何组件上 ⇒ 首轮即被回收。
    /// 这类自管层需应用自己保持声明，或等本条后续补一个显式 pin 出口（尚未做，故在此点名）。
    ///
    /// [`Application::try_stream_surface_of_window`]: crate::app::app::Application::try_stream_surface_of_window
    /// 返回本轮实际归还的层数。
    pub(crate) fn release_orphan_stream_layers(window: Option<u64>) -> usize {
        // 窗口归属由调用方**在改树之前**捕获（注销站点此后已查不到），拿不到则回落当前活跃窗口；
        // 两者都无（headless 单测 / 应用未起）即静默 0，绝不 `get_instance().unwrap()`。
        let Some(hub) = window
            .or_else(crate::app::app::Application::get_current_window_id)
            .and_then(crate::app::app::Application::try_stream_surface_of_window)
        else {
            return 0;
        };
        let layers = hub.layer_ids();
        if layers.is_empty() {
            return 0;
        }
        // 名单覆盖**全部存活视图**（不只本轮这一页）：同一呈现面的层可由别的视图持有宿主，
        // 按单视图判定就会误杀。让路失败时得到 `None`，交 [`Self::plan_stream_layer_release`] 按「未知」处置。
        let hosted = VIEW_REGISTRY.try_read().ok().map(|reg| {
            let mut set = HashSet::new();
            for vi in reg.views.values() {
                Self::collect_hosted_surface_ids(&vi.components, &mut set);
            }
            set
        });
        let orphans = Self::plan_stream_layer_release(&layers, hosted.as_ref());
        let n = Self::release_stream_layers(&*hub, &orphans);
        if n > 0 {
            tracing::debug!("stream_gc: 归还 {n} 个已无宿主的孤儿流层 {orphans:?}");
        }
        n
    }

    /// 只读探测：当前所有视图中是否存在「已创建但前台缓冲为空（尚未成功提交一帧）」的 Surface。
    ///
    /// 用途：宿主（如 `all_components` 的 `on_update`）用它判断**是否需要补绘**，而不是仅依赖
    /// 点击时置位的一次性脏标记。连续快速点击切换曲面页时，会排队多条 `UpdateRegion` 消息，
    /// 每条都重建出全新的空白曲面；而共享的脏标记会被第一条消息的渲染提前消耗，导致后续重建
    /// 的空白曲面因脏标记已为 false 而不再补绘（波形空白、只能靠按钮重画）。本探测直接看实际缓冲
    /// 状态，无论消息多少/排序如何都能自愈。
    ///
    /// 与 [`update_all_surfaces`] 不同：本方法**只读**，不 `mark_dirty`、不登记全量渲染，
    /// 因而可安全地每次渲染调用而不会形成「读→脏→重绘→再读」的连锁重绘循环。
    pub(crate) fn any_surface_blank() -> bool {
        for widget_registry in Self::snapshot_widget_registries() {
            let reg = widget_registry.lock().unwrap();
            if reg.any_surface_blank() || reg.any_inner_surface_blank() {
                return true;
            }
        }
        false
    }

    /// 让视图中的 Video 加载并播放指定路径的视频文件（穿透主注册表与插槽 ScrollView 内部缓存）。
    /// 对每个命中的 Video 依次 `set_attr("src", path)` 载入源、`set_attr("play", "")` 开始播放。
    /// 返回实际命中并驱动的 Video 数量（片段未加载/无 Video 时为 0）。
    pub(crate) fn video_load_and_play(path: &str) -> usize {
        use crate::component::widget::video::Video;
        use crate::component::widget::widget_trait::Widget;
        let widget_registries = Self::snapshot_widget_registries();
        let mut count = 0usize;
        // 1. 主注册表路径
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            for vid in reg.find_all_video_ids() {
                if let Some(widget_ptr) = reg.get(vid) {
                    if let Ok(mut w) = widget_ptr.lock()
                        && let Some(video) = w.as_any_mut().downcast_mut::<Video>() {
                            video.set_attr("src", path);
                            video.set_attr("play", "");
                            count += 1;
                        }
                    reg.mark_dirty(vid);
                }
            }
        }
        // 2. 内部缓存路径（update_region 片段创建的 Video 位于插槽 ScrollView 内部）
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            count += reg.with_all_inner_videos_mut(&mut |video: &mut Video| {
                video.set_attr("src", path);
                video.set_attr("play", "");
            });
        }
        count
    }

    /// 向视图中的全部 Video 发送播放控制命令（`"play"`/`"pause"`/`"stop"`）。返回命中数量。
    pub(crate) fn video_command(cmd: &str) -> usize {
        use crate::component::widget::video::Video;
        use crate::component::widget::widget_trait::Widget;
        let widget_registries = Self::snapshot_widget_registries();
        let mut count = 0usize;
        for widget_registry in &widget_registries {
            let mut reg = widget_registry.lock().unwrap();
            for vid in reg.find_all_video_ids() {
                if let Some(widget_ptr) = reg.get(vid) {
                    if let Ok(mut w) = widget_ptr.lock()
                        && let Some(video) = w.as_any_mut().downcast_mut::<Video>() {
                            video.set_attr(cmd, "");
                            count += 1;
                        }
                    reg.mark_dirty(vid);
                }
            }
            count += reg.with_all_inner_videos_mut(&mut |video: &mut Video| {
                video.set_attr(cmd, "");
            });
        }
        count
    }

    /// 校验当前视图的表单（仿 Element Form.validate()）：对每个字段执行规则校验，
    /// 写入/清除错误提示并标脏重绘；返回整体是否全部通过。供提交按钮回调调用。
    pub(crate) fn validate_form_by_ui_name(_ui_name: &str) -> bool {
        let mut all_ok = true;
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            if reg.has_form() && !reg.validate_all_forms() {
                all_ok = false;
            }
        }
        all_ok
    }

    /// 重置当前视图表单的所有字段到初始值并清除错误（仿 Element Form.resetFields()）。
    pub(crate) fn reset_form_fields_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            reg.reset_all_form_fields();
        }
    }

    /// 清除当前视图表单的所有校验提示但保留字段值（仿 Element Form.clearValidate()）。
    pub(crate) fn clear_form_validate_by_ui_name(_ui_name: &str) {
        for widget_registry in Self::snapshot_widget_registries() {
            let mut reg = widget_registry.lock().unwrap();
            reg.clear_all_form_validate();
        }
    }

    pub async fn register_view<V: View + 'static>(view: Box<V>) -> ViewId {
        let ui_content = view.get_ui_content();
        let ui_name = view.get_ui_name().to_string();
        let (mut components, was_cached) = crate::ui::parse_cache::parse_layout_cached(&ui_name, ui_content);
        if was_cached {
            tracing::debug!("register_view: cache hit for '{}'", ui_name);
        }
        // Form 级配置下沉。**唯一有效执行点已上移到 `parse_cache::parse_layout_cached`**
        // （见其注释）：此处调用对缓存命中的树是幂等 no-op，保留只为覆盖「绕过解析缓存直接
        // 传入原始树」的调用方（如手搓 `Component` 的测试/内联装载）。
        huiyu_gui_ui::tree::locate::propagate_form_attrs(&mut components);
        // 不在本入口 locate：此刻树里还含 VisualStateTransition 等结构 tag（run_build_time_passes
        // 才摘除），它们参与几何累计会产生「容器溢出」噪声 warn，且本入口的产物是随即被摘的
        // 孤儿视图——白算一遍还报警。由 `register_view_with_box` 在 passes 之后按需补 locate
        // （传空 layout_results 触发），与最终建件口径严格一致。
        let layout_results: Vec<LayoutResult> = Vec::new();

        let view_name = std::any::type_name::<V>().to_string();
        Self::register_view_with_box(view_name, ui_name, view as Box<dyn View>, components, layout_results).await
    }

    pub async fn register_view_from_box(view: Box<dyn View>) -> ViewId {
        let ui_content = view.get_ui_content();
        let ui_name = view.get_ui_name().to_string();
        let (mut components, was_cached) = crate::ui::parse_cache::parse_layout_cached(&ui_name, ui_content);
        if was_cached {
            tracing::debug!("register_view_from_box: cache hit for '{}'", ui_name);
        }
        huiyu_gui_ui::tree::locate::propagate_form_attrs(&mut components);
        // 同 `register_view`：本入口是 load_ui 的孤儿视图来源（建窗后即被摘），首轮 locate
        // 挪到 passes 之后（`register_view_with_box` 内部按空 layout_results 补算），
        // 避免结构 tag 参与几何累计产生溢出噪声 warn。
        let layout_results: Vec<LayoutResult> = Vec::new();

        Self::register_view_with_box("dynamic_view".to_string(), ui_name, view, components, layout_results).await
    }

    /// 注册入口共用的**构建期结构性 pass 唯一序列**：条件分支折叠 → 叠放折叠 → Action 摘除/装配 →
    /// 状态机三 tag 锁步摘除。返回摘除出的 [`CollectedStates`](crate::app::state::CollectedStates)，
    /// 由调用方在建件后交给自己的 `WidgetRegistry`。
    ///
    /// ⚠ **两个注册入口都必须跑这一套**（历史上只有 `register_view_with_box` 跑，是真机缺陷根因）：
    /// `load_ui` 的首轮注册只产出一棵「孤儿视图」（建窗后被 `remove_orphan_view` 丢弃），
    /// 真正存活、被各平台窗口绑定的那份 `ViewInfo` 来自
    /// [`Self::register_view_with_components_and_view_ref`]——桌面/Android/iOS/Web 四端的
    /// `resumed`/建窗回调全部走后者。首轮折叠的那棵树随孤儿视图一起被扔掉，次轮不做折叠 ⇒
    /// DSL 里的 `Case`/`When`/`Else`、`StackLayout current`、`Action`、`VisualState` 原样残留：
    /// 条件链不折叠成 `hidden` ⇒ 不入 `layout_bindings` ⇒ `apply_layout_bindings` 早退 ⇒
    /// `is_hidden_component` 判不出 ⇒ **互斥分支全显**（演示页五分区真机首轮的读数即此）。
    /// 单测侧各自显式调用这些 pass，所以「源码里有修复、测试全绿、真机仍复现」能长期共存。
    ///
    /// 重复注册同一棵已折叠过的树是安全的：各 pass 只认指令属性 / 结构 tag 本身，折叠后它们已被
    /// 摘除，再跑一遍是 no-op（故常驻层等以存活 `ViewInfo.components` 为入参的调用点零回归）。
    ///
    /// 顺序契约（勿改）：四步都在 `build_widgets_recursive` 与 `ViewInfo::new`/`set_focus_source` 之前——
    /// 折叠只改属性不改结构，唯有 `collect_state_declarations` 会**同步摘除** `layout_results` 同下标项
    /// （`build_widgets_recursive` 按位置配对二者，见其头注）；`collect_action_definitions` 摘 `Action`
    /// 节点不摘 layout，因 `Action` 恒为最外层叶节点，错位不显现。
    fn run_build_time_passes(
        ui_name: &str,
        components: &mut Vec<Component>,
        layout_results: &mut Vec<LayoutResult>,
    ) -> crate::app::state::CollectedStates {
        // 条件分支组件 `Case`/`When`/`Else` 已在 `parse_layout` 解析期脱糖为各分支的
        // `hidden: {{表达式}}`。此后 `components`（连同写入 `ViewInfo` 的那份）不再含结构节点，
        // `hidden` 走既有布局绑定反应式通道——故 locate/build/resize/`update_region` 各站点
        // 无需重复跑本 pass（它们克隆的已是折叠后的树）。

        // 叠放容器折叠（紧随条件分支之后）：把每个 `StackLayout` 的非当前页折叠成 `hidden`。
        // 与条件分支同理，折叠只需在此跑一遍——此后不再含 `current`，`hidden` 走同一反应式通道。
        // 顺序无关：条件分支折叠作用在同层兄弟、本折叠只下钻 StackLayout 子件。
        Self::fold_stack_layouts(components);

        // 声明式 Action：① 从树中**摘除** `Action` 结构节点、② 逐个登记进进程级 action 注册表
        // 并对带快捷键者复用既有 `register_global_shortcut` 装配 combo→handler、③ 把 `action:` 引用
        // 就地折叠成 Button/MenuItem/ToolButton 的 @click/text/shortcut。使 Action 节点不建件、
        // 不进焦点链 / 无障碍树，且折叠后的属性被宿主 create_widget 正常消费。
        // 重复 id 由注册表 `warn` + 保留先者（不 panic）。
        {
            let defs = Self::collect_action_definitions(components, ui_name);
            for def in defs {
                let registered = crate::app::action::register_action(def.clone());
                if registered
                    && let Some(sc) = &def.shortcut {
                        // 文本只活在 DSL 边界：解析成 Shortcut 枚举后再进注册表，
                        // 后面所有命中判定都不再碰字符串。
                        match sc.parse::<Shortcut>() {
                            Ok(combo) if !def.handler.is_empty() => {
                                Self::register_global_shortcut(combo, &def.handler);
                            }
                            Ok(_) => {}
                            Err(e) => tracing::warn!(
                                "Action '{}' 的快捷键 '{}' 无法解析（{}），已忽略",
                                def.id, sc, e
                            ),
                        }
                    }
            }
            Self::apply_action_bindings(components);
        }

        // 状态机与隐式动画：从树中**与 layout_results 锁步同步摘除**三类结构标签
        // （`VisualState`/`VisualStateTransition`/`ImplicitAnimation`），解析成按宿主 id 分组的声明。
        // 摘除后这些非可视节点不建件、不进焦点链/无障碍树，且 components 与 layout_results 仍逐位对齐
        // （见 [`Self::collect_state_declarations`] 头注）。摘除后的树不再含结构标签，故 resize/热重载
        // 走 `build_widgets_for_view_sync` 复用同 registry、`clear()` 保留声明字段时不会重复收集。
        Self::collect_state_declarations(components, layout_results)
    }

    pub async fn register_view_with_box(view_name: String, ui_name: String, view: Box<dyn View>, components: Vec<Component>, layout_results: Vec<LayoutResult>) -> ViewId {
        Self::register_view_with_box_inner(view_name, ui_name, view, components, layout_results, false).await
    }

    /// 四端 `load_ui` 的启动孤儿注册入口：建完整组件树与共享 `ViewRef`，但**不在此调用
    /// `on_create()`**，将钩子延后到同一 `ViewRef` 绑定最终窗口视图时执行（advice #31）。
    pub async fn register_startup_orphan_view(view: Box<dyn View>) -> ViewId {
        let ui_content = view.get_ui_content();
        let ui_name = view.get_ui_name().to_string();
        let (mut components, was_cached) = crate::ui::parse_cache::parse_layout_cached(&ui_name, ui_content);
        if was_cached {
            tracing::debug!("register_startup_orphan_view: cache hit for '{}'", ui_name);
        }
        huiyu_gui_ui::tree::locate::propagate_form_attrs(&mut components);
        // 同 `register_view_from_box`：首轮 locate 挪到 passes 之后由 `register_view_with_box_inner` 补算。
        let layout_results: Vec<LayoutResult> = Vec::new();

        Self::register_view_with_box_inner("dynamic_view".to_string(), ui_name, view, components, layout_results, true).await
    }

    async fn register_view_with_box_inner(view_name: String, ui_name: String, view: Box<dyn View>, mut components: Vec<Component>, mut layout_results: Vec<LayoutResult>, defer_on_create: bool) -> ViewId {
        // 构建期结构性 pass 的唯一序列（条件分支 / 叠放 / Action / 状态机），见
        // [`Self::run_build_time_passes`]。必须在 `build_widgets_recursive` 与 `ViewInfo::new` 之前。
        let collected_states = Self::run_build_time_passes(&ui_name, &mut components, &mut layout_results);
        // `register_view` / `register_view_from_box` 传空 layout_results 时在此补 locate：passes 已把
        // VisualStateTransition 等结构 tag 摘除，此刻的几何与最终建件口径一致（结构 tag 不再参与
        // 子件累计，也消除「容器溢出」噪声 warn）。rail 等自带 layout_results 的调用点不重复算。
        if layout_results.is_empty() {
            layout_results = huiyu_gui_ui::tree::locate::locate(&components);
        }

        let widget_registry = Arc::new(Mutex::new(WidgetRegistry::new()));
        let mut callback_handlers = HashMap::new();
        let mut bindings = HashMap::new();
        let mut reverse_bindings = HashMap::new();
        let mut options_bindings = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        
        {
            let mut reg = widget_registry.lock().unwrap();
            let mut bg_map = HashMap::new();
            crate::component::widget::widget_trait::compute_inherited_bg_map(&components, None, &mut bg_map);
            Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &components, layout_results: &layout_results, registry: &mut reg, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 96.0, bg_map: &bg_map, parent_id: None });
            reg.set_reverse_bindings(reverse_bindings);
            // 写入焦点链源树快照（折叠后的 `components`），供 registry 现算 Tab 焦点链。
            reg.set_focus_source(&components);
            // 登记状态机/隐式动画声明（按宿主 widget id 分组）——这些字段不随 `clear()` 清空，
            // 令 resize/热重载整树重建后声明仍在、运行期 `reconcile_states` / 隐式动画拦截照常命中。
            reg.set_state_declarations(collected_states);
        }
        
        let view_ref = Arc::new(AsyncMutex::new(view));
        let view_id = VIEW_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
        let view_info = ViewInfo::new(view_id, view_name.clone(), ui_name.clone(), components, layout_results, widget_registry)
            .with_view_data(Some(view_ref.clone()), callback_handlers, bindings, options_bindings, attr_bindings)
            .with_layout_bindings(layout_bindings);
        
        {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            registry.register(view_info);
        }
        
        if defer_on_create {
            // 启动孤儿视图：只登记待投递的共享模型，等最终窗口视图注册后再调用一次 `on_create`。
            // 不在此处 `sync_view_data` / `apply_attr_bindings`：孤儿树即将被销毁，后续窗口
            // 注册路径会完整做一遍，避免重复计算与重复副作用。
            if let Ok(mut pending) = PENDING_STARTUP_ON_CREATE.lock() {
                pending.push((view_id, Arc::as_ptr(&view_ref) as usize, view_ref.clone()));
            }
            return view_id;
        }

        tracing::debug!("Calling on_create for view '{}' (id={})", view_name, view_id);
        {
            // 归类：生命周期路径（D3 反面）→ 继续 `lock().await`。`on_create` 是一次性初始化投递，
            // 没有「下一帧自动补做」；且本视图刚注册、尚无自己的回调在途（事件派发要等注册返回后
            // 才可能命中），此处等锁既不会 park 泵太久，也不能跳过。
            let mut v = view_ref.lock().await;
            v.on_create().await;
        }
        tracing::debug!("on_create completed for view '{}' (id={})", view_name, view_id);

        // 数据绑定字段（Select options / List / Tree / Table）同步到 Widget
        Self::sync_view_data(view_id).await;

        // 应用属性绑定：从 View 获取绑定字段的初始值，设置到 Widget 属性
        Self::apply_attr_bindings(view_id).await;
        // 应用布局属性绑定：width/height/padding 等布局类 {{}} 绑定按模型初值写回属性树
        // 并重排（无布局绑定时内部立即早返回，零开销）。
        Self::apply_layout_bindings(view_id).await;

        view_id
    }

    ///  把框架自动完成的同源行重排回写 View 绑定模型（保持模型为权威数据源）。
    ///
    /// `widget_id` 为已完成内部重排的组件（List/Table/Tree）。行数据模型的绑定记在
    /// `options_bindings`（`data: {{field}}`），普通 `{{}}` 属性绑定记在 `reverse_bindings`，
    /// 两张表都得查——只认后者会让 List/Tree/Table 的回写静默失效（组件拖成新序、模型仍是旧序）。
    /// 回写成功后另需刷新对应的 `*_data_cache`：那是 resize 整树重建后恢复行数据的唯一来源，
    /// 停在旧序会让一次窗口缩放就把用户刚拖好的顺序拽回旧序。
    /// 返回 `true` 表示模型已与新顺序一致——调用方**无需**再 `sync_view_data`：组件内顺序已是
    /// 目标顺序，回灌反而会因 `set_*_data` 重置勾选/编辑覆盖等按下标存储的状态。
    pub async fn reorder_view_bound_items(view_id: ViewId, widget_id: u64, from: usize, to: usize) -> bool {
        let (field_name, view_ref, is_list, is_tree, is_table) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            let Some(view_info) = registry.get(view_id) else {
                return false;
            };
            let field_name = view_info
                .options_bindings
                .iter()
                .find(|(_, id)| *id == widget_id)
                .map(|(name, _)| name.clone())
                .or_else(|| {
                    view_info
                        .widget_registry
                        .lock()
                        .ok()
                        .and_then(|reg| reg.get_binding_field(widget_id).map(|s| s.to_string()))
                });
            let Some(field_name) = field_name else {
                return false;
            };
            // 组件类型在放锁前定好（决定回写后刷哪张数据缓存），不持 std Mutex 跨 await。
            // 改用 `get_any`——内层（ScrollView/Tab 内容里）的 List/Tree/Table 不在顶层 map，
            // 若只查 `get`，同源重排的模型回写会在这里静默 `return false`（组件已换新序、模型仍旧序）。
            let (is_list, is_tree, is_table) = match view_info.widget_registry.lock().ok()
                .and_then(|reg| reg.get_any(widget_id).map(|(ptr, _)| ptr))
            {
                Some(ptr) => {
                    let Ok(w) = ptr.lock() else {
                        return false;
                    };
                    (
                        w.as_any().downcast_ref::<crate::component::widget::list::List>().is_some(),
                        w.as_any().downcast_ref::<crate::component::widget::tree::Tree>().is_some(),
                        w.as_any().downcast_ref::<crate::component::widget::table::Table>().is_some(),
                    )
                }
                None => return false,
            };
            (field_name, view_info.view_ref.clone(), is_list, is_tree, is_table)
        };
        let Some(vr) = view_ref else {
            return false;
        };
        // 归类：模型**写入**路径且返回值语义为「已回写」（true 时调用方不再 sync_view_data）——
        // 让路即丢一次用户拖拽出的顺序（组件已按新序显示、模型与 `*_data_cache` 仍是旧序，一次
        // resize 就会把顺序拽回旧序），属不可补投的状态变更，故继续 `lock().await`。
        // ⚠ 代价：本函数由泵上的拖拽回调链调用（`app.rs` 两处），若同一视图正有异步回调在途，
        // 泵会 park 到该回调让出为止。这是「写不可丢 > 单帧节拍」的刻意取舍，Phase 3 的重入降级
        // 会把这类泵侧同步写路径统一改走消息队列。
        let mut v = vr.lock().await;
        if !v.reorder_field_items(&field_name, from, to) {
            return false;
        }
        // 仅刷新缓存（不重推数据给组件）：模型已与新顺序一致，按类型写回对应缓存即可。
        let mut registry = VIEW_REGISTRY.write().unwrap();
        let Some(vi) = registry.get_mut(view_id) else {
            return true;
        };
        if is_table {
            if let Some(items) = v.get_field_as_table_items(&field_name) {
                vi.table_data_cache.insert(widget_id, items.iter().map(|i| Arc::from(i.clone_box())).collect());
            }
        } else if is_tree {
            if let Some(items) = v.get_field_as_tree_items(&field_name) {
                vi.tree_data_cache.insert(widget_id, items.iter().map(|i| Arc::from(i.clone_box())).collect());
            } else if let Some(items) = v.get_field_as_any_vec(&field_name) {
                // 与 sync_view_data 同口径：非 TreeItemData 的 Vec 经 AnyTreeItemData 包装
                vi.tree_data_cache.insert(
                    widget_id,
                    items
                        .iter()
                        .map(|item| {
                            Arc::new(crate::component::widget::tree::AnyTreeItemData::new(item.clone_any()))
                                as Arc<dyn crate::component::widget::tree::TreeItemData>
                        })
                        .collect(),
                );
            }
        } else if is_list
            && let Some(items) = v.get_field_as_any_vec(&field_name) {
                vi.list_data_cache.insert(widget_id, items.into_iter().map(Arc::from).collect());
            }
        true
    }

    /// 从 View 读取数据绑定字段并推送到对应 Widget（Select options / List / Tree / Table），
    /// 同时重建相应的数据缓存。供两处复用：
    /// 1) 初次注册视图时 `on_create` 之后（register_view_with_box）；
    /// 2) `update_region` 局部重建子树之后——片段内的数据绑定组件（不在主注册表、
    ///    或刚在插槽 ScrollView 内部缓存中重建）需要重新收到模型数据。
    ///    registry 的 set_* 方法已支持穿透 ScrollView/TabControl 内部缓存查找目标组件。
    pub async fn sync_view_data(view_id: ViewId) {
        Self::sync_view_data_inner(view_id, None).await;
    }

    ///  **按脏集过滤的回灌入口**：只把 `dirty` 列出的字段推给组件。
    ///
    /// 存在的理由（Roadmap B4 的否决结论）：集合类绑定（`data:` / `options` 的行 Vec）**不做自动
    /// diff**——逐元素比较与被它替代的「整表 clone + 重建缓存」同量级，属于「为省成本引入更高成本」，
    /// 故改由视图侧显式声明「我改了哪个集合字段」（`mark_dirty`）。
    /// 空 `dirty` ⇒ 整轮直接返回（三档里的「低频 + 空脏集」）。
    ///
    /// ⚠ 该入口只在视图**参与**脏集协议时被调用（判据见 [`View::dirty_fields`] 的三态说明）；
    /// 不参与时框架一律走 [`Self::sync_view_data`] 全量，存量页面零行为变化。 把宏视图改为
    /// **惰性 opt-in**（从未 `mark_dirty` 过集合字段 ⇒ `None`）后，这条「零行为变化」才对全部
    /// 宏视图重新成立——此前只要视图没手写脏字段登记，低频收尾就在本方法入口处整轮跳过。
    ///
    /// [`View::dirty_fields`]: crate::ui::view::View::dirty_fields
    pub async fn sync_view_data_for(view_id: ViewId, dirty: &[String]) {
        if dirty.is_empty() {
            return;
        }
        Self::sync_view_data_inner(view_id, Some(dirty)).await;
    }

    /// 读取该视图当前的脏字段集（收尾分档的前置查询）。
    ///
    /// 返回 `None` = **「未知」**：该视图未参与脏集协议（默认实现，**或宏视图尚未惰性 opt-in**，
    /// 见  与 [`View::dirty_fields`]）/ 尚未挂 `view_ref` / 视图锁被回调持有（让路）。
    /// 三种情况调用方都必须退回**全量**回灌——把「读不到」当成「没有脏字段」就是静默丢数据。
    /// 全程同步 `try_lock`，故可在 `run_round` 里安全调用。
    ///
    /// 读数并入**集合指纹 diff**（`View::collection_diff`）——已参与脏集协议的视图改完
    /// `Vec` 绑定字段时，框架按 `(len, 首行键)` 指纹自动补脏。并档规则收在
    /// [`callback_pump::merge_collection_diff`]（可单测的纯函数）：手动参与 ⇒ 并集；
    /// **未参与 ⇒ 恒「未知 ⇒ 全量」，无论指纹是否报变化**。
    ///
    /// §19 根治：旧实现在「未参与 + auto 非空 + 所有绑定字段可被指纹覆盖」时升成 `Only(auto)`，
    /// 但 `(len, 首行键)` 看不见等长就地改——同一回调里只要有别的表改了长度，走 `Only(auto)`
    /// 就会把那些就地改过的表整档跳过（答题页判定格 / 导航停在旧行）。指纹只作增量标脏、
    /// 绝不单独收窄回灌范围，与 [`View::collection_diff`] 的自陈契约一致。
    pub(crate) fn view_dirty_fields(view_id: ViewId) -> Option<Vec<String>> {
        let view_ref = {
            let registry = VIEW_REGISTRY.read().unwrap();
            registry.get(view_id).and_then(|vi| vi.view_ref.clone())
        }?;
        let v = Self::lock_for_render(view_id, &view_ref)?;
        let manual = v.dirty_fields().map(|d| d.to_vec());
        let auto = v.collection_diff();
        crate::app::callback_pump::merge_collection_diff(manual, auto)
    }

    fn sync_lazy_list_rows(view_ref: &ViewRef, model: &dyn View, field: &str, widget_id: u64,
                           registry: &mut WidgetRegistry) -> Option<(Vec<Arc<dyn crate::component::widget::list::ListItemData>>, bool)> {
        let previous_window = registry.lazy_list_window(widget_id)?;
        let count = model.list_row_count(field)?;
        let rows = crate::component::model_rows::ModelRow::rows(view_ref, field, count);
        // 换绑期间模型锁在本调用方手中：先种当前可视快照，避免 Grid 比较 pending 行时
        // 新句柄 try_lock 失败被读成空串，从而吞掉同值回灌期间的抬起点击。
        let previous = previous_window.start.min(count)..previous_window.end.min(count);
        if let Some(items) = model.list_rows(field, previous.clone()) {
            for (row, item) in rows[previous].iter().zip(items) { row.seed(item); }
        }
        let boxed = rows.iter().map(|r| Box::new(r.clone()) as Box<dyn crate::component::widget::list::ListItemData>).collect();
        if !registry.set_list_data_any(widget_id, boxed) { return None; }
        let visible = registry.lazy_list_window(widget_id)?;
        if let Some(items) = model.list_rows(field, visible.start..visible.end) {
            for (row, item) in rows[visible.start..visible.end].iter().zip(items) { row.seed(item); }
        }
        let grid = registry.is_widget_delegate_grid(widget_id);
        let cached = rows.into_iter().map(|r| Arc::new(r) as Arc<dyn crate::component::widget::list::ListItemData>).collect();
        Some((cached, grid))
    }

    /// 回灌内核。`only = Some(fields)` ⇒ 只处理名单内的绑定字段；`None` ⇒ 全量。
    /// 两种模式在**做完**之后都会 `clear_dirty`（让路早退则不清，见 [`View::clear_dirty`] 口径）。
    ///
    /// [`View::clear_dirty`]: crate::ui::view::View::clear_dirty
    async fn sync_view_data_inner(view_id: ViewId, only: Option<&[String]>) {
        // Phase 3（重入降级）：本方法要取该视图的 `view_ref` 异步锁，而调用者若正是持着这把锁
        // 跑回调的任务，`lock()` 都会与自身构成环（历史上「回调内 await sync_view_data」即整
        // 应用永久卡死）。现在转投 `UiMessage::SyncViewData` 并立即返回：泵下一次取消息时
        // （本回调让出或跑完之后）补做，语义由「死等」变「下帧生效」。
        if crate::app::callback_pump::defer_service_if_reentrant(
            view_id,
            crate::app::callback_pump::DeferredService::DataSync,
        ) {
            return;
        }
        let (options_bindings, view_ref, widget_registry) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            if let Some(view_info) = registry.get(view_id) {
                (view_info.options_bindings.clone(), view_info.view_ref.clone(), view_info.widget_registry.clone())
            } else {
                return;
            }
        };

        // Table 的 `height: wrap_content` 依赖实际行数：先记下本次回填的行数，待视图锁释放后
        // 统一写回组件属性树并重排（不能在持锁期间做，`build_widgets_for_view_sync` 需 try_lock）。
        let mut table_content_fit: Vec<(u64, usize)> = Vec::new();
        // Repeater 的展开记账：目标 widget 是 Repeater 时把数据推给它、收集 (widget_id, 项 Arc 列表)，
        // 待视图锁释放后统一克隆委托模板、按 index 增量烘值注入父容器并重排（不能在持锁期间做）。
        let mut repeater_updates: Vec<(u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>)> = Vec::new();
        // GridView 真实件档（`delegate-mode: widgets`）本轮拿到新数据的网格 id：同样只能在视图锁释放后
        // 改树重建，故与 Repeater 分账收集（网格与 List 共用 `set_list_data_any` 一条腿，不能靠
        // repeater_updates 顺带带上）。
        let mut grid_updates: Vec<u64> = Vec::new();
        if let Some(vr) = view_ref {
            // 归类：只读取值路径（D3）——model→widget 的行数据回推，调用点（注册 / 派发与回调收尾 /
            // UpdateRegion 重建）都会再次执行；拿不到锁即该视图正跑回调，让路一帧由回调收尾补投。
            let Some(mut v) = Self::lock_for_render(view_id, &vr) else { return; };

            for (field_name, widget_id) in &options_bindings {
                // 脏集过滤：只处理名单内的字段，其余整条跳过（连取值都不做）。
                if only.is_some_and(|o| !o.iter().any(|f| f == field_name)) {
                    continue;
                }
                // advice #33：`Tab { pages: {{field}} }` 声明式页集合（含逐页 header_vars）
                // 与 Select/List/Tree/Table 共用 options_bindings 登记，但必须在此优先分流。
                {
                    let mut reg = widget_registry.lock().unwrap();
                    if reg.is_widget_tab(*widget_id) {
                        if let Some(pages) = v.get_tab_pages(field_name) {
                            reg.set_tab_pages_data(*widget_id, pages);
                        }
                        continue;
                    }
                }
                let lazy = {
                    let mut registry = widget_registry.lock().unwrap();
                    Self::sync_lazy_list_rows(&vr, &**v, field_name, *widget_id, &mut registry)
                };
                if let Some((cached, grid)) = lazy {
                    let count = cached.len();
                    if let Some(vi) = VIEW_REGISTRY.write().unwrap().get_mut(view_id) { vi.list_data_cache.insert(*widget_id, cached); }
                    table_content_fit.push((*widget_id, count));
                    if grid { grid_updates.push(*widget_id); }
                    continue;
                }
                if let Some(options) = v.get_select_options(field_name) {
                    tracing::debug!("get_select_options('{}') returned {} options for widget id={}", field_name, options.len(), widget_id);
                    let mut reg = widget_registry.lock().unwrap();
                    reg.set_select_options(*widget_id, options);
                    tracing::debug!("Synced options for field '{}' to widget id={}", field_name, widget_id);
                } else if let Some(items) = v.get_field_as_any_vec(field_name) {
                    // 数据绑定：先尝试 List，失败则尝试 Tree
                    let item_count = items.len();
                    tracing::debug!("SYNC: field='{}' got {} items for widget={}", field_name, item_count, widget_id);

                    // 保留原始数据用于缓存（Arc 包装）
                    let cached_list: Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>> = items
                        .into_iter()
                        .map(std::sync::Arc::from)
                        .collect();

                    // Repeater 优先：目标 widget 是 Repeater（非 List/Tree/Table）时把数据推给它，
                    // 记账展开、跳过后续 List/Cascader/Tree/Table 分支。展开重排在视图锁释放后统一进行。
                    // 直接交 `Arc` 切片（内部只存引用计数），不再为每一行 `clone_box` 深拷贝一份。
                    {
                        let mut reg = widget_registry.lock().unwrap();
                        if reg.set_repeater_data(*widget_id, &cached_list) {
                            repeater_updates.push((*widget_id, cached_list));
                            continue;
                        }
                    }

                    // 重新读取用于设置数据
                    let items_for_set = v.get_field_as_any_vec(field_name).unwrap_or_default();

                    // 先尝试 List
                    let mut reg = widget_registry.lock().unwrap();
                    let list_ok = reg.set_list_data_any(*widget_id, items_for_set);
                    // GridView 与 List 共用上面这条腿，所以「本件是不是真实件档网格」必须在**同一把锁**
                    // 里问：`items_for_set` 已被 `set_list_data_any` 消费、`cached_list` 紧接着要 move 进
                    // 缓存，出锁之后再想知道就得重新寻址一遍注册表。
                    let grid_needs_bake = list_ok && reg.is_widget_delegate_grid(*widget_id);
                    drop(reg);

                    if list_ok {
                        table_content_fit.push((*widget_id, item_count));
                        // List 成功：缓存到 list_data_cache
                        let mut registry = VIEW_REGISTRY.write().unwrap();
                        if let Some(vi) = registry.get_mut(view_id) {
                            let count = cached_list.len();
                            vi.list_data_cache.insert(*widget_id, cached_list);
                            tracing::debug!("SYNC: cached {} List items for widget={}", count, widget_id);
                        }
                        // 真实件档网格的注入窗口是按**可视区间**建的，项数或项值一变就必须重注
                        //（自绘档不需要，故这里只收 widgets 档）。
                        if grid_needs_bake {
                            grid_updates.push(*widget_id);
                        }
                    } else {
                        // List 失败：先尝试 Cascader（目标 widget 是 Cascader 才成功，数据按 children 字段递归展开）
                        let items_for_tree = v.get_field_as_any_vec(field_name).unwrap_or_default();
                        let cascader_items: Vec<Box<dyn std::any::Any + Send + Sync>> = items_for_tree.iter()
                            .map(|item| item.clone_any())
                            .collect();
                        {
                            let mut reg_c = widget_registry.lock().unwrap();
                            if reg_c.set_cascader_data(*widget_id, cascader_items) {
                                tracing::debug!("SYNC: field='{}' cascader data ({} roots) synced for widget={}", field_name, item_count, widget_id);
                                continue;
                            }
                        }
                        // Cascader 失败：尝试 TreeSelect（目标 widget 是 TreeSelect 才成功，数据按 children 递归展开为可勾选树）
                        {
                            let ts_items: Vec<Box<dyn std::any::Any + Send + Sync>> = items_for_tree.iter()
                                .map(|item| item.clone_any())
                                .collect();
                            let mut reg_ts = widget_registry.lock().unwrap();
                            if reg_ts.set_tree_select_data(*widget_id, ts_items) {
                                tracing::debug!("SYNC: field='{}' tree_select data ({} roots) synced for widget={}", field_name, item_count, widget_id);
                                continue;
                            }
                        }
                        // Cascader 失败：尝试 Tree（从 Vec 数据转换）
                        let tree_items: Vec<Box<dyn std::any::Any + Send + Sync>> = items_for_tree.iter()
                            .map(|item| item.clone_any())
                            .collect();
                        let tree_cached: Vec<std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>> = items_for_tree.iter()
                            .map(|item| std::sync::Arc::new(crate::component::widget::tree::AnyTreeItemData::new(item.clone_any())) as std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>)
                            .collect();

                        let mut reg = widget_registry.lock().unwrap();
                        let tree_ok = reg.set_tree_data_any(*widget_id, tree_items);
                        drop(reg);

                        if tree_ok {
                            let mut registry = VIEW_REGISTRY.write().unwrap();
                            if let Some(vi) = registry.get_mut(view_id) {
                                let count = tree_cached.len();
                                vi.tree_data_cache.insert(*widget_id, tree_cached);
                                tracing::debug!("SYNC: cached {} Tree items for widget={}", count, widget_id);
                            }
                        } else {
                            // List/Tree 都不匹配：字段是 Vec<T>（get_field_as_any_vec 会误匹配任意
                            // Vec，导致后面的独立 Table 分支永远走不到），但目标 widget 其实是 Table。
                            if let Some(table_items) = v.get_field_as_table_items(field_name) {
                                let table_rows = table_items.len();
                                let table_cached: Vec<std::sync::Arc<dyn crate::component::widget::table::TableItemData>> = table_items.iter()
                                    .map(|item| std::sync::Arc::from(item.clone_box()))
                                    .collect();
                                let mut reg = widget_registry.lock().unwrap();
                                let table_ok = reg.set_table_data_from_items(*widget_id, table_items);
                                drop(reg);
                                if table_ok {
                                    let mut registry = VIEW_REGISTRY.write().unwrap();
                                    if let Some(vi) = registry.get_mut(view_id) {
                                        vi.table_data_cache.insert(*widget_id, table_cached);
                                        tracing::debug!("SYNC: cached Table items for widget={} (via any_vec fallback)", widget_id);
                                    }
                                    table_content_fit.push((*widget_id, table_rows));
                                }
                            } else {
                                tracing::debug!("SYNC: field='{}' data could not be set as List/Tree/Table for widget={}", field_name, widget_id);
                            }
                        }
                    }
                } else if let Some(tree_items) = v.get_field_as_tree_items(field_name) {
                    // 通过 get_field_as_tree_items 获取 TreeItemData 列表（能正确递归构建子树）
                    tracing::debug!("SYNC: field='{}' got {} tree items via get_field_as_tree_items for widget={}", field_name, tree_items.len(), widget_id);

                    // 缓存：用 AnyTreeItemData 包装以便 clone_any
                    let tree_cached: Vec<std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>> = tree_items.iter()
                        .map(|item| std::sync::Arc::from(item.clone_box()))
                        .collect();

                    let mut reg = widget_registry.lock().unwrap();
                    let tree_ok = reg.set_tree_data_from_items(*widget_id, tree_items);
                    drop(reg);

                    if tree_ok {
                        let mut registry = VIEW_REGISTRY.write().unwrap();
                        if let Some(vi) = registry.get_mut(view_id) {
                            vi.tree_data_cache.insert(*widget_id, tree_cached);
                            tracing::debug!("SYNC: cached Tree items (from get_field_as_tree_items) for widget={} in register_view_with_box", widget_id);
                        }
                    } else {
                        tracing::debug!("SYNC: field='{}' get_field_as_tree_items data could not be set as Tree for widget={}", field_name, widget_id);
                    }
                } else if let Some(table_items) = v.get_field_as_table_items(field_name) {
                    // 尝试 Table 数据绑定
                    tracing::debug!("SYNC: field='{}' got {} table items for widget={}", field_name, table_items.len(), widget_id);

                    let table_rows = table_items.len();
                    let table_cached: Vec<std::sync::Arc<dyn crate::component::widget::table::TableItemData>> = table_items.iter()
                        .map(|item| std::sync::Arc::from(item.clone_box()))
                        .collect();

                    let mut reg = widget_registry.lock().unwrap();
                    let table_ok = reg.set_table_data_from_items(*widget_id, table_items);
                    drop(reg);

                    if table_ok {
                        let mut registry = VIEW_REGISTRY.write().unwrap();
                        if let Some(vi) = registry.get_mut(view_id) {
                            vi.table_data_cache.insert(*widget_id, table_cached);
                            tracing::debug!("SYNC: cached Table items for widget={}", widget_id);
                        }
                        table_content_fit.push((*widget_id, table_rows));
                    }
                } else if let Some(single_item) = v.get_field_any(field_name) {
                    // advice §17：标量字段误绑给 `options:` 时给一次定向诊断。
                    // 必须放在所有数据分支之后（不得短路拦截）：单根 Tree 的 `data: {{tree_data}}`
                    // 同样是标量字段，已由上方 `get_field_as_tree_items` 正确接住并递归注入子树。
                    if v.get_field(field_name).is_some() {
                        huiyu_gui_ui::tree::interp::warn_diag_once(
                            field_name,
                            &huiyu_gui_ui::tree::interp::Diag {
                                message: format!(
                                    "Select.options 绑定字段 `{field_name}` 是标量，`options:` 需要 Vec<String> 或 Vec<T: SelectOption>"
                                ),
                                offset: 0,
                            },
                        );
                    }
                    // 非 Vec 字段（如 Tree 的 tree_data: T）：通过 get_field_any 获取原始值
                    tracing::debug!("SYNC: field='{}' got single item via get_field_any for widget={}", field_name, widget_id);

                    // 使用 from_tree_item_data 构造，这样能正确提取 children
                    // single_item 是 Box<dyn Any>（内含 TreeData 等实现了 TreeItemData 的类型）
                    // 先包装为 AnyTreeItemData，再转为 Box<dyn TreeItemData>
                    let tree_item: Box<dyn crate::component::widget::tree::TreeItemData> =
                        Box::new(crate::component::widget::tree::AnyTreeItemData::from_tree_item_data(
                            Box::new(crate::component::widget::tree::AnyTreeItemData::new(single_item))
                        ));

                    // 缓存
                    let tree_cached: Vec<std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>> = vec![
                        std::sync::Arc::from(tree_item.clone_box())
                    ];

                    // 构造 items 列表用于 set_data_from_items
                    let tree_items: Vec<Box<dyn crate::component::widget::tree::TreeItemData>> = vec![tree_item];

                    let mut reg = widget_registry.lock().unwrap();
                    let tree_ok = reg.set_tree_data_from_items(*widget_id, tree_items);
                    drop(reg);

                    if tree_ok {
                        let mut registry = VIEW_REGISTRY.write().unwrap();
                        if let Some(vi) = registry.get_mut(view_id) {
                            vi.tree_data_cache.insert(*widget_id, tree_cached);
                            tracing::debug!("SYNC: cached Tree items (from get_field_any) for widget={} in register_view_with_box", widget_id);
                        }
                    } else {
                        tracing::debug!("SYNC: field='{}' get_field_any data could not be set as Tree for widget={}", field_name, widget_id);
                    }
                } else {
                    tracing::debug!("get_select_options('{}') / get_field_as_any_vec returned None for widget id={}", field_name, widget_id);
                }
            }
            // 本轮确实跑完了（未让路）⇒ 清脏集。放在锁内、`table_content_fit` 等重排
            // 之前：那些后续动作消费的是本次读到的数据，与脏集无涉；而下一轮回调收尾必须从
            // 「空脏集」重新累积，否则脏集只增不减，B4 的节流会退化成永远全量。
            v.clear_dirty();
            // 与清脏集同一口径**提交指纹快照**——本轮模型→组件确实
            // 对齐过，下一轮 diff 才能只报新改动。早退路径（重入转投 / 让路 return）到不了
            // 这一行，快照不前移 ⇒ 该笔改动下一轮必然重新入脏集，与 clear_dirty 的「不固化」
            // 护栏逐字同构。全量档同样提交：回灌做完即对齐，档位之间不该留快照差。
            v.commit_collection_snapshot();
        }

        // 数据回填完毕、视图锁已释放：把真实行数写给声明了 `height: wrap_content` 的 Table 并
        // 按新表高重排一次（行数未变则内部直接返回，不产生整树重建）。
        if !table_content_fit.is_empty() {
            Self::apply_table_content_height(view_id, &table_content_fit);
        }
        // Repeater：把委托模板按项克隆、`{{字段}}`/`{{index}}` 烘值后注入父容器并重排重建。
        if !repeater_updates.is_empty() {
            Self::expand_repeater_content(view_id, &repeater_updates);
        }
        // GridView 真实件档：数据变化引发的重注。滚动引发的重注走
        // [`crate::component::widget::WidgetRegistry::sync_grid_cells`]（另一条腿，app 层每帧调）。
        if !grid_updates.is_empty() {
            Self::expand_grid_content(view_id, &grid_updates);
        }
    }

    /// 请求把本视图**模型的数据绑定字段**回推到组件并刷新其窗口（非阻塞、线程安全）。
    ///
    /// 何时需要：本框架 model→widget 走「显式全量回推」而非响应式脏标记，`data:`/options 绑定
    /// （Select options、List/Tree/Table/Cascader 的行 Vec）只在 [`Self::sync_view_data`] 里回推，
    /// 而它只被三条路径调用：视图注册、点击派发（任一 handler 真跑过后）、`UpdateRegion` 片段重建。
    /// **异步回投 / 定时器 tick 回调 / 后台线程写完模型都不在其中**，表现为「模型已变、画面要等
    /// 下一次点击才更新」。只改 `{{}}` 属性绑定（text/value）无需本方法，回调收尾会自动重放。
    ///
    /// 何时**仍需要显式调用**本方法（而不是直接 await [`Self::sync_view_data`]）：调用点不在回调
    /// 任务里，又拿不到 `.await` 上下文——后台线程、`spawn` 出去的独立任务、组件同步回调等。
    /// 那几处 `sync_view_data` 要异步锁视图的 `view_ref`，而本方法全程只碰 `ui_sender` 无界通道，
    /// 不取任何视图锁，故任何线程任何上下文都可安全调用。
    ///
    /// 至于「回调内直接 `await sync_view_data` 会不会自死锁」：Phase 3 起不会——`sync_view_data`
    /// 自己就用 task-local 判出重入并转投同一条 [`UiMessage::SyncViewData`](crate::event::UiMessage::SyncViewData)
    /// 后立即返回（见其函数头）。因此回调里**保持 `.await` 写法即可**，无需改用本方法；本方法
    /// 保留给上面那些「连 await 都没有」的入口。两条路最终汇入同一个处理臂
    /// `Application::handle_ui_message`，锁在彼处已释放，行为一致。
    ///
    /// ⚠ 高频源请自行节流：本消息不参与 `coalesce_mouse_events` 的鼠标事件合并，逐帧/逐包投递
    /// 会在无界通道里积压成一串「数据回推 + 绑定重放 + 渲染」，画面要等队列排空才追上。
    ///
    /// 用法（异步任务里改完行数据后）：`global_api::request_data_sync(view_id);`
    pub(crate) fn request_data_sync(view_id: ViewId) {
        if let Some(sender) = crate::app::app::Application::get_ui_sender() {
            let _ = sender.send(crate::event::UiMessage::SyncViewData { view_id });
        }
    }

    /// 限定字段集的数据回灌投递口（高频事件的增量出口）。
    ///
    /// 与 [`request_data_sync`](Self::request_data_sync) 同为非阻塞、任意线程可调用，
    /// 但处理臂走 `sync_view_data_for` 的 `SyncPlan::Only`，只重烘点名的绑定字段。
    /// 搜索框逐字符这类高频路径应调本方法并只传实际改动的模型字段名，避免整表全量。
    /// 空 `fields` 直接不投递（不退化成全量）。
    pub(crate) fn request_data_sync_fields(view_id: ViewId, fields: &[&str]) {
        if fields.is_empty() {
            return;
        }
        if let Some(sender) = crate::app::app::Application::get_ui_sender() {
            let fields: Vec<String> = fields.iter().map(|s| (*s).to_string()).collect();
            let _ = sender.send(crate::event::UiMessage::SyncViewDataFields { view_id, fields });
        }
    }

    /// 从 View 读取数据并同步到 widget + 缓存（供 resize 重建后恢复，支持 List 和 Tree）
    pub async fn sync_list_data_to_cache(view_id: ViewId) {
        let (options_bindings, view_ref) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            if let Some(vi) = registry.get(view_id) {
                (vi.options_bindings.clone(), vi.view_ref.clone())
            } else {
                return;
            }
        };

        if let Some(vr) = view_ref {
            // 归类：只读取值路径（D3）——仅服务于 resize 重建后的缓存恢复，下一次 resize /
            // 回调收尾都会重跑，故让路不丢终态。
            let Some(v) = Self::lock_for_render(view_id, &vr) else { return; };
            for (field_name, widget_id) in &options_bindings {
                if let Some(_items) = v.get_field_as_any_vec(field_name) {
                    // 先尝试同步到 List
                    let items_for_list = v.get_field_as_any_vec(field_name).unwrap_or_default();
                    let registry = VIEW_REGISTRY.read().unwrap();
                    let list_ok = if let Some(vi) = registry.get(view_id) {
                        if let Ok(mut reg) = vi.widget_registry.lock() {
                            reg.set_list_data_any(*widget_id, items_for_list)
                        } else {
                            false
                        }
                    } else {
                        false
                    };

                    if list_ok {
                        // List 缓存
                        let cached: Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>> =
                            v.get_field_as_any_vec(field_name).into_iter().flatten()
                            .map(std::sync::Arc::from)
                            .collect();
                        let mut registry = VIEW_REGISTRY.write().unwrap();
                        if let Some(vi) = registry.get_mut(view_id) {
                            vi.list_data_cache.insert(*widget_id, cached);
                        }
                    } else {
                        // 尝试同步到 Tree
                        let items_for_tree = v.get_field_as_any_vec(field_name).unwrap_or_default();
                        // [未使用] 用于 set_tree_data_any
                        // let tree_items: Vec<Box<dyn std::any::Any + Send + Sync>> = items_for_tree.iter()
                        //     .map(|item| item.clone_any())
                        //     .collect();
                        // 缓存：从原始 ListItemData 包装为 Arc<dyn TreeItemData>
                        let tree_cached: Vec<std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>> = items_for_tree.iter()
                            .map(|item| std::sync::Arc::new(crate::component::widget::tree::AnyTreeItemData::new(item.clone_any())) as std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>)
                            .collect();

                        let registry = VIEW_REGISTRY.read().unwrap();
                        let tree_ok = if let Some(vi) = registry.get(view_id) {
                            if let Ok(mut reg) = vi.widget_registry.lock() {
                                // 重新构造 Any 数据用于设置（因为上面消耗了 tree_items）
                                let items2: Vec<Box<dyn std::any::Any + Send + Sync>> = tree_cached.iter()
                                    .map(|item| item.clone_any())
                                    .collect();
                                reg.set_tree_data_any(*widget_id, items2)
                            } else {
                                false
                            }
                        } else {
                            false
                        };

                        if tree_ok {
                            let mut registry = VIEW_REGISTRY.write().unwrap();
                            if let Some(vi) = registry.get_mut(view_id) {
                                vi.tree_data_cache.insert(*widget_id, tree_cached);
                            }
                        }
                    }
                }
            }
        }
    }

    pub async fn register_view_with_components(view_name: String, ui_name: String, components: Vec<Component>, layout_results: Vec<LayoutResult>) -> ViewId {
        Self::register_view_with_components_and_view_ref(view_name, ui_name, components, layout_results, None).await
    }

    pub async fn register_view_with_components_and_view_ref(view_name: String, ui_name: String, mut components: Vec<Component>, mut layout_results: Vec<LayoutResult>, view_ref: Option<ViewRef>) -> ViewId {
        // 与 `register_view_with_box` 共用同一套构建期结构性 pass（真机缺陷回归：本函数是**四端建窗
        // 真正存活的那份 ViewInfo** 的来源，此前不跑折叠 ⇒ DSL 的 `Case`/`When`/`Else`、`StackLayout current`、
        // `Action`、`VisualState` 原样残留 ⇒ 互斥分支全显、叠放全显、状态机/声明式 Action 不生效。
        // 详见 [`Self::run_build_time_passes`] 头注）。对已折叠过的入参树是 no-op，常驻层调用点零回归。
        let collected_states = Self::run_build_time_passes(&ui_name, &mut components, &mut layout_results);

        let widget_registry = Arc::new(Mutex::new(WidgetRegistry::new()));
        let mut callback_handlers = HashMap::new();
        let mut bindings = HashMap::new();
        let mut reverse_bindings = HashMap::new();
        let mut options_bindings = Vec::new();
        let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        
        {
            let mut reg = widget_registry.lock().unwrap();
            let mut bg_map = HashMap::new();
            crate::component::widget::widget_trait::compute_inherited_bg_map(&components, None, &mut bg_map);
            Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &components, layout_results: &layout_results, registry: &mut reg, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 96.0, bg_map: &bg_map, parent_id: None });
            reg.set_reverse_bindings(reverse_bindings);
            // 写入焦点链源树快照（折叠后的 `components`），供 registry 现算 Tab 焦点链。
            reg.set_focus_source(&components);
            // 登记状态机/隐式动画声明（同 register_view_with_box）——不随 `clear()` 清空，
            // 令 resize/热重载整树重建后声明仍在、运行期 `reconcile_states` / 隐式动画拦截照常命中。
            reg.set_state_declarations(collected_states);
        }
        
        let view_id = VIEW_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
        let log_view_name = view_name.clone();
        let view_info = ViewInfo::new(view_id, view_name, ui_name, components, layout_results, widget_registry)
            .with_view_data(view_ref.clone(), callback_handlers, bindings, options_bindings, attr_bindings)
            .with_layout_bindings(layout_bindings);
        
        {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            registry.register(view_info);
        }

        // advice #31：若本窗口视图复用了启动孤儿的共享 `ViewRef`，则在此（最终窗口的
        // 组件注册表已就位后）投递唯一一次 `on_create()`。这样 `on_create` 内的
        // `with_*_by_id` 命令式调用命中真正存活的控件树，且孤儿/窗口不会各执行一次。
        if let Some(ref vr) = view_ref {
            let ptr = Arc::as_ptr(vr) as usize;
            let pending = PENDING_STARTUP_ON_CREATE.lock().ok()
                .and_then(|mut list| list.iter().position(|(_, p, _)| *p == ptr)
                    .map(|idx| list.remove(idx)));
            if let Some((orphan_id, _, _)) = pending {
                tracing::debug!(
                    "Deferred startup on_create for window view '{}' (id={}, orphan_id={})",
                    log_view_name, view_id, orphan_id
                );
                let mut v = vr.lock().await;
                v.on_create().await;
            }
        }

        // 四端建窗真正存活的 ViewInfo 来源：首次回灌必须走权威出口 `sync_view_data`。
        // 此处曾手写一份只覆盖 Select/List/Tree 的简化循环，漏掉 `set_repeater_data` 与
        // `expand_repeater_content` ⇒ 启动首页（start_view）的 Repeater 恒停在「1 delegate nodes」
        // 空锚，主题按钮与卡片全不出现；而原地导航路径（app.rs）走了 `sync_view_data` 故正常。
        // 收敛到权威出口后两条注册入口同口径，且它本身就是上面那份循环的超集
        //（另含 Repeater / GridView / Table / 缓存与脏集提交）。
        // 归类：生命周期路径（注册收尾的首次回灌）→ 继续 `lock().await`。理由同
        // `register_view_with_box`：本视图刚登记、回调派发还进不来，等锁必不 park；
        // 而一旦让路，Select/List/Repeater 的空壳会一直空到下一次 sync 触发（可能没有）。
        Self::sync_view_data(view_id).await;

        // 推送 {{}} 属性绑定初始值：窗口创建路径的组件重建晚于本函数前的
        // register_view_from_box 首轮 apply，若不在此重推，Badge.value 等绑定
        // 会在最终存活的组件实例上丢失（显示为属性缺省值）
        Self::apply_attr_bindings(view_id).await;
        // 同理重推布局属性绑定（width/height/padding 等），使最终存活组件按模型初值重排。
        Self::apply_layout_bindings(view_id).await;

        view_id
    }

    /// 遍历指定视图内全部 Html 组件，取其绑定窗口 id，逐个幂等 `html_upsert` 校正 webview
    /// 叠加区域的位置/尺寸，并按 `visible` 同步显隐。
    ///
    /// 未注入 WebView 后端（`sys-webview` 关闭）时 [`crate::platform::webview_available`]
    /// 为 false，直接早退，桌面行为零回归、零额外开销。
    ///
    /// 调用契约：**必须在释放 `VIEW_REGISTRY` 写锁之后调用**——本函数内部会重新取
    /// `VIEW_REGISTRY` 读锁（经 `get_widget_registry_sync`）与 `Application::windows` 锁，
    /// 若调用方仍持写锁则自死锁。锁序：VIEW(读,瞬时) → widget_registry → windows，均为
    /// 取快照后即释放，无跨锁嵌套。与 canvas/媒体叠加层的位置同步钩子同构（建树/resize/
    /// 局部刷新后各调一次，幂等）。
    ///
    /// ⚠ 另一条硬约束：调用方**不得持有任一窗口的 `Mutex<Window>` 守卫**。阶段 2 的
    /// `crate::app::app::Application::get_window_id_by_view_id` 会逐个 `lock()` 窗口 Mutex 以读取 `view_id`，
    /// 而同线程对非重入 `std::sync::Mutex` 二次加锁是永久挂起（不是 `Err`），表现为
    /// 「新窗口刚建出来、还没画出首帧，点任何位置整个进程都假死」。
    pub fn sync_html_for_view(view_id: ViewId) {
        if !crate::platform::webview_available() {
            return;
        }
        // 阶段1：短读锁快照该视图的 Html 叠加参数后立即释放 widget_registry 锁。
        let ops = {
            let Some(widget_registry) = Self::get_widget_registry_sync(view_id) else { return };
            let registry = widget_registry.lock().unwrap();
            registry.collect_html_ops()
        };
        if ops.is_empty() {
            return;
        }
        // 阶段2：解析该视图绑定的窗口 id（未绑窗则跳过，孤儿视图/尚未登记的窗口不叠加）。
        let Some(window_id) = crate::app::app::Application::get_window_id_by_view_id(view_id) else {
            tracing::debug!("sync_html_for_view: view {} 尚未绑定窗口，跳过 Html 叠加", view_id);
            return;
        };
        // 阶段3：锁外逐个幂等 upsert（内部据 handle 决定创建/更新），并校正显隐。
        for (handle, content, x, y, w, h, visible, new_window, hosts) in ops {
            crate::platform::html_upsert(&handle, window_id, &content, x, y, w, h, &new_window, &hosts);
            crate::platform::html_set_visible(&handle, window_id, visible);
        }
    }

    /// 关闭指定视图内全部 Html 叠加层（视图移除/窗口关闭时调用，防原生子窗口泄漏）。
    /// 与 `sync_html_for_view` 同款锁序，须在释放 `VIEW_REGISTRY` 写锁前调用（视图仍存活时收集 handle）。
    pub fn close_html_for_view(view_id: ViewId) {
        if !crate::platform::webview_available() {
            return;
        }
        let handles = {
            let Some(widget_registry) = Self::get_widget_registry_sync(view_id) else { return };
            let registry = widget_registry.lock().unwrap();
            registry
                .collect_html_ops()
                .into_iter()
                .map(|op| op.0)
                .collect::<Vec<_>>()
        };
        if handles.is_empty() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_window_id_by_view_id(view_id) else { return };
        for handle in handles {
            crate::platform::html_close(&handle, window_id);
        }
    }

    /// 遍历指定视图内全部已设 src 的 Video 组件，取其绑定窗口 id，逐个幂等 `video_upsert`
    /// 创建/校正原生 `<video>` 叠加层的位置/尺寸，并按可见性同步显隐。
    ///
    /// 未注入视频后端（非 Web 平台）时 [`crate::platform::video_available`] 为 false，
    /// 直接早退，桌面/Android 行为零回归、零额外开销。
    ///
    /// 调用契约与 `sync_html_for_view` 相同：**必须在释放 `VIEW_REGISTRY` 写锁之后调用**，
    /// 锁序：VIEW(读,瞬时) → widget_registry → windows，均为取快照后即释放。建树/resize/
    /// 局部刷新后各调一次，幂等。
    pub fn sync_video_for_view(view_id: ViewId) {
        if !crate::platform::video_available() {
            return;
        }
        // 阶段1：短读锁快照该视图的 Video 叠加参数后立即释放 widget_registry 锁。
        let ops = {
            let Some(widget_registry) = Self::get_widget_registry_sync(view_id) else { return };
            let registry = widget_registry.lock().unwrap();
            registry.collect_video_ops()
        };
        if ops.is_empty() {
            return;
        }
        // 阶段2：解析该视图绑定的窗口 id（未绑窗则跳过）。
        let Some(window_id) = crate::app::app::Application::get_window_id_by_view_id(view_id) else {
            tracing::debug!("sync_video_for_view: view {} 尚未绑定窗口，跳过 Video 叠加", view_id);
            return;
        };
        // 阶段3：锁外逐个幂等 upsert（内部据 handle 决定创建/更新），并校正显隐。
        for (handle, src, x, y, w, h, autoplay, r#loop, volume, visible) in ops {
            crate::platform::video_upsert(&handle, window_id, &src, x, y, w, h, autoplay, r#loop, volume);
            crate::platform::video_set_visible(&handle, window_id, visible);
        }
    }

    /// 关闭指定视图内全部 Video 叠加层（视图移除/窗口关闭时调用，防 objectURL/DOM 泄漏）。
    /// 与 `sync_video_for_view` 同款锁序，须在视图仍存活时收集 handle。
    pub fn close_video_for_view(view_id: ViewId) {
        if !crate::platform::video_available() {
            return;
        }
        let handles = {
            let Some(widget_registry) = Self::get_widget_registry_sync(view_id) else { return };
            let registry = widget_registry.lock().unwrap();
            registry
                .collect_video_ops()
                .into_iter()
                .map(|op| op.0)
                .collect::<Vec<_>>()
        };
        if handles.is_empty() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_window_id_by_view_id(view_id) else { return };
        for handle in handles {
            crate::platform::video_close(&handle, window_id);
        }
    }

    /// 快照本视图内全部 Html/Video 叠加层句柄，供重建后的「求差关闭」使用。
    /// 调用方须已持有 `widget_registry` 锁；本函数不获取其他锁。
    fn collect_overlay_handles(reg: &crate::component::widget::widget_trait::WidgetRegistry) -> (Vec<String>, Vec<String>) {
        (
            reg.collect_html_ops().into_iter().map(|op| op.0).collect(),
            reg.collect_video_ops().into_iter().map(|op| op.0).collect(),
        )
    }

    /// 关闭 `before` 中存在、`after` 中已消失的 Html iframe / Video `<video>` 叠加层。
    ///
    /// 原生叠加层不随 widget 树销毁（iframe 与 `<video>` 都是独立于画布的 DOM 元素/子窗口）：
    /// 重建后句柄不在新树里的必须显式 close，否则切页/热重载后旧页面仍存活（视频还会继续出声）。
    /// 句柄仍存在者一律保留：upsert 幂等，元素不重建，播放/网页状态不中断（如媒体页内局部刷新）。
    ///
    /// 硬约束：调用方不得持有 `VIEW_REGISTRY` 写锁与任何窗口 `Mutex`（内部会逐个锁窗口读 view_id）。
    fn close_stale_overlays(
        view_id: ViewId,
        html_before: &[String],
        html_after: &[String],
        video_before: &[String],
        video_after: &[String],
    ) {
        if !crate::platform::webview_available() && !crate::platform::video_available() {
            return;
        }
        let Some(window_id) = crate::app::app::Application::get_window_id_by_view_id(view_id) else {
            return;
        };
        if crate::platform::webview_available() {
            for handle in html_before {
                if !html_after.iter().any(|h| h == handle) {
                    crate::platform::html_close(handle, window_id);
                }
            }
        }
        if crate::platform::video_available() {
            for handle in video_before {
                if !video_after.iter().any(|h| h == handle) {
                    crate::platform::video_close(handle, window_id);
                }
            }
        }
    }

    /// 主线程：把原生侧回投的 Html 事件（`@load`/`@message`/`@navigate`/`@titlechange`/`@evalresult`）
    /// 路由到对应视图/组件的 DSL `#[callback]`。
    ///
    /// 据 `window_id` 解析 `view_id`（需 windows 绑定已落定）、据 `handle` 在视图顶层注册表定位
    /// 组件数字 id，组装 `Event` 后走 `WidgetFactory::dispatch_event`。载荷同时写入 `item_data`（供
    /// `String`/`&str` 回调参数取用）与 `value`（供 `Value` 参数取用）。锁序：windows(读瞬) → widget_registry → VIEW。
    pub async fn dispatch_html_event(
        window_id: u64,
        handle: &str,
        kind: crate::app::app::HtmlEventKind,
    ) {
        let (event_type, payload) = kind.to_event();
        let Some(view_id) = crate::app::app::Application::get_view_id_by_window_id(window_id) else {
            return;
        };
        // 短锁定位 widget_id（find_html_widget_id_by_handle 内部锁 widget，不持 VIEW 锁）。
        let widget_id = {
            let Some(widget_registry) = Self::get_widget_registry_sync(view_id) else { return };
            let registry = widget_registry.lock().unwrap();
            registry.find_html_widget_id_by_handle(handle)
        };
        let Some(widget_id) = widget_id else { return };
        let mut event = Event::new(event_type, widget_id);
        event.item_data = Some(payload.clone());
        event.value = Some(huiyu_gui_common::Value::String(payload));
        Self::dispatch_event(view_id, event).await;
    }

    pub fn build_widgets_for_view_sync(view_id: ViewId, components: &[Component], layout_results: &[LayoutResult]) {
        // 先在任何锁之前快照编程式全局快捷键，避免回注时与 VIEW/widget 锁形成嵌套。
        // 下面 callback_handlers.clear() 会抹掉合成 id 的回调路由，需在重建后据此回注。
        let programmatic_shortcuts: Vec<(u64, String)> = GLOBAL_SHORTCUTS
            .read()
            .unwrap()
            .iter()
            .map(|(id, _, h)| (*id, h.clone()))
            .collect();

        // 本次重建中是否有「回注被视图锁挡掉」的段落。任一为真 ⇒ 出 VIEW 写锁后补做一轮。
        let mut resync_deferred = false;
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        // 整树重建前/后的叠加层句柄快照（供末尾求差关闭）。热重载（reload_view）会重解析 .ui，
        // 被删掉的 Html/Video 句柄不在新树里，其 iframe/`<video>` 必须显式 close；resize 重建
        // 句柄不变，diff 恒空，不打断网页/视频播放。
        let mut overlays_before: (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        let mut overlays_after: (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        if let Some(view_info) = view_registry.get_mut(view_id) {
            view_info.layout_results = layout_results.to_vec();
            view_info.components = components.to_vec();
            
            let dpi = view_info.dpi;
            let win_w = view_info.window_width as f32;
            let win_h = view_info.window_height as f32;
            
            let mut widget_registry = view_info.widget_registry.lock().unwrap();
            widget_registry.set_window_size(win_w, win_h);
            // 拖拽中因绑定文本变化触发整树重建时，clear() 会清掉在途拖拽目标与悬停区域；
            // 先抓快照，建完新树后按 id 回注，保住 @mouseup 并抑制重复 @mouseenter。
            let mouse_session = widget_registry.snapshot_mouse_session();

            let select_states = widget_registry.get_all_select_states();
            let select_multi_states = widget_registry.get_all_select_multi_states();
            let select_options = widget_registry.get_all_select_options();
            // 滚动偏移与选中态同理需在重建前抓出来：clear() 后整树是新实例，
            // 偏移归零，表现为最大化/最小化还原后页面弹回顶部
            let scroll_offsets = widget_registry.get_all_scroll_offsets();
            // 运行期态改为**组件自述 + 一条通用递归**采集，取代旧的逐组件手写快照对
            // （`get_all_stacked_selections` 等）。`bound_attrs` 取重建**前**那张 `attr_bindings`：
            // widget id 跨重建稳定（`select_states`/`scroll_offsets` 等一直按 id 回注即证），故旧表
            // 里的属性名对新实例同样有效；组件据此判断哪些态已归模型所有、不该再认领进快照
            // （否则回注会用重建前的旧值盖掉模型刚推下来的新值）。
            let mut bound_attrs: HashMap<u64, Vec<String>> = view_info
                .attr_bindings
                .iter()
                .map(|(id, list)| (*id, list.iter().map(|(attr, _)| attr.clone()).collect()))
                .collect();
            // （真机走查发现）：集合绑定（`data:` / `options:` / `model:`）登记在
            // **options_bindings** 而非 attr_bindings（见下方建件处的三分支），故上面那张表天然缺这三个
            // 属性名 ⇒ Table/List 会把「已归模型所有」的行集误认领进快照，回注时用重建前的旧行盖掉
            // RE-SYNC 刚从 view_ref 重读的新行。options_bindings 只留字段名不留属性名，这里把三个可能
            // 的属性名一并补进该件清单：各组件只认领自己关心的名字（Table/List 看 `data`），
            // 多补的名字对它无意义、并集不会误判。此刻 options_bindings 尚未被 clear（在下方），可用。
            for (_, widget_id) in &view_info.options_bindings {
                let list = bound_attrs.entry(*widget_id).or_default();
                for name in ["data", "options", "model"] {
                    if !list.iter().any(|a| a == name) {
                        list.push(name.to_string());
                    }
                }
            }
            let runtime_states = widget_registry.collect_runtime_states(&bound_attrs);
            // Tree 展开/选中态同样需在重建前抓出：clear() 后新 Tree 实例默认全折叠、无选中
            let tree_states = widget_registry.get_all_tree_states();
            // Cascader 级联数据与选中路径同样需在重建前抓出：重建后新实例无数据
            let cascader_data = widget_registry.get_all_cascader_data();
            // TreeSelect 树数据与已勾选叶子集合同样需在重建前抓出：重建后新实例无数据
            let tree_select_data = widget_registry.get_all_tree_select_data();
            // SpeedDial / Dialog 的运行期显隐快照对手写接线已撤——
            // 七类浮层宿主（Dialog/Drawer/FloatLayout/SpeedDial/Popup/Dropdown/ContextMenu）的
            // 「此刻是否开着 + 宿主坐标」统一经上面的 `runtime_states`（OverlayHostState 载荷）
            // 采集，并在 `apply_runtime_states` 回注后统一重注册/注销 Overlay。
            // Video 的播放引擎/音频句柄/运行期 src 存活于 widget 结构体内，clear() 会销毁旧引擎
            // （工作线程退出 + 音频静音）、新实例 src 复位为 DSL 占位默认值 → 黑屏无声。须在重建前
            // 抓出实际加载源与播放位置/态，重建后回注（与上述各态回注同源）。
            let video_states = widget_registry.get_all_video_states();
            // Splitter 拖定比例为运行期态，存活于 widget 结构体（非模型/DSL），clear() 后
            // 新实例复位为 DSL 声明值 → 面板比例回跳。须在重建前抓出、重建后回注（同 scroll_offsets）。
            let splitter_ratios = widget_registry.get_all_splitter_ratios();
            // 数据驱动 Tab 的动态页（如编辑器标签条：命令式 set_pages_from_data 注入、DSL 里没有）
            // 须在重建前抓取、重建后回注——否则 clear() 后新 Tab 实例页为空，标签条整体消失。
            let data_tab_pages = widget_registry.get_all_data_tab_pages();
            // 互斥选组（`active-group`）当前项同理需在重建前抓出：新实例的 `is_active` 由 DSL 静态
            // `active: true` 烘出（且该字段 `#[bind(skip)]`、不吃绑定重放），不回注则点击选组项后
            // 只要有任何属性变更引发整树重建，高亮就恒回第一项（内容已切、选中态未切）。
            let active_selections = widget_registry.get_all_active_selections();
            overlays_before = Self::collect_overlay_handles(&widget_registry);
            tracing::debug!("Saving {} select states and {} select options before rebuild", select_states.len(), select_options.len());
            // 整树重建会把正显示的浮层宿主**不经任何关闭路径**抹掉
            // （@close 不派发、业务零日志）。此前只能靠渲染门的 has_overlay 位反推、定位成本极高
            // （ 一个症状跑了三轮真机才定性）。clear() 前如有可见浮层宿主，在此留一行
            // 诊断日志，让「重建丢弃宿主」这件事本身可被观察。
            for (host_id, host_state) in &runtime_states {
                if let Some(h) = host_state.downcast_ref::<crate::component::widget::widget_trait::OverlayHostState>()
                    && h.is_visible {
                        tracing::debug!(
                            "rebuild drops visible host id={} kind={} at ({:.0},{:.0})",
                            host_id, h.kind, h.x, h.y
                        );
                    }
            }

            widget_registry.clear();
            view_info.callback_handlers.clear();
            view_info.bindings.clear();
            view_info.options_bindings.clear();
            view_info.attr_bindings.clear();
            // 失效点：整树重建会清空并重写两张绑定表（新 widget_id），派生索引随之作废。
            // 此处直写布尔而非调 `invalidate_attr_index()`：本区间持着 `view_info.widget_registry`
            // 的 guard（不相交字段借用可通过），而方法调用会把整个 `view_info` 可变借用。
            // 翻转时机在重建之前即可 —— 本区间全程同步，中间无人回表。
            view_info.attr_index_ready = false;
            // 增量指纹账同理作废：本路径下面建的是全新实例，旧账描述的是已销毁对象推过的值。
            // 不清也不会错（实例新烘的值本就等于树里的值），只是残留一堆查无此件的条目。
            view_info.baked_fingerprints.clear();
            // 整树重建换新实例：上次推给旧件的样式账作废。有属性选择器规则时以本轮建件
            // 依据的原始 `components`（DSL 样式）为新账基线，收尾 `sync_runtime_selector_styles`
            // 再只补推「运行期选择器命中」的差异（advice #57）；
            // 无规则时直接清空，收尾零开销早退。
            if crate::ui::style_sheet::has_attribute_selectors() {
                let mut base = HashMap::new();
                for c in components {
                    Self::collect_styles(c, &mut base);
                }
                view_info.runtime_style_applied = base;
            } else {
                view_info.runtime_style_applied.clear();
            }
            let mut reverse_bindings = HashMap::new();
            tracing::debug!("Building widgets for view {}, components: {}, layouts: {}", view_id, components.len(), layout_results.len());
            let mut bg_map = HashMap::new();
            crate::component::widget::widget_trait::compute_inherited_bg_map(components, None, &mut bg_map);
            Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components, layout_results, registry: &mut widget_registry, callback_handlers: &mut view_info.callback_handlers, bindings: &mut view_info.bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut view_info.options_bindings, attr_bindings: &mut view_info.attr_bindings, layout_bindings: &mut view_info.layout_bindings, dpi, bg_map: &bg_map, parent_id: None });
            widget_registry.set_reverse_bindings(reverse_bindings);
            // 整树重建（resize/热重载）后刷新焦点链源树快照（结构同折叠树，保证链与活体建件一致）。
            widget_registry.set_focus_source(components);

            // 回注编程式全局快捷键的回调路由：clear() 抹掉了 callback_handlers 里的
            // 合成 id -> 处理函数名，而 WidgetRegistry::global_shortcuts(组合 -> 合成 id)
            // 因 clear() 不触碰且同实例复用而仍在；此处仅恢复路由即可让编程式快捷键在
            // resize/热重载整树重建后继续生效。
            for (synth_id, handler) in &programmatic_shortcuts {
                view_info
                    .callback_handlers
                    .insert((*synth_id, EventType::GlobalKeyDown), handler.clone());
            }
            
            for (widget_id, options) in select_options {
                if widget_registry.set_select_options(widget_id, options) {
                    tracing::debug!("Restored select options for widget id={}", widget_id);
                }
            }

            // 恢复多选 Select 的选中索引集合（需在 options 回填之后，索引才有意义）
            for (widget_id, indices) in select_multi_states {
                if widget_registry.set_select_selected_indices(widget_id, indices) {
                    tracing::debug!("Restored multi-select widget {} selected indices", widget_id);
                }
            }

            // 重建后恢复数据
            // 1. 从 view_ref 直接重新读取数据（最可靠，不依赖缓存）
            if let Some(ref vr) = view_info.view_ref {
                if let Some(v) = Self::lock_for_resync(vr) {
                    for (field_name, widget_id) in &view_info.options_bindings {
                        // `options:` 绑定的目标可能是 Select/RadioGroup（走 set_select_options，
                        // 不进 get_field_as_any_vec 链）。重建后新件 options 为空，且按 id 抓的旧快照
                        // （get_all_select_options 只扫顶层 widgets）扫不到 Tab 页内缓存件 ⇒ 若此处不回读
                        // view_ref，resize/热重载后下拉恒 0 选项、面板弹出为空。与 sync_view_data_inner 同口径先行。
                        if let Some(options) = v.get_select_options(field_name) {
                            let count = options.len();
                            if widget_registry.set_select_options(*widget_id, options) {
                                tracing::debug!("RE-SYNC: field='{}' got {} Select options for widget={}", field_name, count, widget_id);
                                continue;
                            }
                        }
                        if let Some((cached, _)) = Self::sync_lazy_list_rows(vr, &**v, field_name, *widget_id, &mut widget_registry) {
                            view_info.list_data_cache.insert(*widget_id, cached);
                            continue;
                        }
                        if let Some(items) = v.get_field_as_any_vec(field_name) {
                            let count = items.len();
                            // 先尝试 List
                            if !widget_registry.set_list_data_any(*widget_id, items) {
                                // List 失败：先尝试 Cascader（目标 widget 是 Cascader 才成功）
                                let cascader_items: Vec<Box<dyn std::any::Any + Send + Sync>> = v.get_field_as_any_vec(field_name)
                                    .unwrap_or_default()
                                    .into_iter()
                                    .map(|item| item.clone_any())
                                    .collect();
                                if widget_registry.set_cascader_data(*widget_id, cascader_items) {
                                    tracing::debug!("RE-SYNC: field='{}' got {} Cascader items for widget={}", field_name, count, widget_id);
                                } else {
                                    // Cascader 也失败，尝试 TreeSelect（目标 widget 是 TreeSelect 才成功）
                                    let ts_items: Vec<Box<dyn std::any::Any + Send + Sync>> = v.get_field_as_any_vec(field_name)
                                        .unwrap_or_default()
                                        .into_iter()
                                        .map(|item| item.clone_any())
                                        .collect();
                                    if widget_registry.set_tree_select_data(*widget_id, ts_items) {
                                        tracing::debug!("RE-SYNC: field='{}' got {} TreeSelect items for widget={}", field_name, count, widget_id);
                                    } else {
                                    // TreeSelect 也失败，尝试 Tree（从 Vec 数据转换）
                                    let tree_items: Vec<Box<dyn std::any::Any + Send + Sync>> = v.get_field_as_any_vec(field_name)
                                        .unwrap_or_default()
                                        .into_iter()
                                        .map(|item| item.clone_any())
                                        .collect();
                                    if widget_registry.set_tree_data_any(*widget_id, tree_items) {
                                        tracing::debug!("RE-SYNC: field='{}' got {} Tree items for widget={}", field_name, count, widget_id);
                                    } else if let Some(table_items) = v.get_field_as_table_items(field_name) {
                                        // Tree also mismatched: target widget is actually a Table (get_field_as_any_vec matches
                                        // any Vec, same as the initial SYNC any_vec fallback). After a full rebuild the fresh Table
                                        // instance has no rows, so re-read from view_ref here; otherwise the table body goes blank
                                        // after resize / maximize.
                                        if widget_registry.set_table_data_from_items(*widget_id, table_items) {
                                            tracing::debug!("RE-SYNC: field='{}' restored Table items for widget={}", field_name, widget_id);
                                        }
                                    }
                                }
                                }
                            } else {
                                tracing::debug!("RE-SYNC: field='{}' got {} List items for widget={}", field_name, count, widget_id);
                            }
                        } else if let Some(tree_items) = v.get_field_as_tree_items(field_name) {
                            // 通过 get_field_as_tree_items 恢复（能正确递归构建子树）
                            tracing::debug!("RE-SYNC: field='{}' got {} tree items via get_field_as_tree_items for widget={}", field_name, tree_items.len(), widget_id);
                            widget_registry.set_tree_data_from_items(*widget_id, tree_items);
                        } else if let Some(single_item) = v.get_field_any(field_name) {
                            // 非 Vec 字段（如 tree_data: T）：通过 get_field_any 恢复
                            let wrapped = std::sync::Arc::new(crate::component::widget::tree::AnyTreeItemData::new(single_item)) as std::sync::Arc<dyn crate::component::widget::tree::TreeItemData>;
                            let tree_items_for_set: Vec<Box<dyn std::any::Any + Send + Sync>> =
                                vec![wrapped.clone_any()];
                            if widget_registry.set_tree_data_any(*widget_id, tree_items_for_set) {
                                tracing::debug!("RE-SYNC: field='{}' restored Tree data via get_field_any for widget={}", field_name, widget_id);
                            }
                        }
                    }
                } else {
                    // 视图锁被在途回调持着 ⇒ 本段整轮被跳过，绝不能静默（出写锁后补做）。
                    resync_deferred = true;
                }
            }

            // 恢复单选 Select 的选中索引（需在 options 回填之后，索引才有意义）。
            // 新建 Select 实例 options 为空、selected_index 恒 0，且 set_select_selected_index
            // 带 `index < options.len()` 越界守卫：若在 options 回填前回注索引会静默丢失，
            // 表现为 resize/热重载后单选下拉回显跳回第一项（报障：科室筛选回显成「全部科室」）。
            // 与多选恢复（下方）同口径：等快照 options 与 view_ref options_bindings 回读两条路
            // 都走完再回注。若 resync_deferred（视图锁被持），options 尚未回填、本次回注守卫
            // 落空属已知边界 —— 数据补做轮只回灌 options 不回注索引，行为与修复前一致。
            for (widget_id, selected_index) in select_states {
                if widget_registry.set_select_selected_index(widget_id, selected_index) {
                    tracing::debug!("Restored select widget {} selected_index to {}", widget_id, selected_index);
                }
            }

            // 2. 推送 {{}} 属性绑定最新值（重建后组件实例是全新的，
            // 绑定值需从 view 字段重放，否则 Badge.value 等动态属性回退为缺省值）
            // 重建前清空绑定去重记忆表：新实例须让每条绑定都「视作首次」下发标脏，
            // 否则陈旧 memo 会把未变绑定判为 unchanged 而跳过脏登记（本路径末尾另有
            // request_full_render 兜底，但清表可让增量/全量两条渲染路径语义都保持一致）。
            widget_registry.clear_binding_memo();
            if let Some(ref vr) = view_info.view_ref {
                if let Some(v) = Self::lock_for_resync(vr) {
                    // **advice §7.2**：整树重建后的属性回灌同属「绑定重放」——新建的 Input 实例
                    // 不带编辑态（`editing` 恒 false），故本作用域对全新实例是空转；只有
                    // 运行态快照回注把焦点与文本一起搬回来的那些件才可能触发护栏。
                    let _replay = AttrReplayScope::new();
                    for (widget_id, attr_list) in &view_info.attr_bindings {
                        for (attr_name, expr) in attr_list {
                            // 重建重放必须与 `apply_attr_bindings` 走**同一条**求值出口。
                            // 旧的 `v.get_field(field_name)` 只认裸字段名 ⇒ `{{表达式}}` 与反引号模板
                            // 在 resize/热重载后取不到值（属性停留在 get_attr_string 烘的标记原文上），
                            // 表现为「最大化后表达式绑定的 Label 显示 {{w * 0.6}}」。
                            if let Some(value) = Self::eval_binding_expr(&**v, expr) {
                                widget_registry.set_widget_attr(*widget_id, attr_name, &value);
                            }
                        }
                    }
                } else {
                    // `{{}}` 属性重放同样被锁挡掉 ⇒ 属性会停在 DSL 初值，必须补做。
                    resync_deferred = true;
                }
            }

            // 2.5 恢复 Cascader 级联数据与确认选中路径（view_ref 重读失败时的兜底；
            //     重读成功时 set_cascader_data 只覆盖 nodes 不清 confirmed，重复回注幂等）
            for (widget_id, nodes, confirmed) in cascader_data {
                if widget_registry.set_cascader_nodes(widget_id, nodes, confirmed) {
                    tracing::debug!("Restored cascader data for widget id={}", widget_id);
                }
            }

            // 2.6 恢复 TreeSelect 树数据与已勾选叶子集合（view_ref 重读失败时的兜底；
            //     重读成功时 set_tree_select_data 只覆盖 nodes 不清勾选，重复回注幂等）
            for (widget_id, nodes, checked) in tree_select_data {
                if widget_registry.set_tree_select_nodes(widget_id, nodes, checked) {
                    tracing::debug!("Restored tree_select data for widget id={}", widget_id);
                }
            }

            // 3. 从缓存恢复 List 数据（备选方案）
            //    用 clone_box 保留具体类型（impl FieldGettable 的结构体 / String 等），
            //    不能用 AnyListItemData::new(clone_any())：那会把具体类型擦除成 Box<dyn Any>，
            //    display_value 读不到字段而退化为 format!("{:?}", &dyn Any) → 显示 "Any { .. }"。
            for (widget_id, items) in &view_info.list_data_cache {
                let restored: Vec<Box<dyn crate::component::widget::list::ListItemData>> = items.iter()
                    .map(|item| item.clone_box())
                    .collect();
                widget_registry.set_list_data_any(*widget_id, restored);
                tracing::debug!("RESTORE: widget={} restored {} List items", widget_id, items.len());
            }

            // 4. 从缓存恢复 Tree 数据（使用 set_tree_data_from_items 保留实际类型，避免 AnyTreeItemData 包装导致 clone_any 返回 ArcAnyWrapper）
            for (widget_id, items) in &view_info.tree_data_cache {
                let restored: Vec<Box<dyn crate::component::widget::tree::TreeItemData>> = items.iter()
                    .map(|item| item.clone_box())
                    .collect();
                widget_registry.set_tree_data_from_items(*widget_id, restored);
                tracing::debug!("RESTORE: widget={} restored {} Tree items", widget_id, items.len());
            }

            // 5. 从缓存恢复 Table 数据
            for (widget_id, items) in &view_info.table_data_cache {
                let restored: Vec<Box<dyn crate::component::widget::table::TableItemData>> = items.iter()
                    .map(|item| item.clone_box())
                    .collect();
                widget_registry.set_table_data_from_items(*widget_id, restored);
                tracing::debug!("RESTORE: widget={} restored {} Table items", widget_id, items.len());
            }

            // 6. 最后恢复滚动偏移：必须在 List/Tree/Table 数据回填之后，
            // 否则条目数还是 0，可滚范围算不出来会把旧偏移钳成 0
            // 6.5 先恢复 Tab 选中页，再恢复 Tree 展开/选中态，最后恢复滚动偏移
            //（滚动偏移依赖各组件已展开的行数，Tree 展开态需先于偏移恢复）
            // 数据驱动 Tab 的动态页须在选中索引回注之前先回填，否则索引对空表 select_page 落空。
            widget_registry.restore_data_tab_pages(&data_tab_pages);

            // 互斥选组仍走独立手写对：它记的是 `(group, active-value)` 而非 widget id（跨件组态），
            // 逐件自述会在同组成员间互相清零，故不适配 `runtime_state_snapshot`（详见该钩子注释）。
            // 回注互斥选组高亮（按 `active-value` 找回新树里的同名项，与 widget id 无关）：必须在 build
            // 之后——此时新实例已按 DSL 烘好初值，此处把它矫正到重建前的真实选中项。守卫与幂等性
            // 均在 [`WidgetRegistry::restore_active_selections`] 内（新树不含该 key 时整体不动）。
            widget_registry.restore_active_selections(&active_selections);

            widget_registry.restore_tree_states(&tree_states);

            widget_registry.restore_scroll_offsets(&scroll_offsets);

            // 回注 Splitter 拖定边界，使最大化/还原后各面板比例不丢（与 DSL 声明无关）。
            for (widget_id, boundaries) in &splitter_ratios {
                if widget_registry.restore_splitter_ratio(*widget_id, boundaries) {
                    tracing::debug!("Restored splitter widget {} boundaries to {:?}", widget_id, boundaries);
                }
            }

            // 最后回注各件自述的运行期态（Tab 选中页 / Splitter 折叠 / Collapse 展开 /
            // DatePicker 选值 / Table 排序勾选 / Input 光标 …）。
            // 时机要求：① 在 `{{}}` 绑定重放与数据回填之后——钩子只认领「无绑定通道」的态，但
            // 仍不该与绑定下发抢顺序；② 在 `restore_data_tab_pages` 之后——选中索引要钳到回填好的
            // 页集；③ 在 Splitter 边界回注之后——折叠标志与折叠后的边界须同帧到位，否则箭头指反。
            widget_registry.apply_runtime_states(runtime_states);

            // 回注在途鼠标会话（含 MouseArea 的 is_pressed/is_dragging/contains_mouse 运行态），
            // 使拖拽中途的整树重建不打断「按下 → 拖拽 → 抬起」链路。
            widget_registry.restore_mouse_session(mouse_session);

            // 回注 Video 运行期播放态：必须在整树重建（新实例已按 DSL 默认 src 建好）之后，
            // 据抓取的实际源重载真流 + seek 续播 + 恢复播放态，杜绝最大化后视频黑屏/音频中断。
            widget_registry.restore_video_states(&video_states);

            // 整树重建后所有控件实例均为全新对象（Label::prev_bg_w 等增量防残影状态被清零），
            // 而持久 pixmap 仍是重建前旧画面。上面重放绑定经 set_widget_attr 只把控件标为「脏」，
            // 下一帧若走增量渲染则父容器背景不刷新 → 动态文本变短后旧长文字尾部残留。强制全量渲染，
            // 由父容器背景刷净整帧后重建，杜绝此类残影。
            widget_registry.request_full_render();

            overlays_after = Self::collect_overlay_handles(&widget_registry);
            tracing::debug!("Widget registry size: {}", widget_registry.len());

            // 诊断埋点。整树重建（resize/热重载/导航）若把带
            // `hidden: {{表达式}}` 等布局绑定的组件树以**未解析表达式**形态原样重建，
            // `is_hidden_component` 判不出隐藏 ⇒ 互斥分支同显。此处统计「登记进 layout_bindings
            // 的布局绑定数」与「重建输入树里仍为未解析表达式的条数」，不等即 `warn!`，
            // 直接暴露被漏掉的属性类别与漏重放的重建路径。release 构建编译期裁剪、零开销。
            #[cfg(debug_assertions)]
            {
                let (registered, unresolved) =
                    Self::tally_unresolved_layout_bindings(components, &view_info.layout_bindings);
                if unresolved > 0 {
                    tracing::warn!(
                        ": view={} 整树重建后仍有 {}/{} 条布局绑定未解析回具体值\
                         （组件树里仍为表达式）：若含 hidden，互斥分支可能在此轮重建后同显，\
                         说明该重建路径未复用 apply_layout_bindings 的 RE-SYNC 清单（resize 应在 locate 前调 resolve_layout_bindings_for_rebuild）",
                        view_id, unresolved, registered
                    );
                }
            }
        }
        // 释放 VIEW_REGISTRY 写锁后再同步 Html 叠加层：sync 内部会重新取读锁，若仍持写锁则自死锁。
        // 建树与 resize（handle_window_resize 内部调本函数）两条路径都经此处，故统一挂钩；幂等。
        drop(view_registry);
        // advice #57：新建/显露活件只按原始 `components` 烘样式，这里把运行期属性选择器
        // 命中的样式差异补推给新实例，消除「属性最小重放 → 布局重建」的先后顺序依赖。
        Self::sync_runtime_selector_styles(view_id, components);
        // 回注被视图锁挡掉时，登记一轮补做——投 `UiMessage::SyncViewData`（「数据回灌 +
        // 属性绑定 + 布局绑定」三步一体），由泵下一轮把新树重新灌满。这就是把「静默丢态」
        // 换成「延后一轮」的那一笔；幂等性由该处理臂自己的 memo 去重保证。
        // 为何必须放在 `drop(view_registry)` 之后：`request_data_sync` 只投消息，但补做路径会再取
        // VIEW 读锁，持着写锁调用等于为将来的自死锁留口子（与下面 `sync_html_for_view` 同理）。
        if resync_deferred {
            crate::common::perf::mark(
                "rebuild.deferred",
                0,
                &format!("view={view_id};cause=view-ref-busy"),
            );
            tracing::debug!(
                "rebuild.resync_deferred: view={view_id} 的视图锁被在途回调持有，数据/属性回注延后一轮补做"
            );
            Self::request_data_sync(view_id);
        }
        Self::sync_html_for_view(view_id);
        Self::sync_video_for_view(view_id);
        Self::close_stale_overlays(
            view_id,
            &overlays_before.0,
            &overlays_after.0,
            &overlays_before.1,
            &overlays_after.1,
        );
        // advice 10.6：本轮重建可能已把某个 `Surface` 从树上摘掉，而它的流层仍被生产者线程握着句柄活着——
        //  在收尾处对照活树归还（释放 VIEW 写锁之后、且全程让路，无流层时一次 `layer_ids()` 即返回）。
        Self::release_orphan_stream_layers(crate::app::app::Application::try_window_id_of_view(view_id));
    }

    /// **M106·C**：Repeater 行集变化的**增量建件**入口 —— [`Self::build_widgets_for_view_sync`] 的按子集对账版。
    ///
    /// 与整树重建的差别就是本批次的全部收益来源：**不** `clear()`、**不**搬那十几条运行期态
    /// （`survivor` 的实例从头到尾没被销毁，滚动偏移 / 选中态 / 播放中的 Video / 折叠态天然原地存活），
    /// 只对三列各做一遍账：
    /// - `removed` → [`WidgetRegistry::drop_widgets`] 摘件与注册表侧表，再摘 `ViewInfo` 的五张登记表与三张数据缓存；
    /// - `survivor` → 就地 [`apply_widget_rect`] 刷几何 + [`apply_baked_attrs_if_changed`] 按指纹重烘值；
    /// - `created` → 复用既有 [`Self::build_widgets_recursive`] 全路径建件并登记（含 `@event`、伪类、
    ///   浮层 Overlay、`dsl_index`、父链），只把入参换成「注入项根 + 其布局子树」切片。
    ///
    /// **M106·X2a**：三列进本函数只是**初稿**，`hidden` 这条轴要在 [`Self::reconcile_visibility`] 里
    /// 重切一遍才算数。理由：显隐位**决定件存不存在**，而不是「件的某个值变了」——`build_widgets_recursive`
    /// 命中 hidden 即整棵子树不建件、不注册绑定，而 locate 只给它推一个**零尺寸空占位**（占位仍在布局树里，
    /// 故**不能**拿「有没有布局矩形」当可见性判据）。于是行作用域 `if/else` 折出的 `hidden: {{…}}`
    /// 既不该靠 survivor 腿补推（那条腿只碰已存在的件），也不该被闸门 ⑤b 拦死；唯一正确的落点是回到
    /// created/removed 两列去建/摘。下面各段与本函数末尾那行 debug 读数用的都是**重切后**的三列。
    ///
    /// **M106·X2b**：`hidden` 之外还有一条同样「补推不到」的轴 —— **样式面**（布局族里既非几何轴亦非
    /// 可见性轴的那批，加上四张伪类表）。它们在运行期都没有下发口：`baked_attrs_of` 把布局族整族排除在
    /// 属性通道外，伪类表只在建件期折进控件专用字段，`opacity` 落在全局表 `ALPHA_OWN` ⇒ 行数据一改，
    /// survivor 腿同样画不出新值。改造前这类页面被闸门 ⑤b/⑤c 整页拒成全量重建；现在改由
    /// [`Self::reconcile_style_churn`] 按行比对样式指纹（紧接着下面那道 0) 重切）：**只把值真变过的那一行**
    /// 并进 removed+created 原地重造，其余行继续原地存活，重建面超过闸门⑦ 那把尺则落 `style-churn` 回落。
    ///
    /// **M106·X1**：闸门 ⑧ 原先把「锚点住在宿主内层」整类拒掉，因为那些件根本不在主注册表里。现在
    /// **单层 `ScrollView`** 那一类放行（其余宿主与多层链照旧拒），条件是把 `delta.host` 交下来：
    /// 前置那段先取宿主的内层旧账（`inner_live`）供下面几判「有没有实例」，2) 腿跳过那批 survivor，
    /// **2c) 腿把新内容子树送回宿主**（[`ScrollView::sync_content_children_incremental`]）——新行由宿主
    /// 建进它自己的 `cached_widget_map`（行件的几何、滚动、命中全靠那张账，写进 `reg` 渲染器根本不看），
    /// 3) 腿则只补登记（内层绑定 + DnD 能力位）。两档的等价性止于「宿主自己那份内层账与整树重建时
    /// 逐件同形」，由宿主侧的常驻测守住。
    ///
    /// 三列之外还有一腿：行增删会把**作用域外**的后续兄弟与祖先容器整体位移，那批件只刷几何
    /// 不碰属性（见 [`Self::apply_rects_outside_scope`]）——不补这一步就达不到判据 3 的「两档像素一致」。
    ///
    /// 形状照 [`Self::update_region`]——仓内既有的「局部 drop + 局部 build」先例；两者差异只在
    /// 「对账依据来自 B 的 `RepeaterDelta`」与「`survivor` 也要动（行位移 ⇒ 几何几乎必变）」。
    ///
    /// 返回 `Err(原因)` = **本轮没做成，调用方必须回落整树重建**。触发点全是「账对不上」的形态，一律按
    /// 未知即全量处理（口径同 B 阶段事实 2）：视图不存在（`no-view`）/ `survivor` 的 id 在新树上查无节点，
    /// 或它上一轮就该有件却查无实例（`survivor-unbuilt`——X2a 之后只剩这两种形态：账被改坏、以及宿主自持的
    /// 内层件那类盲区；原先「`collect_ids_into` 无条件递归 ⇒ 静态 `hidden` 子树进账却不建件」那一条已改由
    /// 可见性重切就地摘出，不再白回落；X1 之后「宿主内层」那半边已由 `inner_live` 计入，剩下的只是
    /// 绕过闸门直调 C 与未接落地腿的那类宿主）/ 单件锁被持（`survivor-locked`、`outside-locked`，让路，绝不在 UI 线程上
    /// park）/ 树里找不到该 id 的节点或布局矩形（`survivor-node-missing`、`survivor-widget-missing`、
    /// `created-rect-missing`、X1 新增的 `created-node-missing`）/ 样式面重切后**重建面**超过 ⑦ 那把尺
    /// （`style-churn`，X2b 新增：判据与⑦ 同为 3/5，量的是重切之后的三列，闸门侧无从预判）。
    ///
    /// X1 新增的宿主类 bail（`delta.host` 为 `None` 时永不触发）：`host-missing`（宿主实例不在主表——
    /// 闸门只看了新树，而宿主上一轮未建件时这是可能的）/ `host-kind`（表里那个 id 不是 `ScrollView`，
    /// 账已被改坏）/ `host-locked`（宿主被背景线程持着，绝不等锁）/ `host-node-missing`（新旧任一棵树里
    /// 查不到宿主节点）/ `host-sync`（宿主落地时预检或复用臂拿不到某个旧件的锁，那一批已原路作废）。
    ///
    /// ⚠ 那些字符串**同时是 `perf|repeater.*` 里 `bail=` 的取值**：真机复采时「闸门拒」与「闸门放行却
    /// 落空」必须能一眼分开，否则优化的靶子会指错地方（闸门太严 ⇒ 调 D 的判据；落空 ⇒ 修 C 的对账）。
    ///
    /// ⚠ **半途失败可直接回落**（调用方的义务只有再调一次全量档）：本函数改过的每一张表都在
    /// `clear()` + 全量建件的可覆盖范围内，不存在「半增量态」。这也是不把校验拆成「预检 + 执行」
    /// 两段的原因——拆了反而要证明两段之间无人插手。
    ///
    /// ⚠ **本函数不复核的前提**（全由 D 闸门 [`Self::repeater_incremental_plan`] 把关，写在这里是为了
    /// 接线时看得见）：注入子树内无残留绑定形态、无浮层宿主 tag、无 B 通道自定义组件、无第二层内层
    /// 宿主（⑧b），且本轮只有一个顶层非嵌套 Repeater 变化。少任一条，下面「跳过 RE-SYNC / 跳过状态搬运」
    /// 两步就不成立。
    ///
    /// ⚠ X1 同样**不复核**宿主账本身（`delta.host` 来自闸门⑧，本函数只在取不到/类型不对时落 bail）。宿主
    /// 轮次不给 `view_info.baked_fingerprints` 记那批内层 id：那张表只被 2) 腿读，而宿主内层的 survivor 恒被
    /// `inner_live` 跳过（烘值比对在 2c 腿里现算旧树），且全量档 `clear()` 会兜掉旧账 ⇒ 多记无用、少记无害。
    ///
    /// [`apply_widget_rect`]: crate::component::widget::widget_trait::apply_widget_rect
    /// [`apply_baked_attrs_if_changed`]: crate::component::widget::widget_trait::apply_baked_attrs_if_changed
    /// [`ScrollView::sync_content_children_incremental`]: crate::component::widget::scrollview::ScrollView::sync_content_children_incremental
    /// [`WidgetRegistry::drop_widgets`]: crate::component::widget::widget_trait::WidgetRegistry::drop_widgets
    pub(crate) fn build_widgets_incremental_for_view_sync(
        view_id: ViewId,
        components: &[Component],
        layout_results: &[LayoutResult],
        delta: &RepeaterDelta,
    ) -> Result<(), &'static str> {
        use crate::component::widget::scrollview::{InnerReuseTable, ScrollView};
        use crate::component::widget::widget_trait::{apply_baked_attrs_if_changed, apply_widget_rect, BakedFingerprint};

        let (overlays_before, overlays_after) = {
            let mut view_registry = VIEW_REGISTRY.write().unwrap();
            let Some(view_info) = view_registry.get_mut(view_id) else { return Err("no-view") };

            // X2a 要拿「上一轮那棵已烘值的树」判 survivor 究竟是「一直隐着」还是「刚被隐掉」，
            // 故必须在覆盖之前 `take` 出来（`mem::take` 只搬 Vec，不多拷一次整棵树）。
            let old_components = std::mem::take(&mut view_info.components);
            // 与全量档同口径先把两棵树写进视图：后续渲染与反查都以 ViewInfo 里这份为准。
            view_info.layout_results = layout_results.to_vec();
            view_info.components = components.to_vec();

            let dpi = view_info.dpi;
            // 先 `clone` 出 `Arc` 再上锁：否则 guard 会连带借住 `view_info.widget_registry` 字段，而下面
            // 处处要就地改 `view_info` 的其余几张表（不相交字段借用能过，但 `update_region` 已示范了
            // 克隆 Arc 这种写法更好读）。
            let registry_arc = view_info.widget_registry.clone();
            let mut reg = registry_arc.lock().unwrap();
            reg.set_window_size(view_info.window_width as f32, view_info.window_height as f32);

            // ---- 前置）定位宿主、取它的内层旧账（M106·X1）----
            // 锚点住在 `ScrollView` 里时（闸门 ⑧ 唯一放行的形态），本批三列 id 的实例**全在宿主的
            // `cached_widget_map` 上、不进主注册表**（`build_widgets_recursive` 走到 ScrollView 就止步）。
            // 于是下面几腿那句「件在不在」必须把那张表也算进来，否则就是 M106·E 真机那五轮
            // `survivor-unbuilt` 的原样复现。本步只取两份东西：宿主实例（2c 腿还要用）+ 旧账 id 集；
            // 锁取完即放——中间那几步（摘件/刷几何）都可能要再锁同一件，绝不长期霸锁。
            let (host_widget, inner_live): (Option<crate::component::widget::widget_trait::WidgetPtr>, HashSet<u64>) =
                match delta.host {
                    None => (None, HashSet::new()),
                    Some(hid) => {
                        let Some(ptr) = reg.get(hid) else { return Err("host-missing") };
                        let Ok(g) = ptr.try_lock() else { return Err("host-locked") };
                        let live: HashSet<u64> = match g.as_any().downcast_ref::<ScrollView>() {
                            // `inner_widget_entries` 会顺带触发一次 `ensure_content_widgets`：宿主若还没
                            // 渲过（刚建好就来数据），这一次把旧账补齐，口径与渲染腿完全一致。
                            Some(scroll) => scroll.inner_widget_entries().into_iter().map(|(id, _)| id).collect(),
                            None => return Err("host-kind"),
                        };
                        drop(g);
                        (Some(ptr), live)
                    }
                };

            // ---- 前置·补充）宿主内容子树的**节点账**（M106·X3）----
            // 与 `inner_live`（旧实例账）不同，这是一份节点账：ScrollView 内容区里的透明布局容器 /
            // 无底色行根**不建 widget**（`collect_all_widgets` 只在容器有视觉时才建件），它们进不了
            // `cached_widget_map`，却是 Repeater 注入子树里合法的 survivor id。缺了这份账，
            // `reconcile_visibility` 会把它们一律误判成 `survivor-unbuilt`，增量腿整轮落空。
            // 新旧两棵树都收：旧树那份兜「上一轮就有的结构节点」，新树那份兜「本轮新增的结构节点」。
            let host_inner_ids: HashSet<u64> = match delta.host {
                Some(hid) if host_widget.is_some() => {
                    let mut ids = HashSet::new();
                    for tree in [old_components.as_slice(), components] {
                        if let Some(host_node) = Self::find_component_ref(tree, hid) {
                            Self::collect_host_subtree_ids(&host_node.children, &mut ids);
                        }
                    }
                    ids
                }
                _ => HashSet::new(),
            };

            // ---- 0) 可见性重切三列，顺带做完前置复核（M106·X2a）----
            // 闸门给的是「按槽位差分」的初稿：转隐的 survivor 并进 `removed`、转显的并入 `created`、
            // 两轮都隐着的整条摘出。重切后仍留在 `survivor` 的那些要么件表本就有实例，要么落
            // `survivor-unbuilt`——宁多付一次重建，也不拿一个「id 在但件不在」的错账去增量登记。
            let (mut survivor, mut created, mut removed) = Self::reconcile_visibility(
                &old_components,
                components,
                delta,
                &reg,
                &inner_live,
                &host_inner_ids,
            )?;
            // ---- 0b) 样式面重切（M106·X2b）----
            // 布局族与四张伪类表上没有运行期下发口 ⇒ 谁的样式值变了就把谁**整行**并进 removed+created
            // 原地重造（判据与成本口径见 [`Self::reconcile_style_churn`]）。放在可见性重切之后是必须的：
            // 只有那一步能保证下面被比对的 survivor 个个都有活件，也不会把转隐/生隐的行算进重建面。
            Self::reconcile_style_churn(
                &old_components,
                components,
                delta,
                &mut survivor,
                &mut created,
                &mut removed,
                Self::count_layouts(layout_results),
            )?;
            let overlays_before = Self::collect_overlay_handles(&reg);

            // ---- 1) removed：摘件 + 摘登记 ----
            if !removed.is_empty() {
                reg.drop_widgets(&removed);
                let dropped: HashSet<u64> = removed.iter().copied().collect();
                let gone = |id: u64| dropped.contains(&id);
                view_info.callback_handlers.retain(|(wid, _), _| !gone(*wid));
                view_info.attr_bindings.retain(|wid, _| !gone(*wid));
                view_info.layout_bindings.retain(|wid, _| !gone(*wid));
                view_info.options_bindings.retain(|entry| !gone(entry.1));
                view_info.bindings.retain(|_, wid| !gone(*wid));
                view_info.list_data_cache.retain(|wid, _| !gone(*wid));
                view_info.tree_data_cache.retain(|wid, _| !gone(*wid));
                view_info.table_data_cache.retain(|wid, _| !gone(*wid));
                view_info.baked_fingerprints.retain(|wid, _| !gone(*wid));
                view_info.runtime_selector_attrs.retain(|wid, _| !gone(*wid));
                view_info.runtime_style_applied.retain(|wid, _| !gone(*wid));
            }

            // ---- 2) survivor：刷几何 + 按指纹重烘值 ----
            // 几何一律刷（收起/展开会让整列位移，且 `set_position`/`set_size` 幂等）；烘值只在
            // 指纹变了时推（同值重推会踩方法型 setter 的非幂等，见 A 阶段偏差 4）。标脏不逐件补：
            // 单层 ScrollView 宿主轮次（默认，`HYGUI_REPEATER_LOCAL=0` 可关）由收尾局部刷新接管
            //（见 4) 收尾）；非宿主轮次 / strict 档仍由 `request_full_render()` 整帧刷接管
            //（Roadmap「不拆全量请求」那条边界）。
            for &id in &survivor {
                // 宿主内层的那批 survivor 交给 2c 腿：它们不在主表（`reg.get` 恒 None），而宿主的
                // 复用臂做的正是同两件事——刷矩形 + 按指纹补推烘值（几何由宿主自算的内层布局权威）。
                // `host_inner_ids` 是同一批内容的**节点账**：透明布局容器 / 无底色行根不建 widget
                //（`collect_all_widgets` 只在容器有视觉时建件），进不了 `inner_live`，但同样由 2c 腿重建。
                if inner_live.contains(&id) || host_inner_ids.contains(&id) {
                    continue;
                }
                let (Some(node), Some(layout)) = (
                    Self::find_component_ref(components, id),
                    Self::find_layout_ref(layout_results, id),
                ) else { return Err("survivor-node-missing") };
                let Some(ptr) = reg.get(id) else { return Err("survivor-widget-missing") };
                // 单件锁按仓内铁律一律 `try_lock`：拿不到就整轮回落，绝不在 UI 线程上 park。
                let Ok(mut w) = ptr.try_lock() else { return Err("survivor-locked") };
                apply_widget_rect(&mut **w, layout);
                let (rebaked, fp) =
                    apply_baked_attrs_if_changed(&mut **w, node, view_info.baked_fingerprints.get(&id));
                drop(w);
                view_info.baked_fingerprints.insert(id, fp);
                if rebaked {
                    reg.mark_dirty(id);
                }
            }

            // ---- 2b) 作用域之外只刷几何 ----
            // 行增删会让 Repeater 的后续兄弟与祖先链上的容器**整体位移**：全量档靠「重造每一件」顺带把
            // 新矩形写进去，增量档没有那一步 ⇒ 必须自己补一遍，否则判据 3（两档像素一致）当场红。
            // 跳过两类节点：① 重切后本批三列里的 id（survivor 上面已刷、created 建件时自带矩形）；
            // ② 浮层宿主子树——全量档会重跑 overlay 重注册与摆位腿、增量档不会，此处照布局矩形硬写反而
            // 会把一个正开着的浮层拽回它在流里的位置（闸门④已保证注入子树内没有浮层宿主）。
            let mut scoped: HashSet<u64> = HashSet::new();
            scoped.extend(survivor.iter().copied());
            scoped.extend(created.iter().copied());
            // 矩形按 id 建表再遍历：`find_layout_ref` 是线性扫，逐件去查会退化成 O(件数²)。
            // ⚠ 必须**摊平**建表：`LayoutResult` 是嵌套树，顶层 `Vec` 只放根节点（一条单根页面就是 len=1），
            // 直接 `layout_results.iter()` 建表会把 head/foot 这类深层件全漏光——几何补刷静默变 no-op。
            let mut rect_of: HashMap<u64, &LayoutResult> = HashMap::new();
            Self::collect_layout_rects(layout_results, &mut rect_of);
            if !Self::apply_rects_outside_scope(components, &rect_of, &scoped, &mut reg) {
                return Err("outside-locked");
            }

            // ---- 2c) 通知宿主重建内层账（M106·X1）----
            // 这是「锚点在 ScrollView 内层」那一类页面从 ⑧ 整类拒掉换成放行的唯一前提：行件既不能
            // 由本函数建进主表（渲染器不看那张表），也不能不建（新行不上屏），只能交回宿主自己建。
            // 放在 2b 之后、3 之前：那是「主表能做的都做完了、剩下的全在宿主里」的分界线，且一旦此处
            // 落空，本函数还未碰过任何 created 腿的账（回落全量档时代价最小）。
            if let (Some(hid), Some(host_ptr)) = (delta.host, &host_widget) {
                // 新旧两棵树里的宿主节点都要在：新树那份给宿主当模板，旧树那份算「上一轮烘了什么值」。
                let (Some(host_node), Some(old_host_node)) = (
                    Self::find_component_ref(components, hid),
                    Self::find_component_ref(&old_components, hid),
                ) else { return Err("host-node-missing") };
                let template = ScrollView::wrap_content_template(host_node);
                // 旧账的烘值集：以宿主旧子树为域一次性收集（逐 id 去新树查节点是线性扫，整轮会退化成
                // O(件数²)，同 `collect_layout_rects` 那条教训）。多记不建件的节点无害，下面只取查得到的。
                let mut old_baked: HashMap<u64, BakedFingerprint> = HashMap::new();
                Self::remember_baked_fingerprints(old_host_node, &mut old_baked);
                // 复用表 = 宿主旧账里**没被本批摘掉**的那些。⚠ 必须排除 `removed`：X2b 的样式重切把
                // 「样式变了」的行同时并进 removed+created，而 `reuse_or_build` 命中旧实例就永远不会重造
                // ⇒ 不排除等于那条腿在宿主轮次静默失效（两档不等价，而屏上只会「改了没反应」）。
                let rebuilt_or_gone: HashSet<u64> = removed.iter().copied().collect();
                let mut reuse: InnerReuseTable = HashMap::new();
                {
                    let Ok(g) = host_ptr.try_lock() else { return Err("host-locked") };
                    let Some(scroll) = g.as_any().downcast_ref::<ScrollView>() else { return Err("host-kind") };
                    for (id, widget) in scroll.inner_widget_entries() {
                        if rebuilt_or_gone.contains(&id) {
                            continue;
                        }
                        // 旧树上查无此 id ⇒ 不送进表：复用臂拿不到指纹就无法判「烘值变没变」。
                        if let Some(fp) = old_baked.remove(&id) {
                            reuse.insert(id, (widget, fp));
                        }
                    }
                }
                // 落地。返 `false` = 复用件里有锁不上的（宿主入口那道试锁预检挡住，未改任何账）；
                // 此时**必须**回落，不能拿一个半增量的宿主账去画这一帧。
                let Ok(g) = host_ptr.try_lock() else { return Err("host-locked") };
                let Some(scroll) = g.as_any().downcast_ref::<ScrollView>() else { return Err("host-kind") };
                if !scroll.sync_content_children_incremental(template, reuse) {
                    return Err("host-sync");
                }
            }

            // ---- 3) created：建件 + 登记 ----
            // 两分支的分工线就是 2c：宿主轮次的新行已由宿主自己建进 `cached_widget_map`（渲染器
            // 只认那张账），本腿只能补「登记腿」；非宿主轮次仍是全路径建件。
            if !created.is_empty() {
                let created_set: HashSet<u64> = created.iter().copied().collect();
                let mut roots: Vec<(u64, Option<u64>)> = Vec::new();
                Self::plan_created_roots(components, &created_set, &|id| reg.contains(id), None, false, &mut roots);
                if host_widget.is_some() {
                    // M106·X1：只补登记，不重造。口径逐字照抄全量档 `build_widgets_recursive` 走到
                    // ScrollView 时止步做的那三件事（内层绑定 + DnD 能力位 + FormItem 深登记）；
                    // 宿主自身的 `apply_dnd_caps` 仍由宿主那档负责，不是这里的活。
                    // ⚠ 不记 `view_info.baked_fingerprints`：宿主的复用臂不读那张表，它每轮从
                    //   **上一轮那棵旧宿主子树**现算烘值（见 2c），记了也不会被读到。
                    for (root_id, _) in roots {
                        let Some(node) = Self::find_component_ref(components, root_id) else {
                            return Err("created-node-missing");
                        };
                        let mut reverse = HashMap::new();
                        Self::register_scrollview_inner_bindings(
                            std::slice::from_ref(node),
                            &mut view_info.bindings,
                            &mut reverse,
                            &mut view_info.options_bindings,
                            &mut view_info.callback_handlers,
                            &mut view_info.attr_bindings,
                            &mut view_info.layout_bindings,
                        );
                        Self::register_dnd_caps_tree(std::slice::from_ref(node), &mut reg);
                        // 与全量档同口径补 FormItem 深登记：经 update_region 增量注入的 ScrollView
                        // 表单页若漏这一腿，数据回灌后 validate/reset 又变静默 no-op（BUG-001/002）。
                        Self::register_form_items_deep(std::slice::from_ref(node), &mut reg);
                        // 同非宿主分支：只能**并**入新行那张，整表覆盖会抹掉其它区域早已登记的反向绑定。
                        reg.extend_reverse_bindings(reverse);
                    }
                } else {
                    // 底色继承表按**整棵新树**算一次（与全量档同口径）：逐根单独算会把行内 Label 的
                    // 祖先底色种子丢掉，画出来与整树重建那一帧不等价（判据 3 要求两档像素一致）。
                    let mut bg_map = HashMap::new();
                    crate::component::widget::widget_trait::compute_inherited_bg_map(components, None, &mut bg_map);
                    for (root_id, parent_id) in roots {
                        let (Some(node), Some(layout)) = (
                            Self::find_component_ref(components, root_id),
                            Self::find_layout_ref(layout_results, root_id),
                        ) else { return Err("created-rect-missing") };
                        let mut reverse = HashMap::new();
                        Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: std::slice::from_ref(node), layout_results: std::slice::from_ref(layout), registry: &mut reg, callback_handlers: &mut view_info.callback_handlers, bindings: &mut view_info.bindings, reverse_bindings: &mut reverse, options_bindings: &mut view_info.options_bindings, attr_bindings: &mut view_info.attr_bindings, layout_bindings: &mut view_info.layout_bindings, dpi, bg_map: &bg_map, parent_id });
                        // 关键区别于 `set_reverse_bindings`：增量档只能**并**入新子树那张，整表覆盖
                        // 会抹掉其它区域早已登记的反向绑定（`update_region` 当年就是靠这条出口活的）。
                        reg.extend_reverse_bindings(reverse);
                        // 新建件的指纹当场记账：它们刚被 `create_widget` 按这份节点烘好，下轮同值即整条跳过。
                        Self::remember_baked_fingerprints(node, &mut view_info.baked_fingerprints);
                    }
                }
            }

            // ---- 4) 收尾（清单与全量档逐条对齐）----
            reg.set_focus_source(components);
            // M106·X3：单层 ScrollView 宿主轮次改走局部刷新——只标脏宿主件，由宿主 render() 的
            // needs_full_redraw 分支（sync_content_children_incremental 已在 2c 腿置起）自铺并裁剪
            // 重绘其视口矩形，视频/成员列表等兄弟不进脏集不重绘。仅 host=Some 且 non-strict 时生效；
            // 非宿主轮次保持原全量语义（`HYGUI_REPEATER_LOCAL` 与 `HYGUI_REPEATER_STRICT` 均已固化）。
            let local = delta.host.is_some()
                && !crate::common::perf::repeater_strict()
                && crate::common::perf::repeater_local();
            if local {
                if let Some(hid) = delta.host {
                    reg.mark_dirty(hid);
                }
            } else {
                reg.request_full_render();
            }
            let overlays_after = Self::collect_overlay_handles(&reg);
            view_info.invalidate_attr_index();
            tracing::debug!(
                "repeater.incremental: view={} 新建 {} / 摘除 {} / 复用 {} / 收尾 {}",
                view_id,
                created.len(),
                removed.len(),
                survivor.len(),
                if local { "local" } else { "full" }
            );
            Ok::<_, &'static str>((overlays_before, overlays_after))
        }?;

        // 出 VIEW 写锁后才碰这三条腿（它们各自还要再取 VIEW 读锁，持写锁调用即自死锁）。
        // advice #57：增量新建的 Repeater 合成节点同样按本轮树重算运行期选择器样式。
        Self::sync_runtime_selector_styles(view_id, components);
        // 增量档同样可能把某个 `Surface` 从树上摘掉，故 10.6 的归还照走。
        Self::sync_html_for_view(view_id);
        Self::sync_video_for_view(view_id);
        Self::close_stale_overlays(
            view_id,
            &overlays_before.0,
            &overlays_after.0,
            &overlays_before.1,
            &overlays_after.1,
        );
        Self::release_orphan_stream_layers(crate::app::app::Application::try_window_id_of_view(view_id));
        Ok(())
    }

    /// **M106·X2a**：把 `hidden`（可见性轴）折进增量的三列账，返回重切后的 `(survivor, created, removed)`。
    ///
    /// 为什么这一步归 C 而不是归闸门：可见性的权威判据**既不在件表也不在布局树**——`build_widgets_recursive`
    /// 命中 `is_hidden_component` 就 `continue`（整棵子树不建件、不注册绑定），而 locate 给 hidden 节点推的是
    /// **零尺寸空占位**（只为与 `components` 逐位 zip 对齐），所以「有没有布局矩形」判不出显隐；而件表
    /// 只反映**上一轮**。真正的判据是「新树上可不可见」×「旧树上可不可见」×「件表有没有实例」的组合：
    ///
    /// | 新树 | 实例（主表 ∪ 宿主内层） | 旧树 | 处置 |
    /// |---|---|---|---|
    /// | 可见 | 有实例 | — | 留在 `survivor`（原腿不变；属宿主内层的那批交给落地腿 2c） |
    /// | 可见 | 无实例 | 隐着 | 并入 `created` —— 由隐转显，**补建** |
    /// | 可见 | 无实例 | 也可见 | `Err("survivor-unbuilt")` —— 该建却没建 = 未接落地腿的那类宿主盲区；宿主内容子树内节点除外（交 2c 腿重建） |
    /// | 隐 | 有实例 | — | 并入 `removed` —— 由显转隐，**摘件** |
    /// | 隐 | 无实例 | — | 三列全摘 —— 两轮都隐着、本来就没建（原先在此恒落 `survivor-unbuilt` 白回落） |
    /// | 新树上查无此节点 | — | — | `Err("survivor-unbuilt")` —— 账与树对不上，保留原 bail 语义 |
    ///
    /// `created` 侧只摘掉「生而为 hidden」的注入项（全量档同样不会为它建件），其余原样保留。
    ///
    /// `inner_live` 是**宿主自持的那批内层件 id**（M106·X1：`ScrollView` 的 `cached_widget_map` 键集）。
    /// 它们天然不进主注册表 ⇒ 只看 `reg.contains` 会把「上一轮确实有实例」误读成没有，故「有没有实例」
    /// 这一列必须并上宿主账本一起判。判据不变的部分：由显转隐仍要摘件，只是摘的那笔落在宿主侧
    ///（`sync_content_children_incremental` 按新模板重切 `cached_widget_map`，见落地腿 2c）。
    ///
    /// `host_inner_ids` 是宿主内容子树内的**全部节点 id**（新旧两棵树并集，M106·X3）：`ScrollView` 里
    /// 那批透明布局容器 / 无底色行根**不建 widget**（`collect_all_widgets` 只在容器有视觉时才建件），
    /// 因而进不了 `inner_live`，却是 Repeater 注入子树里合法的 survivor id。它们在旧轮本就「无实例」，
    /// 落地腿 2c 会按新模板整树重建宿主内层账 ⇒ 可见分支必须把它们也认作「有落地归属」；隐藏分支
    /// 仍只认 `has_instance`（两轮皆隐、从未建件的结构节点不得被计进 `removed` 放大样式 churn）。
    ///
    /// 成本：两趟带早退的树走（各 O(整页节点数)），换掉的是「行作用域 `if/else` 整页回落全量」；重切
    /// 规模不会超过注入子树本身，且摘件腿比建件腿便宜，故不必另设占比护栏（⑦ 已按结构变化面把关）。
    fn reconcile_visibility(
        old: &[Component],
        new: &[Component],
        delta: &RepeaterDelta,
        reg: &crate::component::widget::widget_trait::WidgetRegistry,
        inner_live: &HashSet<u64>,
        host_inner_ids: &HashSet<u64>,
    ) -> Result<RebuildSurvivorIds, &'static str> {
        // 「上一轮有没有实例」的权威口径：主注册表 ∪ 宿主内层账本（X1 之前只有前者）。
        let has_instance = |id: u64| reg.contains(id) || inner_live.contains(&id);
        // 「可见 survivor 有没有落地归属」：宿主内容子树内的结构节点（透明布局容器 / 无底色行根）
        // 本就不建 widget，进不了实例账；2c 腿会按新模板整树重建宿主内层账 ⇒ 它们也算有着落。
        // 隐藏分支仍只认 `has_instance`：两轮皆隐、从未建件的结构节点不得计进 `removed` 放大 churn。
        let built_visible = |id: u64| has_instance(id) || host_inner_ids.contains(&id);
        let mut wanted: HashSet<u64> = HashSet::new();
        wanted.extend(delta.survivor.iter().copied());
        wanted.extend(delta.created.iter().copied());
        let mut vis_new: HashMap<u64, bool> = HashMap::new();
        Self::collect_visibility_flags(new, &wanted, false, &mut vis_new);
        let mut vis_old: HashMap<u64, bool> = HashMap::new();
        Self::collect_visibility_flags(old, &wanted, false, &mut vis_old);

        // 生而为 hidden 的新行：全量档也不会为它建件 ⇒ 摘出去，省掉一次注定空跑的建件腿。
        let mut created: Vec<u64> = delta
            .created
            .iter()
            .copied()
            .filter(|id| vis_new.get(id) != Some(&false))
            .collect();
        let mut removed: Vec<u64> = delta.removed.clone();
        let mut survivor: Vec<u64> = Vec::with_capacity(delta.survivor.len());
        let (mut turned_on, mut turned_off, mut stayed_off) = (0usize, 0usize, 0usize);
        for &id in &delta.survivor {
            match vis_new.get(&id) {
                None => return Err("survivor-unbuilt"),
                Some(true) => {
                    if built_visible(id) {
                        survivor.push(id);
                    } else if vis_old.get(&id) == Some(&false) {
                        created.push(id);
                        turned_on += 1;
                    } else {
                        // 上一轮可见、主表和宿主账本里却都没有件：只剩两种来源——绕过闸门直调 C 的调用方，
                        // 以及 `Badge` / `Tab` 那类**已进闸门⑧ 拒因、落地腿却没接**的宿主（⑧ 只放行 ScrollView）。
                        // 这条 bail 必须留着——它是「C 被绕过闸门单独复用」时唯一的盲区探针。
                        return Err("survivor-unbuilt");
                    }
                }
                Some(false) => {
                    if has_instance(id) {
                        removed.push(id);
                        turned_off += 1;
                    } else {
                        stayed_off += 1;
                    }
                }
            }
        }
        if turned_on + turned_off + stayed_off > 0 {
            tracing::debug!(
                "repeater.visibility: 转显补建 {turned_on} / 转隐摘件 {turned_off} / 两轮皆隐跳过 {stayed_off}"
            );
        }
        Ok((survivor, created, removed))
    }

    /// 把一批组件节点及其全部后代 id（含节点自身）收进 `out`（M106·X3 宿主内容子树的节点账）。
    fn collect_host_subtree_ids(nodes: &[Component], out: &mut HashSet<u64>) {
        for node in nodes {
            out.insert(node.id);
            if !node.children.is_empty() {
                Self::collect_host_subtree_ids(&node.children, out);
            }
        }
    }

    /// 给 `wanted` 里的 id 打「本轮会不会真被建出来」的标记（`true` = 可见），口径逐字照抄
    /// [`Self::build_widgets_recursive`] 那条 `is_hidden_component` 止步臂：自身或任一祖先声明 `hidden`
    /// 即整棵子树不建件。
    ///
    /// ⚠ 递归**不剪枝**（命中 hidden 仍要继续往下记 `false`）：剪了就把「祖先被隐」的后代与「根本不在
    /// 树上」混成同一种读法，而后者才是「账被改坏」那个必须落 bail 的形态。`Badge` 的 `hidden` 是
    /// 「只藏标记不藏内容」的自有语义，已由 `is_hidden_component` 按 tag 排除 ⇒ 本函数与主递归同源，
    /// 不再另立第二份词表。
    fn collect_visibility_flags(nodes: &[Component], wanted: &HashSet<u64>, hidden: bool, out: &mut HashMap<u64, bool>) {
        if out.len() >= wanted.len() {
            return;
        }
        for node in nodes {
            let off = hidden || huiyu_gui_ui::tree::locate::is_hidden_component(node);
            if wanted.contains(&node.id) {
                out.insert(node.id, !off);
                if out.len() >= wanted.len() {
                    return;
                }
            }
            if !node.children.is_empty() {
                Self::collect_visibility_flags(&node.children, wanted, off, out);
                if out.len() >= wanted.len() {
                    return;
                }
            }
        }
    }

    /// **M106·X2b**：把「样式面发生变化」的行从 `survivor` 里重切进 `removed` + `created`（原地重造）。
    ///
    /// 为什么归 C 而不是一条闸门判据：判「变没变」要拿**上一轮那棵已烘值的树**与这一轮的比，而旧树只在
    /// 建件腿里拿得到（闸门 [`Self::repeater_incremental_plan`] 手上只有新树 + 签名），故这一步天然落在
    /// [`Self::reconcile_visibility`] 之后。两趟重切的关系是正交而非重叠：那一腿问「件该不该存在」，本腿
    /// 问「已存在那件的样式值还有没有运行期通道能推过去」——答案是没有（覆盖面与依据见
    /// [`StyleFingerprint`]），于是唯一与全量档等价的做法就是把这一行重造。
    ///
    /// ⚠ 重切**以行为单位**：同槽的任一 id 指纹不等 ⇒ 整行的 survivor 全部并入 removed+created。只重造
    /// 行根会留下行内那些「建件期按容器尺寸 / padding 折出派生位」的旧件（`Button::apply_size()` 一类），
    /// 两档就不等价了（判据 3 要求逐帧像素一致）。
    ///
    /// 护栏：重切后 `created.len() + removed.len()`（同一件计两次：摘一遍 + 建一遍）超过闸门⑦ 那把尺
    /// 即整轮落 `style-churn` 回落全量——样式逐行不同的页（每行都带 `padding: {{pad}}`）本来就该走全量。
    /// ⚠ 该判据只出现在本腿，闸门侧无法复制（它拿不到旧树），真机 `bail=` 读数里它与 `no-view` 同属
    /// 「闸门放行却落空」那一类。
    fn reconcile_style_churn(
        old: &[Component],
        new: &[Component],
        delta: &RepeaterDelta,
        survivor: &mut Vec<u64>,
        created: &mut Vec<u64>,
        removed: &mut Vec<u64>,
        page_size: usize,
    ) -> Result<(), &'static str> {
        if survivor.is_empty() {
            return Ok(());
        }
        let mut wanted: HashSet<u64> = HashSet::with_capacity(survivor.len());
        wanted.extend(survivor.iter().copied());
        let mut fp_new: HashMap<u64, StyleFingerprint> = HashMap::with_capacity(wanted.len());
        Self::collect_style_fingerprints(new, &wanted, &mut fp_new);
        let mut fp_old: HashMap<u64, StyleFingerprint> = HashMap::with_capacity(wanted.len());
        Self::collect_style_fingerprints(old, &wanted, &mut fp_old);

        // 行键：`slot_of` 给出的槽号（它覆盖右集全部 id，survivor 与 created 都在内，故不必再翻父链）。
        // 查无槽号时退化以 id 自成一元：那只可能发生在绕过闸门直调 C 的调用方（`slot_of` 为空），
        // 聚错了会把没变的行也重造，不聚那么细反而稳。
        let row_key = |id: u64| -> u64 { delta.slot_of.get(&id).map(|slot| *slot as u64).unwrap_or(id) };
        let mut dirty: HashSet<u64> = HashSet::new();
        for id in survivor.iter() {
            let changed = match (fp_new.get(id), fp_old.get(id)) {
                (Some(n), Some(o)) => n != o,
                // 旧树上查无此节点（上一轮它不在那棵树里）⇒ 按「可能变过」处理，宁重不漏。
                _ => true,
            };
            if changed {
                dirty.insert(row_key(*id));
            }
        }
        if dirty.is_empty() {
            return Ok(());
        }

        let mut keep: Vec<u64> = Vec::with_capacity(survivor.len());
        let mut rebuilt = 0usize;
        for id in survivor.iter().copied() {
            if dirty.contains(&row_key(id)) {
                removed.push(id);
                created.push(id);
                rebuilt += 1;
            } else {
                keep.push(id);
            }
        }
        let churn = created.len() + removed.len();
        let total = page_size.max(churn).max(1);
        if churn * 5 > total * 3 {
            tracing::debug!(
                "repeater.style: 回落（样式面重造 {rebuilt} 件，折算变化面 {churn} / 整页 {total}，超过 3/5）"
            );
            return Err("style-churn");
        }
        tracing::debug!("repeater.style: {rebuilt} 件按行原地重造（脏行 {} 个）", dirty.len());
        *survivor = keep;
        Ok(())
    }

    /// 把 `wanted` 里 id 的样式指纹摘进 `out`。带早退的理由与 [`Self::collect_visibility_flags`] 完全一样：
    /// 逐 id 调 `find_component_ref` 是线性扫，整轮会退化成 O(件数²)。
    ///
    /// ⚠ 与可见性那趟不同，本趟**不看 `hidden` 也不剪枝**：样式面与「件在不在」是两条正交的轴，而送进来
    /// 比对的已经是可见性重切后那份只剩「有活件」的 survivor 集（hidden 子树早在上一道就被摘出去了）。
    fn collect_style_fingerprints(
        nodes: &[Component],
        wanted: &HashSet<u64>,
        out: &mut HashMap<u64, StyleFingerprint>,
    ) {
        if out.len() >= wanted.len() {
            return;
        }
        for node in nodes {
            if wanted.contains(&node.id) {
                out.insert(node.id, Self::style_fingerprint_of(node));
                if out.len() >= wanted.len() {
                    return;
                }
            }
            if !node.children.is_empty() {
                Self::collect_style_fingerprints(&node.children, wanted, out);
                if out.len() >= wanted.len() {
                    return;
                }
            }
        }
    }

    /// 单节点的样式面指纹（口径与为何需要它见 [`StyleFingerprint`]）。纯函数、不碰件表，便于单测直查。
    ///
    /// 根表只取 [`Self::is_style_axis_attr`] 那一批；四张伪类表**整表**计入（伪类值全部只在建件期折进
    /// 控件专用字段，没有一处能经运行期补推）。属性名做 kebab→snake 归一，与 [`Self::is_layout_attr`]
    /// 同一口径，免得 `padding-left` / `padding_left` 两种写法比出两个不同键。
    fn style_fingerprint_of(node: &Component) -> StyleFingerprint {
        let mut out: StyleFingerprint = Vec::new();
        for (idx, map) in [
            &node.attributes,
            &node.hover_attributes,
            &node.clicked_attributes,
            &node.pressed_attributes,
            &node.active_attributes,
        ]
        .into_iter()
        .enumerate()
        {
            for (name, value) in map {
                if idx == 0 && !Self::is_style_axis_attr(name) {
                    continue;
                }
                out.push((format!("{idx}:{}", name.to_lowercase().replace('-', "_")), value.clone()));
            }
        }
        // 必须排序：来源是五张 `HashMap`，迭代序在两轮之间不保证一致，不排序就会把「一字未改」比成
        // 不等（随机重造行，比恒定错更难查——同 `baked_attrs_of` 当年那条教训）。
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// 把嵌套的布局树按 id **摊平**进 `out`（`LayoutResult::children` 是子层，顶层 `Vec` 只装根节点）。
    /// 同一 id 在树里只出现一次，故不存在覆盖问题。
    fn collect_layout_rects<'a>(layouts: &'a [LayoutResult], out: &mut HashMap<u64, &'a LayoutResult>) {
        for layout in layouts {
            out.insert(layout.id, layout);
            if !layout.children.is_empty() {
                Self::collect_layout_rects(&layout.children, out);
            }
        }
    }

    /// 布局树的节点总数。[`Self::collect_layout_rects`] 的计数版（闸门 ⑦ 的分母只要数、不要矩形，
    /// 不值得为它分配一张表）。
    fn count_layouts(layouts: &[LayoutResult]) -> usize {
        layouts.iter().map(|l| 1 + Self::count_layouts(&l.children)).sum()
    }

    /// [`Self::build_widgets_incremental_for_view_sync`] 的几何补刷腿：对 `scoped` 之外、件表里确有实例
    /// 的每个节点按本轮新解算的矩形跑一遍 [`apply_widget_rect`]。
    ///
    /// 与 `created`/`survivor` 两段的分工：那两段是「本批作用域内的件」（几何 + 烘值一起管），本函数
    /// 只管「作用域外的件到底被位移了多少」，因此**只刷矩形不碰属性** —— 作用域外的 DSL 文本本轮没被
    /// 任何代码改过（`expand_repeater_content` 只动注入区），烘值指纹必然相同，重推纯属白付。
    ///
    /// 任一单件锁拿不到即整轮返 `false`（交调用方回落全量）：本函数在 UI 线程上跑，按仓内铁律
    /// 绝不 park。浮层宿主子树整棵跳过，理由见调用点。
    ///
    /// [`apply_widget_rect`]: crate::component::widget::widget_trait::apply_widget_rect
    fn apply_rects_outside_scope(
        nodes: &[Component],
        rect_of: &HashMap<u64, &LayoutResult>,
        scoped: &HashSet<u64>,
        reg: &mut crate::component::widget::widget_trait::WidgetRegistry,
    ) -> bool {
        use crate::component::widget::widget_trait::apply_widget_rect;
        for node in nodes {
            if huiyu_gui_ui::tree::locate::is_floating_component(&node.tag) {
                continue;
            }
            if !scoped.contains(&node.id) {
                // 有布局矩形 = 本轮 locate 认它参与排布；件表有实例 = 它上一轮就建出来了。两者都成立才刷。
                if let Some(layout) = rect_of.get(&node.id)
                    && let Some(ptr) = reg.get(node.id) {
                        let Ok(mut w) = ptr.try_lock() else { return false };
                        apply_widget_rect(&mut **w, layout);
                    }
            }
            if !node.children.is_empty() && !Self::apply_rects_outside_scope(&node.children, rect_of, scoped, reg) {
                return false;
            }
        }
        true
    }

    /// 列出 `created` 集里**最靠上的**注入根（其祖先不在 `created` 内）连同应当登记的主表父件 id。
    ///
    /// 父链用「最近的、件表里真有实例的祖先」判定，而不是再抄一份 [`Self::build_widgets_recursive`]
    /// 的跳过名单（B 阶段事实 2 立的规矩）：件表本身就是那份名单的执行结果，一个 `contains` 即得，
    /// 未建件的 Repeater 锚点、`Window`、模板 tag 自然被跨过。
    ///
    /// `under` 位保证只登记根：根之下那些 `created` 节点本就在该根的子树递归里，再当根建一遍
    /// 就是同一件插两次、并把父链接错。
    fn plan_created_roots(
        nodes: &[Component],
        created: &HashSet<u64>,
        built: &dyn Fn(u64) -> bool,
        parent: Option<u64>,
        under: bool,
        out: &mut Vec<(u64, Option<u64>)>,
    ) {
        for node in nodes {
            let is_created = created.contains(&node.id);
            if is_created && !under {
                out.push((node.id, parent));
            }
            // 自己的件存在 ⇒ 它就是子件的父；不存在（本轮新建 / 本来就不建件）⇒ 沿用上层传下来的。
            let next_parent = if !is_created && built(node.id) { Some(node.id) } else { parent };
            if !node.children.is_empty() {
                Self::plan_created_roots(&node.children, created, built, next_parent, under || is_created, out);
            }
        }
    }

    /// 递归记下节点及其后代的烘值指纹（增量档在 `created` 建完件之后调用）。
    ///
    /// 多记不建件的节点（模板母版、`hidden` 子树）无害：本表只被 `delta.survivor` 那一段读，
    /// 而那段已先把「件表查无此件」的轮次整轮回落。
    fn remember_baked_fingerprints(node: &Component, out: &mut HashMap<u64, Vec<(String, String)>>) {
        out.insert(node.id, crate::component::widget::widget_trait::baked_attrs_of(node));
        for child in &node.children {
            Self::remember_baked_fingerprints(child, out);
        }
    }

    // ==================== M106·D：Repeater 展开的增量/全量分流闸门 ====================

    /// **M106·D**：判断本轮 Repeater 展开能不能走 C 的增量建件，能则交出对账好的 [`RepeaterDelta`]。
    ///
    /// 返 `None` = **原路整树重建**，一条判据都不进 `WidgetRegistry`（本函数只读）。判据**首版从严**，
    /// 每条都是「增量档少跑了全量档某一腿」的直接代价，不是泛泛的保守：
    ///
    /// | 条件 | 拒因 |
    /// |---|---|
    /// | ① 本轮**恰有一个** Repeater 变化，且它是顶层的 | 两个作用域同时改件表，C 那份三列对账不再自洽；嵌在别人模板里的注入项由外层整批换号 |
    /// | ② `!st.nested` | B 阶段事实 4：内层注入项每轮整批改号，外层 delta 对它完全失明而 `index_aligned` 照真 |
    /// | ③ `delta.index_aligned` ∧ 三列 id 在新树上都找得到节点 | 保号却换槽 ⇒ 复用的不是原来那一行的件；账上有 id 而树上无节点 ⇒ 树已被改坏 |
    /// | ④ 注入子树无浮层宿主 tag | 浮层的开合/摆位靠全量档那套 overlay 重注册腿，增量档不跑它 |
    /// | ⑤ 烘值后无残留绑定形态 | 残留绑定要视图级重放（RE-SYNC）——增量档正是**不搬**那两条腿才省下成本 |
    /// | ⑤b/⑤c（**已撤销**，M106·X2b） | 模板的布局族与四张伪类表**带行绑定不再被拒**：这类行改由 C 的 [`Self::reconcile_style_churn`] 按样式指纹整行原地重造（重建面过大则那边落 `style-churn` 回落）。拦下它从来不是判据，只是「增量档推不动这批属性」的止血；⑤ 本身照旧 |
    /// | ⑥ 注入子树无 B 通道自定义组件 | 前提 3：B 通道 factory 拿得到 `&LayoutResult` 却可无视，`apply_widget_rect` 对它不成立 |
    /// | ⑦ 变化面 ≤ 整页的 3/5 | 占比过半时省下的建件数抵不过增量对账本身，回落更划算 |
    /// | ⑧ 锚点的宿主链只能是「**单层 `ScrollView`**」（M106·X1 放宽） | 其余宿主（Badge/Dialog·Drawer·FloatLayout/Splitter/MenuBar 族/Tab）与多层链各自都还缺一条「换子树但留住宿主实例」的落地腿；单层 ScrollView 的内容子件由 C 的 2c 腿交回宿主重建（见 [`Self::find_host_chain`]） | 
    /// | ⑧b（M106·X1 新增）宿主轮次里行子树无内层宿主 | 嵌套宿主的实例在宿主的复用账上，而复用臂只刷矩形 + 补推烘值、**不换它的 `content_template` 快照** ⇒ 那批行永远画上一轮（见 [`GateHits::inner_host`]） |
    ///
    /// ⚠ 与 Roadmap 字面的两处口径差（已按此实现，不静默）：
    /// 1. ⑦ 原文只写「delta 占比超阈值」未记分母。这里取**整页件数**（`page_size`，由调用方传新布局树
    ///    摊平后的节点数，见 [`Self::count_layouts`]）而不是该 Repeater 自己的行数：本条要比的是「增量
    ///    vs 整树重建」两笔成本，分母就该是整树。否则「6 行→64 行」这种全量追加会被错判成不划算。
    /// 2. ⑤b/⑤c 不在 Roadmap 七条里，是 A 阶段偏差 2 自已在注释里立的「须归 D 闸门」那条欠债：
    ///    M106·D 交付时以闸门判据偿还（拦成整页回落，因为漏它会把行数据驱动的 padding 增量成旧值）。
    ///    M106·X2a 先把 `hidden` 从⑤b 拦下集里例外出去（它不靠烘值补推而靠 C 的可见性重切腿建/摘，
    ///    见 [`Self::reconcile_visibility`]）；M106·X2b 再把剩下的布局族与四张伪类表**整体撤销**——
    ///    它们由 [`Self::reconcile_style_churn`] 接住，判据从「拦」变成「重建」。**本闸门不再因属性面
    ///    覆盖不足而拒任何一轮**，剩下的拒因全是「增量档缺了某条腿」（④⑤⑥⑧）与「不划算」（①②③⑦）。
    ///
    /// 入参口径：`old_sigs`/`old_index` 必须是**展开前**从 `ViewInfo` 拷出来的（`repeater_item_index`
    /// 每轮新建、建完件才整体覆盖回去，B 阶段就是这么拿到左集的）；`new_index`/`state`/`enclosing`/
    /// `components` 则一律取 `expand_repeaters_in` 跑完后的那份新账。
    pub(crate) fn repeater_incremental_plan(args: RepeaterIncrementalPlanArgs<'_>) -> Option<RepeaterDelta> {
    let RepeaterIncrementalPlanArgs { updates, old_sigs, old_index, new_index, enclosing, state, components, page_size } = args;
        // ---- ① 本轮恰有一个顶层 Repeater 变化 ----
        // 「变化」= 展开后的签名与展开前不同（签名覆盖行数 + 模板引用字段的值，见 `repeater_signature`）。
        // 只看结构差会漏掉「行数没变、文本变了」那一类（它在 `already_built` 判据之外），所以必须比签名。
        let mut changed: Vec<u64> = Vec::new();
        for (rid, _) in updates {
            let Some(st) = state.get(rid) else {
                // 名单里报了它、展开后却查无记账：本轮连展开都没做成，形态未知 ⇒ 全量。
                tracing::debug!("repeater.gate: 拒于①（rid={rid} 展开后无记账）");
                return None;
            };
            if old_sigs.get(rid).map(String::as_str) != Some(st.signature.as_str()) {
                // 「无账」与「记了账但值变了」是两回事：前者说明上一轮就没给这个 rid 落账（初次展开后
                // 紧接着改数据的那一轮就是这样），左集为空 ⇒ 差分无从谈起。真机复采时得能一眼看出
                // 闸门是被哪一类挡住的，故把两个签名（控制字符转成可读分隔）都打出来。
                let flat = |s: &str| -> String {
                    let t = s.replace('\u{1}', "<f>").replace('\u{2}', "#").replace('\u{3}', "|");
                    t.chars().take(200).collect()
                };
                tracing::debug!(
                    "repeater.gate: rid={rid} 签名{}（旧 [{}] → 新 [{}]）",
                    if old_sigs.contains_key(rid) { "变化" } else { "无账" },
                    old_sigs.get(rid).map(|s| flat(s.as_str())).unwrap_or_default(),
                    flat(st.signature.as_str())
                );
                changed.push(*rid);
            }
        }
        if changed.len() != 1 {
            tracing::debug!("repeater.gate: 拒于①（本轮变化的 Repeater 有 {} 个）", changed.len());
            return None;
        }
        let rid = changed[0];
        if enclosing.contains_key(&rid) {
            tracing::debug!("repeater.gate: 拒于①（rid={rid} 嵌在别的 Repeater 模板里，不是顶层）");
            return None;
        }
        // ---- ⑧ 锚点所在的内层宿主 ----
        // M106·E 真机复采抓出的范围缺陷（当年整类拒掉）：`build_widgets_recursive` 到下面这批 tag 一律
        // 止步不下钻，其内容子件由宿主自持、永不进主注册表。于是宿主内层的 Repeater 在增量档两头不讨好：
        // survivor 过不了 C 的前置复核（恒 `survivor-unbuilt`，白付一遍闸门与差分），而侥幸只剩 created 时
        // 又会把新行建进渲染器不看的那张表（宿主持的是建件期的 `content_template` 快照）⇒ 新行不上屏。
        //
        // **M106·X1 把其中一类换成放行**：链上**恰好只有一个 `ScrollView`** 时不再拒，而是把宿主节点 id
        // 随 delta 交下去，由 C 的 2c 腿通知宿主自己重建内层账（`sync_content_children_incremental`）。
        // 其余宿主仍整类拦着，因为它们各自还缺一条等价的落地腿，不是「顺手也能改」：
        // - `Badge` / `Dialog`·`Drawer`·`FloatLayout` / `Splitter` / `Tab`：内容由宿主工厂在建件期一次性
        //   收走（`build_content_children` / 模板池 / 面板拆分），外部没有「换子树但留住宿主实例」的入口；
        // - 链上有两层宿主（如 ScrollView 套 ScrollView）：只同步最内层会把外层那份旧模板留在账上，
        //   同步行里再嵌宿主则是下一条 ⑧b 的形态。
        // ⚠ 取的是**最内层**那个宿主（直接持有内容子树的那位），不是最外层——见 [`Self::find_host_chain`]。
        let mut chain: Vec<(&'static str, u64)> = Vec::new();
        if !Self::find_host_chain(components, rid, &mut chain) {
            tracing::debug!("repeater.gate: 拒于⑧（rid={rid} 在新树里查无锚点）");
            return None;
        }
        let host: Option<u64> = match chain.as_slice() {
            [] => None,
            [("ScrollView", hid)] => Some(*hid),
            other => {
                let names: Vec<&str> = other.iter().map(|(t, _)| *t).collect();
                tracing::debug!("repeater.gate: 拒于⑧（rid={rid} 的宿主链是 [{}]，只有单层 ScrollView 已接上落地腿）", names.join(", "));
                return None;
            }
        };
        let hosted = host.is_some();
        // ---- ② 模板不含内层 Repeater ----
        if state.get(&rid).map(|st| st.nested).unwrap_or(true) {
            tracing::debug!("repeater.gate: 拒于②（rid={rid} 模板含内层 Repeater）");
            return None;
        }
        // ---- ③ 槽位对齐 ----
        // 三列天然只含本 rid 的槽（`repeater_slot_groups` 按 rid 筛），所以上面那句「只一个变化」
        // 己把「delta 全落在其注入子树」一并成立；本步只再校 `index_aligned`。
        let mut delta = Self::diff_repeater_slots(
            &Self::repeater_slot_groups(Some(old_index), rid),
            &Self::repeater_slot_groups(Some(new_index), rid),
        );
        if !delta.index_aligned {
            tracing::debug!("repeater.gate: 拒于③（rid={rid} 有 survivor 换了槽位或右集不自洽）");
            return None;
        }
        let mut ids: HashSet<u64> = HashSet::new();
        ids.extend(delta.created.iter().copied());
        ids.extend(delta.survivor.iter().copied());
        let mut scope: Vec<&Component> = Vec::with_capacity(ids.len());
        Self::collect_scope_nodes(components, &ids, &mut scope);
        if scope.len() != ids.len() {
            tracing::debug!(
                "repeater.gate: 拒于③（rid={rid} 注入子树缺 {}/{} 个节点）",
                ids.len() - scope.len(),
                ids.len()
            );
            return None;
        }
        // ---- ④⑤⑥：烘完的注入节点扫一遍；X2b 后锚点下的模板母版只剩④⑥（tag 类）要扫 ----
        // 上面那句 `hosted` 多带一条判据（⑧b）：宿主轮次里行子树不得再含内层宿主，否则复用臂不会换
        // 那个嵌套宿主的模板快照（两档分叉）。非宿主轮次传 `false`，与改造前逐字同形。
        let mut hits = GateHits::default();
        for node in scope {
            Self::gate_hits_of_node(node, false, hosted, &mut hits);
        }
        let Some(anchor) = Self::find_component_ref(components, rid) else {
            tracing::debug!("repeater.gate: 拒于①（rid={rid} 在新树里找不到锚点）");
            return None;
        };
        Self::scan_gate_nodes(&anchor.children, true, hosted, &mut hits);
        if hits.host_or_custom {
            tracing::debug!("repeater.gate: 拒于④⑥（rid={rid} 子树里有浮层宿主 / B 通道自定义组件）");
            return None;
        }
        if hits.residual_binding {
            tracing::debug!("repeater.gate: 拒于⑤（rid={rid} 烘值后仍有残留绑定形态）");
            return None;
        }
        if hits.inner_host {
            tracing::debug!("repeater.gate: 拒于⑧b（rid={rid} 已在宿主内层，行子树里又嵌了一个内层宿主）");
            return None;
        }
        // ---- ⑦ 变化面占比 ----
        let churn = delta.created.len() + delta.removed.len();
        let total = page_size.max(churn).max(1);
        if churn * 5 > total * 3 {
            tracing::debug!(
                "repeater.gate: 拒于⑦（rid={rid} 变化 {churn} 件 / 整页 {total} 件，超过 3/5）",
            );
            return None;
        }
        tracing::debug!(
            "repeater.gate: rid={rid} 走增量（新建 {} / 摘除 {} / 复用 {}{}）",
            delta.created.len(),
            delta.removed.len(),
            delta.survivor.len(),
            match host {
                Some(hid) => format!("，宿主 {hid}"),
                None => String::new(),
            }
        );
        delta.host = host;
        Some(delta)
    }

    /// 闸门⑧ 的名单：**主递归到此止步、内容子件不进主注册表**的那批宿主 tag。
    ///
    /// ⚠ 本表必须与 [`Self::build_widgets_recursive`] 里那串 `else if component.tag == …` 止步臂逐条对齐
    /// （ScrollView / Badge / Dialog·Drawer·FloatLayout / Splitter / MenuBar·ToolBar·SpeedDial·Dropdown），
    /// 外加 `Tab`（它的 `layout.children` 为空，主递归事实上也下不去，页内容由 L10408 那条专用臂登记）。
    /// 改那一处名单必须同步改这里：多一项⇒增量档错画，少一项⇒白落空一轮。两例常驻回归
    /// （`gate_rejects_when_the_repeater_lives_inside_an_inner_host` 与同族的分叉例）就是钉这个的。
    fn inner_host_tag(tag: &str) -> Option<&'static str> {
        match tag {
            "ScrollView" => Some("ScrollView"),
            "Badge" => Some("Badge"),
            "Dialog" => Some("Dialog"),
            "Drawer" => Some("Drawer"),
            "FloatLayout" => Some("FloatLayout"),
            "Splitter" => Some("Splitter"),
            "MenuBar" => Some("MenuBar"),
            "ToolBar" => Some("ToolBar"),
            "SpeedDial" => Some("SpeedDial"),
            "Dropdown" => Some("Dropdown"),
            "Tab" => Some("Tab"),
            _ => None,
        }
    }

    /// 沿组件树找 `rid` 的锚点，把它上方的**整条内层宿主链**（自外向内）追加进 `chain`。
    ///
    /// 返 `false` = 树上查无该 id（调用方须按「账与树对不上」处理）。
    ///
    /// 与改造前那版（回报「最近的宿主 tag」）的唯一语义差是**内层覆盖外层**：命中即 `push`、回溯才
    /// `pop`，所以 `chain.last()` 永远是**直接持有内容子树的那位宿主**。放宽 ⑧ 后 C 要用的正是它——
    /// 拿最外层那位去同步，行会建进外层宿主的账、而内层宿主仍按自己的旧模板画，两档必然不等价。
    /// 旧版那句「只追祖先链、不查注入子树」的口径保持不动：行里自己嵌一个 `ScrollView` 在锚点不
    /// 宿主时照旧合法（该宿主节点照常进主表），只有宿主轮次才由 ⑧b 拦（见 [`GateHits::inner_host`]）。
    fn find_host_chain(nodes: &[Component], rid: u64, chain: &mut Vec<(&'static str, u64)>) -> bool {
        for node in nodes {
            if node.id == rid {
                return true;
            }
            let host = Self::inner_host_tag(&node.tag);
            if let Some(tag) = host {
                chain.push((tag, node.id));
            }
            if Self::find_host_chain(&node.children, rid, chain) {
                return true;
            }
            if host.is_some() {
                chain.pop();
            }
        }
        false
    }

    /// 把 `ids` 里的节点从组件树上摘进 `out`（命中后**继续下探**：`collect_ids_into` 登记的是注入项
    /// 的全部后代，所以一个 id 对应树上唯一一个节点，`out.len()` 能直接当「账与树对不对得上」用）。
    fn collect_scope_nodes<'a>(nodes: &'a [Component], ids: &HashSet<u64>, out: &mut Vec<&'a Component>) {
        for node in nodes {
            if ids.contains(&node.id) {
                out.push(node);
            }
            if !node.children.is_empty() {
                Self::collect_scope_nodes(&node.children, ids, out);
            }
        }
    }

    /// 递归扫模板母版（委托树，绑定原样都在）：自 M106·X2b 起**只采④⑥两类 tag 位**——⑤b/⑤c 已撤销，
    /// 而⑤ 本来就不适用于母版（母版本来就满是绑定）。递归继续留着是为了“行里藏了个浮层/自定义件”
    /// 那种形态仍能被拒（只靠注入节点那一轮扫不到未展开的模板臂）。
    /// `hosted` = 本轮是宿主轮次，额外采⑧b（见 [`GateHits::inner_host`]）。
    fn scan_gate_nodes(nodes: &[Component], master: bool, hosted: bool, hits: &mut GateHits) {
        for node in nodes {
            Self::gate_hits_of_node(node, master, hosted, hits);
            if !node.children.is_empty() {
                Self::scan_gate_nodes(&node.children, master, hosted, hits);
            }
        }
    }

    /// 单节点判据：tag 而**不**看子树（注入节点已由 `collect_scope_nodes` 逐个送到这里，母版那边由
    /// [`Self::scan_gate_nodes`] 递归）。
    fn gate_hits_of_node(node: &Component, master: bool, hosted: bool, hits: &mut GateHits) {
        use crate::ui::custom_widget::lookup_custom_widget_factory;
        if huiyu_gui_ui::tree::locate::is_floating_component(&node.tag)
            || lookup_custom_widget_factory(&node.tag).is_some()
        {
            hits.host_or_custom = true;
        }
        // **M106·X1 判据⑧b**：只在宿主轮次累加（非宿主轮次恒 false，与改造前逐字同形）。
        // 必须放在下面那个 `master` 早退之前——未展开的模板臂也要扫到。
        if hosted && Self::inner_host_tag(&node.tag).is_some() {
            hits.inner_host = true;
        }
        // **M106·X2b**：模板母版只剩 tag 类判据（④⑥）——原先此处要扫五张表拦⑤b/⑤c，现在那批
        // 属性面全部交给 C 的 [`Self::reconcile_style_churn`] 接，绑在布局族 / 伪类表上不再拒。
        if master {
            return;
        }
        // 烘完的注入节点：五张属性表一并看，任一处仍有绑定形态 ⇒ ⑤（需视图级重放）。
        // 烘值与指纹在这两点上并不对称——`repeater::bake_component` 五张表都烘，而 `baked_attrs_of`
        // 只读根表 ⇒ 残留形态只能统一回落，不能指望增量档把伪类臂重放。
        for map in [
            &node.attributes,
            &node.hover_attributes,
            &node.clicked_attributes,
            &node.pressed_attributes,
            &node.active_attributes,
        ] {
            for value in map.values() {
                if Self::attr_value_is_binding(value) {
                    hits.residual_binding = true;
                }
            }
        }
    }

    /// 布局族里「**只**由几何轴承担」的那四个：`width`/`height`/`x`/`y`。
    ///
    /// 它们是样式面（[`Self::is_style_axis_attr`]）的第一条排除线：值只经 locate 参与解算，结果再由
    /// [`apply_widget_rect`](crate::component::widget::widget_trait::apply_widget_rect) 无条件落件
    /// （`set_position` / `set_size` 是 trait 必填方法）⇒ 行数据驱动的 `height: {{text_h}}` 这类常见写法
    /// 不需重造件就能拿到新值（把它们并进样式面只会让动画页每帧重建，反噬增量收益）。
    /// 残留风险只有一条：行值在 `wrap_content` 与具体数值之间切换时，建件期据此折出的派生位
    /// （如 `Label::auto_width`）不会跟着改 —— 属边角形态，在 Roadmap 的登记口径里写明。
    fn is_rect_axis_attr(name: &str) -> bool {
        matches!(
            name.to_lowercase().replace('-', "_").as_str(),
            "width" | "height" | "x" | "y"
        )
    }

    /// 布局族里由**可见性轴**承担的那一条：`hidden`。
    ///
    /// 它与几何轴（[`Self::is_rect_axis_attr`]）同为样式面的排除线，但机制完全不同：几何轴的值只经
    /// locate 解算再无条件落件，而 `hidden` **决定件存不存在**——主递归命中即整棵子树不建件、不注册
    /// 绑定。所以行绑定型 `hidden`（即 `Case` / `When` / `Else` 折叠出的行作用域显隐）既推不进 survivor
    /// 腿的 `set_attr`，也不该计进样式指纹（否则同一行会被两条腿重复摘建）；它由
    /// [`Self::reconcile_visibility`] 回到 created/removed 两列去建/摘。
    /// **该例外与那条腿同进退**：拆了可见性重切腿就必须把 `hidden` 重新拦回闸门，否则行会从屏幕上
    /// “消失”却依然挂在件表里（错得比不优化更隐蔽）。M106·X2b 撤销⑤b/⑤c 时**没有**动它。
    fn is_visibility_axis_attr(name: &str) -> bool {
        name.to_lowercase().replace('-', "_") == "hidden"
    }

    /// 布局族里由**样式面**承担的那一批（[`StyleFingerprint`] 在根表上的取键口径）。
    ///
    /// 三条线一起定集：在 [`Self::is_layout_attr`] 内、不在几何轴、不在可见性轴 —— 剩下的
    /// `padding*`/`margin*`/`space`/`gap`/`weight`/`min_*`/`max_*`/`opacity` 全部**只在建件期**折进控件
    /// 专用字段（`Button.padding_*` 一类）或全局表（`opacity` → `ALPHA_OWN`），运行期没有下发口 ⇒
    /// 它们便进了 `reconcile_style_churn` 的重建名单。⚠ 本函数同时是那两条排除线的**唯一消费者**：
    /// 拆了它，上面那两个谓词就变 dead code（它们作为⑤b 时代例外留到今日，靠本函数保持活性）。
    fn is_style_axis_attr(name: &str) -> bool {
        Self::is_layout_attr(name) && !Self::is_rect_axis_attr(name) && !Self::is_visibility_axis_attr(name)
    }

    /// 该属性值里是否**仍有绑定形态**（含 `Border`/`Values` 递归内层）。口径逐字对齐
    /// `repeater::bake_attr_value` 的保留规则：`Interpolation`/`Expression` 恒为绑定；`Template`
    /// 与 `String` 只在残留 `{{` 时算；`Border`/`Values` 本身不是绑定，但内层可以藏着绑定。
    fn attr_value_is_binding(value: &AttrValue) -> bool {
        match value {
            AttrValue::Interpolation(_) | AttrValue::Expression(_) => true,
            AttrValue::Template(s) | AttrValue::String(s) => s.contains("{{"),
            AttrValue::Border(a, b, c) => {
                Self::attr_value_is_binding(a) || Self::attr_value_is_binding(b) || Self::attr_value_is_binding(c)
            }
            AttrValue::Values(vs) => vs.iter().any(Self::attr_value_is_binding),
            _ => false,
        }
    }

    pub async fn reload_view(view_id: ViewId) -> bool {
        let view_ref = {
            let view_registry = VIEW_REGISTRY.read().unwrap();
            view_registry.get(view_id).and_then(|v| v.get_view_ref())
        };
        
        if let Some(view_ref) = view_ref {
            // 归类：生命周期路径（热重载整页重建）→ 继续 `lock().await`：`reload_ui` 的返回值
            // 决定是否重建组件树，跳过即等于这次热重载没发生，没有任何后续路径会补做。
            let mut v = view_ref.lock().await;
            if v.reload_ui() {
                let ui_content = v.get_ui_content().to_string();
                let ui_name = v.get_ui_name().to_string();
                drop(v);
                
                let (mut new_components, was_cached) = crate::ui::parse_cache::parse_layout_cached(&ui_name, &ui_content);
                
                let (width, height, dpi) = {
                    let view_registry = VIEW_REGISTRY.read().unwrap();
                    if let Some(view_info) = view_registry.get(view_id) {
                        (view_info.window_width, view_info.window_height, view_info.dpi)
                    } else {
                        (800, 600, 96.0)
                    }
                };
                
                // 走「常驻层让位后可用区」的同一出口（advice §65）：此前这里直接按**整窗**定位，
                // 热重载一次整页就上移 `inset`、页内 `position: center` 浮层偏 `inset/2`，
                // 与建窗 / resize / 最大化 三条正常路径静默不一致（热重载态读数因此不可信）。
                // 窗口 id 由视图回查，口径同 `is_persistent_retained_for_view`。
                let window = crate::app::app::Application::try_window_id_of_view(view_id);
                let (mut layout_results, inset) = Self::locate_content_with_persistent_inset(
                    window,
                    view_id,
                    &new_components,
                    width,
                    height,
                    Some(dpi),
                );
                // 热重载重新解析出的是**折叠前**的原始树（缓存里存的也是），必须重跑构建期 pass 再重建：
                // 紧随的 `build_widgets_for_view_sync` 会把这份树整页写进 `view_info.components` 并按它
                // 重建 `attr_bindings`/`layout_bindings` ⇒ 漏这一段就等于「改一次 .ui 就把条件分支/叠放/
                // Action/VisualState 全部打回未折叠」，此前存活视图的折叠成果被未折叠树覆盖。
                // 摘除出的状态声明在重建完成后回灌 registry（`clear()` 不清该字段，但本次 .ui 可能已改）。
                let collected_states = Self::run_build_time_passes(&ui_name, &mut new_components, &mut layout_results);
                // 折叠 pass 产出的 `hidden: {{表达式}}` 等布局绑定仍是未解析形态：与 navigate / resize /
                // 首帧建件同口径，在重建（build_widgets_for_view_sync）之前按当前模型烘回具体值，
                // 否则互斥分支同显且埋点报「整树重建后仍有 N/N 条布局绑定未解析」。
                Self::resolve_layout_bindings_for_rebuild(view_id, &mut new_components);

                // 尝试增量更新
                let old_components = {
                    let view_registry = VIEW_REGISTRY.read().unwrap();
                    view_registry.get(view_id).map(|v| v.components.clone()).unwrap_or_default()
                };

                if !was_cached && !old_components.is_empty() {
                    let diff = crate::ui::parse_cache::diff_components(&old_components, &new_components);
                    let update = crate::ui::parse_cache::compute_incremental_update(&old_components, &new_components, &diff);
                    
                    if !update.full_rebuild && !update.preserved_ids.is_empty() {
                        tracing::debug!("Incremental reload for view {}: {} preserved, {} rebuild",
                            view_id, update.preserved_ids.len(), update.rebuild_ids.len());
                    } else {
                        tracing::debug!("Full rebuild for view {} (change ratio too high or first load)", view_id);
                    }
                }
                
                Self::build_widgets_for_view_sync(view_id, &new_components, &layout_results);
                // 热重载整页重建后必须重新回灌 Repeater 数据（cards / themes 等），
                // 否则只有锚点、没有展开项，表现为「一改 .ui 就白屏/只剩标题」。
                // 与 start_view 首帧注册入口同口径：统一走 sync_view_data，不使用简化同步循环。
                Self::sync_view_data(view_id).await;
                // 回灌本次 .ui 摘出的状态机/隐式动画声明（与两个注册入口的 `set_state_declarations` 同责）：
                // 重建复用同一 registry 实例、`clear()` 又刻意保留该字段，故不在此覆盖就会继续跑改前的旧声明。
                {
                    let registry = VIEW_REGISTRY.read().unwrap();
                    if let Some(vi) = registry.get(view_id)
                        && let Ok(mut reg) = vi.widget_registry.lock() {
                            reg.set_state_declarations(collected_states);
                        }
                }
                
                // 日志同时落「整窗」与「实际内容区（让位后）」两组尺寸（advice §65 建议 2）：
                // 只报整窗时，取证极易把「框架认为浮层按整窗居中」读成结论——本节就曾被这条读数带偏。
                let (dx, dy, aw, ah) = inset.unwrap_or((0.0, 0.0, width as f32, height as f32));
                tracing::debug!(
                    "View {} reloaded successfully with window {}x{} dpi {} (content {}x{} at {},{}) (cached: {})",
                    view_id, width, height, dpi, aw, ah, dx, dy, was_cached
                );
                return true;
            }
        }
        false
    }

    pub fn reload_view_sync(view_id: ViewId) -> bool {
        let view_ref = {
            let view_registry = VIEW_REGISTRY.read().unwrap();
            view_registry.get(view_id).and_then(|v| v.get_view_ref())
        };
        
        if let Some(view_ref) = view_ref {
            let rt = tokio::runtime::Handle::current();
            let mut v = rt.block_on(view_ref.lock());
            if v.reload_ui() {
                let ui_content = v.get_ui_content().to_string();
                let ui_name = v.get_ui_name().to_string();
                drop(v);
                
                let (mut new_components, was_cached) = crate::ui::parse_cache::parse_layout_cached(&ui_name, &ui_content);
                
                let (width, height, dpi) = {
                    let view_registry = VIEW_REGISTRY.read().unwrap();
                    if let Some(view_info) = view_registry.get(view_id) {
                        (view_info.window_width, view_info.window_height, view_info.dpi)
                    } else {
                        (800, 600, 96.0)
                    }
                };
                
                // 走「常驻层让位后可用区」的同一出口（advice §65）：此前这里直接按**整窗**定位，
                // 热重载一次整页就上移 `inset`、页内 `position: center` 浮层偏 `inset/2`，
                // 与建窗 / resize / 最大化 三条正常路径静默不一致（热重载态读数因此不可信）。
                // 窗口 id 由视图回查，口径同 `is_persistent_retained_for_view`。
                let window = crate::app::app::Application::try_window_id_of_view(view_id);
                let (mut layout_results, inset) = Self::locate_content_with_persistent_inset(
                    window,
                    view_id,
                    &new_components,
                    width,
                    height,
                    Some(dpi),
                );
                // 热重载重新解析出的是**折叠前**的原始树（缓存里存的也是），必须重跑构建期 pass 再重建：
                // 紧随的 `build_widgets_for_view_sync` 会把这份树整页写进 `view_info.components` 并按它
                // 重建 `attr_bindings`/`layout_bindings` ⇒ 漏这一段就等于「改一次 .ui 就把条件分支/叠放/
                // Action/VisualState 全部打回未折叠」，此前存活视图的折叠成果被未折叠树覆盖。
                // 摘除出的状态声明在重建完成后回灌 registry（`clear()` 不清该字段，但本次 .ui 可能已改）。
                let collected_states = Self::run_build_time_passes(&ui_name, &mut new_components, &mut layout_results);
                // 折叠 pass 产出的 `hidden: {{表达式}}` 等布局绑定仍是未解析形态：与 navigate / resize /
                // 首帧建件同口径，在重建（build_widgets_for_view_sync）之前按当前模型烘回具体值，
                // 否则互斥分支同显且埋点报「整树重建后仍有 N/N 条布局绑定未解析」。
                Self::resolve_layout_bindings_for_rebuild(view_id, &mut new_components);

                // 尝试增量更新
                let old_components = {
                    let view_registry = VIEW_REGISTRY.read().unwrap();
                    view_registry.get(view_id).map(|v| v.components.clone()).unwrap_or_default()
                };

                if !was_cached && !old_components.is_empty() {
                    let diff = crate::ui::parse_cache::diff_components(&old_components, &new_components);
                    let update = crate::ui::parse_cache::compute_incremental_update(&old_components, &new_components, &diff);
                    
                    if !update.full_rebuild && !update.preserved_ids.is_empty() {
                        tracing::debug!("Incremental reload for view {}: {} preserved, {} rebuild",
                            view_id, update.preserved_ids.len(), update.rebuild_ids.len());
                    } else {
                        tracing::debug!("Full rebuild for view {} (change ratio too high or first load)", view_id);
                    }
                }
                
                Self::build_widgets_for_view_sync(view_id, &new_components, &layout_results);
                // 热重载整页重建后必须重新回灌 Repeater 数据（cards / themes 等），
                // 否则只有锚点、没有展开项，表现为「一改 .ui 就白屏/只剩标题」。
                rt.block_on(Self::sync_view_data(view_id));
                // 回灌本次 .ui 摘出的状态机/隐式动画声明（与两个注册入口的 `set_state_declarations` 同责）：
                // 重建复用同一 registry 实例、`clear()` 又刻意保留该字段，故不在此覆盖就会继续跑改前的旧声明。
                {
                    let registry = VIEW_REGISTRY.read().unwrap();
                    if let Some(vi) = registry.get(view_id)
                        && let Ok(mut reg) = vi.widget_registry.lock() {
                            reg.set_state_declarations(collected_states);
                        }
                }
                
                // 日志同时落「整窗」与「实际内容区（让位后）」两组尺寸（advice §65 建议 2）：
                // 只报整窗时，取证极易把「框架认为浮层按整窗居中」读成结论——本节就曾被这条读数带偏。
                let (dx, dy, aw, ah) = inset.unwrap_or((0.0, 0.0, width as f32, height as f32));
                tracing::debug!(
                    "View {} reloaded successfully with window {}x{} dpi {} (content {}x{} at {},{}) (cached: {})",
                    view_id, width, height, dpi, aw, ah, dx, dy, was_cached
                );
                return true;
            }
        }
        false
    }

    pub async fn build_widgets_for_view(view_id: ViewId, components: &[Component], layout_results: &[LayoutResult]) {
        Self::build_widgets_for_view_sync(view_id, components, layout_results);
    }

    pub fn set_view_window_size(view_id: ViewId, width: u32, height: u32) {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = view_registry.get_mut(view_id) {
            view_info.window_width = width;
            view_info.window_height = height;
            let mut reg = view_info.widget_registry.lock().unwrap();
            reg.set_window_size(width as f32, height as f32);
        }
    }

    pub fn set_view_dpi(view_id: ViewId, dpi: f32) {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = view_registry.get_mut(view_id) {
            view_info.dpi = dpi;
        }
    }

    pub fn set_view_window_size_and_dpi(view_id: ViewId, width: u32, height: u32, dpi: f32) {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = view_registry.get_mut(view_id) {
            view_info.window_width = width;
            view_info.window_height = height;
            view_info.dpi = dpi;
            let mut reg = view_info.widget_registry.lock().unwrap();
            reg.set_window_size(width as f32, height as f32);
        }
    }

    /// 把窗口新尺寸/DPI 写入**全局**视图注册表，并返回更新前的旧尺寸与组件模板。
    ///
    /// 必须经此路径写入全局：`get_view_registry()` 返回的是 `ViewRegistry` 的一次性
    /// 克隆（内部 `VIEW_REGISTRY.read().clone()`），对克隆里 `window_width/height/dpi`
    /// 的赋值会随克隆一起丢弃。若 resize 走克隆写入，紧随其后的
    /// `build_widgets_for_view_sync` 会从全局读到旧宽度，并再次
    /// `widget_registry.set_window_size(旧值)` 把正确值覆盖回去，表现为窗口最大化后
    /// 滚动条仍停在旧窗口右边缘（外挂位置与视口脱节）；同时旧的 size_changed 判定
    /// 永远拿全局旧值比较，还原窗口时会被误判为“尺寸未变”而完全不重建。
    pub fn update_view_window_size(view_id: ViewId, width: u32, height: u32, dpi: f32) -> Option<(u32, u32, Vec<Component>)> {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = view_registry.get_mut(view_id) {
            let old_width = view_info.window_width;
            let old_height = view_info.window_height;
            view_info.window_width = width;
            view_info.window_height = height;
            view_info.dpi = dpi;
            {
                let mut reg = view_info.widget_registry.lock().unwrap();
                reg.set_window_size(width as f32, height as f32);
            }
            Some((old_width, old_height, view_info.components.clone()))
        } else {
            None
        }
    }

    /// 取某视图 DSL 根 `Window` 声明的铺屏底色原文（补口）。
    ///
    /// 存在理由与三态口径见 [`crate::window::window::in_place_window_background`]：本函数只负责
    /// 「按 view_id 拿到那棵组件树」，判定口径全在那个纯函数里（故可单测）。调用点在
    /// `app::handle_ui_message` 的原地导航分支——那里复用同一个 OS 窗口换内容页，铺屏底色得跟着新页走。
    /// 未登记的视图（已销毁）同样返回 `None`，调用方保持窗口现值。
    pub fn view_window_background_color(view_id: ViewId) -> Option<String> {
        let components = VIEW_REGISTRY.read().unwrap().get(view_id).map(|v| v.components.clone())?;
        crate::window::window::in_place_window_background(&components)
    }

    /// 取某视图 DSL 根 `Window` 声明的跨窗模态意图 `(modal, owner)`。
    ///
    /// 与 [`Self::view_window_background_color`] 同族：本函数只负责「按 view_id 拿到那棵组件树」，
    /// 判定口径全在纯函数 [`crate::window::window::window_modal_decl`] 里（故可单测）。
    /// 读锁内就地算完、**不** clone 组件树；未登记的视图返 `(false, None)`。
    pub fn view_window_modal_decl(view_id: ViewId) -> (bool, Option<String>) {
        let registry = VIEW_REGISTRY.read().unwrap();
        match registry.get(view_id) {
            Some(v) => crate::window::window::window_modal_decl(&v.components),
            None => (false, None),
        }
    }

    // ===================== 常驻导航层 PersistentLayer / Rail =====================

    /// 登记常驻层规格（configure 阶段调用，仅记录 ui_name + dock，不构建）。
    ///
    /// ⚠ **默认叠加面是「所有窗口 × 所有界面」**（把这条写死在文档里，别再靠猜）：本登记
    /// 一旦完成，任何窗口的任何内容界面都会叠上这条常驻层、内容沿停靠轴内缩。要关掉只有四道口：
    /// - **运行期按页即时显隐**（唯一「调用即见效」的口）：[`Self::set_persistent_visible`]
    ///   （压过下面三层，按「窗 × 页」持久登记）；
    /// - **页面自述**（静态首选）：该内容的 `.ui` 根写 `persistent-layer: none`（等价 `dialog: true`），
    ///   解析时自动回报（[`crate::ui::parse_cache::parse_layout_cached`] ⇒
    ///   [`declare_dsl_retention`](crate::ui::persistent_layer::declare_dsl_retention)），无需持有 window_id；
    /// - **运行期整窗**：[`Self::set_persistent_retained_for_window`]（弹层窗 / 独立预览窗传 `false`）；
    /// - **运行期名单**：[`Self::retain_persistent_on`] / [`Self::exclude_persistent_on`]——**进程级**、
    ///   按内容界面的 `.ui` 名**逐字**匹配（与 `#[view]` 里的资源路径同源，不带 `.ui` 后缀），
    ///   名单里多一个少一个都不报错 ⇒ 对话框页一律优先用上面那条 DSL。
    pub fn set_persistent_layer_spec(ui_name: &str, dock: crate::ui::persistent_layer::Dock) {
        crate::ui::persistent_layer::set_spec(ui_name, dock);
    }

    /// 登记任意停靠锚（四边条带 Edge 或占用型角落 Corner）的常驻层规格（configure 阶段调用）。
    ///
    /// 多例：可多次调用登记多条常驻层，同名 `ui_name` 去重（仅更新其锚）。四边条带亦可经
    /// [`Self::set_persistent_layer_spec`]（内部包成 `LayerAnchor::Edge`）登记。
    ///
    /// 叠加默认面与四条关闭口同 [`Self::set_persistent_layer_spec`]（二者只差在锚的形态）。
    pub fn set_persistent_layer_anchor(ui_name: &str, anchor: crate::ui::persistent_layer::LayerAnchor) {
        crate::ui::persistent_layer::set_anchor(ui_name, anchor);
    }

    /// 全量重置常驻层：清空规格表并注销全部已构建实例（热重载/重装配入口）。
    ///
    /// 顺序关键：先摘空实例表（[`crate::ui::persistent_layer::take_built_ids`]）再逐个 `unregister_view`——
    /// `unregister_view` 内有 `is_persistent` 守卫会跳过常驻层，唯有先清空实例表使守卫放行，才能真正销毁这些 rail 视图。
    pub async fn clear_persistent_layers() {
        crate::ui::persistent_layer::clear_specs();
        crate::ui::persistent_layer::clear_rail_active_keys();
        for rail_id in crate::ui::persistent_layer::take_built_ids() {
            Self::unregister_view(rail_id).await;
        }
    }

    /// 随窗口回收实例，先摘表再注销，调用时不持窗口锁。
    pub async fn teardown_persistent_layers_for_window(window: u64) {
        for rail_id in crate::ui::persistent_layer::take_built_ids_for(window) {
            Self::unregister_view(rail_id).await;
        }
    }

    /// 某视图是否为常驻层（供导航/注销守卫：常驻层跨 navigate 不销毁）。
    pub fn is_persistent(view_id: ViewId) -> bool {
        crate::ui::persistent_layer::is_persistent(view_id)
    }

    /// 已构建的常驻层视图 id（首个，单例兼容点）。
    pub fn persistent_view_id() -> Option<ViewId> {
        crate::ui::persistent_layer::persistent_view_id()
    }

    /// 全部已构建常驻层的视图 id（多例）。
    pub fn persistent_view_ids() -> Vec<ViewId> {
        crate::ui::persistent_layer::persistent_view_ids()
    }

    /// 已登记/构建的常驻层停靠方位（首个四边条带，未登记/首条为角落则 None）。
    pub fn persistent_dock() -> Option<crate::ui::persistent_layer::Dock> {
        crate::ui::persistent_layer::persistent_dock()
            .or_else(|| crate::ui::persistent_layer::spec().and_then(|(_, a)| a.as_dock()))
    }

    /// 全部停靠锚：已构建实例优先，未构建时回退登记规格——供内容内缩与 rail 落位
    /// 在「构建前 / 构建后」两阶段都拿到一致的多锚集合，避免首帧与 resize 结果漂移。
    pub fn persistent_anchors() -> Vec<crate::ui::persistent_layer::LayerAnchor> {
        Self::persistent_anchors_in(None)
    }

    pub fn persistent_anchors_in(window: Option<u64>) -> Vec<crate::ui::persistent_layer::LayerAnchor> {
        let built: Vec<_> = crate::ui::persistent_layer::built_for(window).into_iter().map(|l| l.anchor).collect();
        if !built.is_empty() {
            return built;
        }
        crate::ui::persistent_layer::specs().into_iter().map(|(_, a)| a).collect()
    }

    pub fn owner_window_of_view(view_id: ViewId) -> Option<u64> {
        VIEW_REGISTRY.read().unwrap().get(view_id).and_then(|vi| vi.owner_window)
            .or_else(|| crate::ui::persistent_layer::window_of(view_id))
    }

    /// 取某视图的 ui_name（供常驻层按内容界面门控；视图未注册返回 `None`）。
    pub fn view_ui_name(view_id: crate::ui::widget_factory::ViewId) -> Option<String> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get(view_id).map(|v| v.get_ui_name().to_string())
    }

    /// 某内容视图是否应显示常驻层（按「**运行期按页显隐** ＞ **窗口级策略** ＞ **界面级 DSL 声明** ＞
    /// **进程级名单**」四层短路，见 [`is_retained_for`](crate::ui::persistent_layer::is_retained_for)；
    /// 最上层的运行期显隐由 [`Self::set_persistent_visible`] 写入）。
    ///
    /// `window`：该视图所在的 winit 运行期窗口 id。传 `Some(id)` 是首选（渲染/resize/事件派发
    /// 这些站点手上本就有）；传 `None` 时本函数做一次**非阻塞**反查当提示。
    ///
    /// 为何绝不在此调阻塞版 `Application::get_window_id_by_view_id``：
    /// 本函数的调用点里有正持着某个窗口锁的（如 `RenderRequest` 与导航首帧叠加在
    /// `window.lock()` 之内），阻塞版会反过来再锁同一窗口⇒ 同线程自死锁。故只用全程 `try_*`
    /// 的 `Application::try_window_id_of_view``：
    /// 拿不到锁就当作「未知窗口」⇒ 不看窗口级、改走界面级声明与进程级名单（只可能让门控变宽松，不会错乱画面）。
    ///
    /// 视图未注册（如初次建窗早期、headless 无 `ViewInfo`）时默认 `true`——保零回归，与引入本特性前一致。
    pub fn is_persistent_retained_for_view(window: Option<u64>, content_view_id: crate::ui::widget_factory::ViewId) -> bool {
        let window = window.or_else(|| Self::owner_window_of_view(content_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(content_view_id)));
        Self::view_ui_name(content_view_id)
            .map(|n| crate::ui::persistent_layer::is_retained_for(window, &n))
            .unwrap_or(true)
    }

    /// **门控版**停靠锚：内容界面不保留常驻层时返回空 Vec（→ 内容按整窗定位、不让位、铺满窗口），
    /// 否则等价 [`Self::persistent_anchors`]。供全部内容内缩重排站点使用，漏接一处即被增量重绘暴露白条。
    ///
    /// `window` 口径见 [`Self::is_persistent_retained_for_view`]；本返回值为空与「无常驻层」同义，
    /// 故调用方普遍拿它兼作「本窗该不该重排 rail」的判据（见 `handle_window_resize`）。
    pub fn persistent_anchors_for(window: Option<u64>, content_view_id: crate::ui::widget_factory::ViewId) -> Vec<crate::ui::persistent_layer::LayerAnchor> {
        if !Self::is_persistent_retained_for_view(window, content_view_id) {
            return Vec::new();
        }
        Self::persistent_anchors_in(window.or_else(|| Self::owner_window_of_view(content_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(content_view_id))))
    }

    /// **门控版**事件收件集：内容界面不保留常驻层时返回空（rail 不吃鼠标，与本界面不显示 rail 自洽），
    /// 否则转 [`crate::ui::persistent_layer::event_recipient_ids`]（剔除装饰穿透层）。
    pub fn event_recipient_ids_for(window: Option<u64>, content_view_id: crate::ui::widget_factory::ViewId) -> Vec<crate::ui::widget_factory::ViewId> {
        if !Self::is_persistent_retained_for_view(window, content_view_id) {
            return Vec::new();
        }
        crate::ui::persistent_layer::event_recipient_ids_for(window.or_else(|| Self::owner_window_of_view(content_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(content_view_id))))
    }

    /// **门控版**「拦截型覆盖层命中」查询：命中优先独占派发的入口，按「窗口 × 内容界面」先门控，
    /// 本窗不显示常驻层时恒返 `None`。
    ///
    /// 存在理由：`blocking_overlay_hit` 只持全局 rail 列表、按绝对坐标算命中。多窗下弹层窗
    /// （已关掉 rail）里落在那条 rail 矩形内的按下/悬停/滚轮/文件落点会被 rail 吞掉——表现为
    /// 「这个窗口左下角一小块点不动」。走本入口一举两得：门控 + 取尺寸（原先五处站点各自手写
    /// `view_window_size().and_then(blocking_overlay_hit)` 同构链）。
    pub fn blocking_overlay_hit_for(window: Option<u64>, content_view_id: Option<ViewId>, x: f32, y: f32) -> Option<ViewId> {
        let view_id = content_view_id?;
        if !Self::is_persistent_retained_for_view(window, view_id) {
            return None;
        }
        crate::ui::persistent_layer::blocking_overlay_hit_for(window.or_else(|| Self::owner_window_of_view(view_id)).or_else(|| crate::app::app::Application::try_window_id_of_view(view_id)), x, y)
    }

    /// 登记常驻层**白名单**保留策略（转 [`crate::ui::persistent_layer::set_retain_only`]，装配期调用）。
    ///
    /// 口径（写死）：**进程级**、按内容界面的 `.ui` 名**逐字**匹配（不带 `.ui` 后缀），
    /// 不区分窗口；某界面若自己在 DSL 里写了 `persistent-layer`，那份声明**压过**本名单。
    /// 进程级默认；要按窗口区分请用 [`Self::set_persistent_retained_for_window`]。
    pub fn retain_persistent_on(ui_names: &[&str]) {
        crate::ui::persistent_layer::set_retain_only(ui_names)
    }

    /// 登记常驻层**黑名单**保留策略（转 [`crate::ui::persistent_layer::set_retain_except`]，装配期调用）。
    ///
    /// 名单口径与优先级同 [`Self::retain_persistent_on`]（进程级、逐字匹配 `.ui` 名）；对话框类页面
    /// 请改在 `.ui` 里自写 `persistent-layer: none`，不要再往这里追加名字（漏一个即默默多一条顶栏）。
    pub fn exclude_persistent_on(ui_names: &[&str]) {
        crate::ui::persistent_layer::set_retain_except(ui_names)
    }

    /// 某界面在 DSL 里声明的常驻层开关（`None` = 未声明，走名单）。只读（诊断/单测）。
    pub fn dsl_persistent_retention(ui_name: &str) -> Option<bool> {
        crate::ui::persistent_layer::dsl_retention_of(ui_name)
    }

    /// 清除常驻层保留策略、恢复全部界面显示（转 [`crate::ui::persistent_layer::clear_retention`]）。
    ///
    /// 只动**进程级**默认策略，窗口级覆盖需逐个 [`Self::clear_persistent_retention_for_window`]。
    pub fn clear_persistent_retention() {
        crate::ui::persistent_layer::clear_retention()
    }

    /// **窗口级**白名单：`window` 里 rail 只在 `ui_names` 列出的内容界面显示。
    pub fn retain_persistent_on_window(window: u64, ui_names: &[&str]) {
        crate::ui::persistent_layer::set_retain_only_for_window(window, ui_names)
    }

    /// **窗口级**黑名单：`window` 里除 `ui_names` 外的内容界面都显示 rail。
    pub fn exclude_persistent_on_window(window: u64, ui_names: &[&str]) {
        crate::ui::persistent_layer::set_retain_except_for_window(window, ui_names)
    }

    /// **窗口级**总开关：本窗任意页面是否显示 rail（弹层窗/独立预览窗传 `false`）。
    pub fn set_persistent_retained_for_window(window: u64, retained: bool) {
        crate::ui::persistent_layer::set_retained_for_window(window, retained)
    }

    /// **运行期按页即时显隐**常驻层：在「`window` 窗 × 当前内容界面
    /// `content_view_id`」维度命令式地隐藏（`false`）/ 显示（`true`)常驻层，且**调用即见效**——
    /// 与登记制三门口的本质差别在于本函数改完门控后当场走一遍
    /// [`Self::relayout_persistent_layers`]（隐藏：内容内缩回收铺满整窗、跳过 rail 重排；
    /// 显示：内容内缩让位、rail 按条带落位），末尾照  口径对内容与 rail 各请求一次
    /// **全量渲染**清掉 rail「消失/搬家」后留在帧缓冲里的旧像素残影。
    ///
    /// 在 `#[callback]` 回调里 `await` 即可，回调收尾后框架自动的 `render_dirty_window` 会消费
    /// 该全量请求，**无需**业务再触发导航或 resize。典型「收起/展开侧边导航」按钮：
    /// ```ignore
    /// #[callback]
    /// async fn nav_toggle_rail(&mut self, _event: &Event) {
    /// let w = huiyu_gui_core::common::global_api::get_current_window_id();
    /// let shown = huiyu_gui_core::common::global_api::is_persistent_retained_for_view(w, self.view_id);
    /// huiyu_gui_core::common::global_api::set_persistent_visible(w, self.view_id, !shown).await;
    /// }
    /// ```
    ///
    /// 覆盖按**内容界面 `ui_name`** 登记（随窗、按页持久）：重新导航回该页保持收起态；四层短路序
    /// 「运行期显隐 ＞ 窗口级 ＞ DSL 声明 ＞ 进程级名单」见
    /// [`is_retained_for`](crate::ui::persistent_layer::is_retained_for)，摘除覆盖交还三层策略走
    /// [`clear_runtime_visible`](crate::ui::persistent_layer::clear_runtime_visible)（下一次重排生效）。
    ///
    /// `window` 传 `None` 时做一次**非阻塞**反查（口径同 [`Self::is_persistent_retained_for_view`]，
    /// 绝不取窗口锁）。返回值 = 门控覆盖是否已登记生效；实际生效的判定与目标值一致时**不**重复
    /// 整树重排（与「绑定重放值不变不标脏」同口径）。
    pub async fn set_persistent_visible(window: Option<u64>, content_view_id: ViewId, visible: bool) -> bool {
        let Some(ui_name) = Self::view_ui_name(content_view_id) else {
            tracing::warn!("set_persistent_visible: 视图 {} 未注册（解析不到 ui_name），显隐不生效", content_view_id);
            return false;
        };
        let Some(window) = window.or_else(|| Self::owner_window_of_view(content_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(content_view_id))) else {
            tracing::warn!("set_persistent_visible: 反查不到内容视图 {} 所在窗口，运行期显隐按窗登记，不生效", content_view_id);
            return false;
        };
        // 先比对当前生效判定再登记：值没翻就不做整树重排（幂等、零无谓重绘）。
        let changed = crate::ui::persistent_layer::is_retained_for(Some(window), &ui_name) != visible;
        crate::ui::persistent_layer::set_runtime_visible(window, &ui_name, visible);
        if !changed {
            return true;
        }
        let Some((win_w, win_h)) = Self::view_window_size(content_view_id) else {
            // 拿不到窗口尺寸（建窗早期/无头）：门控已就位，退化为登记制口径——下一次导航/resize 生效。
            tracing::warn!("set_persistent_visible: 窗口尺寸不可得，显隐将随下一次导航/resize 生效");
            return true;
        };
        // 即时闭环：内容内缩重排（回收/让位）+ rail 落位 + 全量渲染请求清残影，与把手拖拽落地同一条通路。
        Self::relayout_persistent_layers(Some(window), content_view_id, win_w as u32, win_h as u32).await;
        true
    }

    /// **数据驱动的常驻层显隐**：把内容 `.ui` 根声明的
    /// `rail-visible: {{表达式}}` 按**当前模型**求值一次；值翻转则落成运行期显隐覆盖
    /// （写 [`set_runtime_visible`](crate::ui::persistent_layer::set_runtime_visible)）并回报 `true`。
    ///
    /// 与 [`Self::set_persistent_visible`]（命令式）的关系：两者写**同一张表**、共用同一套
    /// 「重排 + 全量重绘」落地通路，区别只在值从哪来——那里来自业务传参，这里来自 DSL 声明 +
    /// 模型当前值。因此「绑定驱动」与「回调里手动收起」可以并存（最后写者胜；绑定值没翻时不抢控制权）。
    ///
    /// ⚠ 本函数**只登记门控、不重排不重绘**，这是必需的分工而不是偷懒：它的主接线点在
    /// [`Self::build_view_content_with_persistent_inset`] 内部，那里紧接着就用门控后的锚做
    /// 「内缩 + 重建」；若此处自己再走一遍 的重排，一次导航会被放大成两遍整树重建，
    /// 且两条通路互相递归。要「求值 + 落地」一步到位请用 [`Self::sync_rail_visible_binding`]。
    ///
    /// 早退面（未用本特性时逐字回到改造前的成本剖面）：进程内没声明过任何 `rail-visible`
    /// ⇒ 一次原子读即返回；该页没写 / 视图未注册 / 反查不到窗口 / 视图锁被回调持着 ⇒ 同样不动门控。
    /// 求值失败（表达式语法错、字段既非标量也不在集合名单）⇒ **不动门控**，沿用
    ///  的属性级冻结口径，绝不下发半旧值把 rail 无故收掉或凭空放出。
    pub(crate) async fn apply_rail_visible_expr(window: Option<u64>, content_view_id: ViewId) -> bool {
        if !crate::ui::persistent_layer::has_rail_binding() {
            return false;
        }
        // 一次短读锁同时取「查声明用的 ui_name」与「求值用的 view_ref」，锁内不做求值。
        let (ui_name, view_ref) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            match registry.get(content_view_id) {
                Some(vi) => (vi.get_ui_name().to_string(), vi.view_ref.clone()),
                None => return false,
            }
        };
        let Some(expr) = crate::ui::persistent_layer::rail_visible_expr_of(&ui_name) else {
            return false;
        };
        // 覆盖按「窗 × 页」登记，拿不到窗口就无从登记（非阻塞反查，口径同 [`Self::set_persistent_visible`]）。
        let Some(window) = window.or_else(|| Self::owner_window_of_view(content_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(content_view_id))) else {
            return false;
        };
        let Some(view_ref) = view_ref else { return false };
        // 视图锁只包住求值：随后的重排链路会 `try_lock` 同一 view_ref，我方同时持有会让它的
        // 回注阶段被跳过（同一条口径）。拿不到锁 ⇒ 本轮让路，由下一次重排/回调收尾补回。
        let Some(view) = Self::lock_for_resync(&view_ref) else {
            return false;
        };
        let resolved = Self::eval_rail_visible_expr(&**view, &expr);
        drop(view);
        let Some(text) = resolved else { return false };
        let want = huiyu_gui_ui::tree::interp::truth_of_text(&text);
        // 边沿检测放在写表之前（判据与 [`Self::set_persistent_visible`] 一致）：值没翻就不让
        // 调用方去做整树重排——接线点每轮回调都会跑，否则等于给每次点击加一次全量重建。
        if crate::ui::persistent_layer::is_retained_for(Some(window), &ui_name) == want {
            return false;
        }
        crate::ui::persistent_layer::set_runtime_visible(window, &ui_name, want);
        true
    }

    /// `rail-visible` 表达式的求值口：求值子器与 [`Self::eval_binding_expr`] 同源（`interp::render_template`），
    /// 但**故意比它严一档**（见下面两处 ⚠），因为这个出口的文本不是拿去显示、而是拿去折成布尔：
    /// 空串 ⇒ 「假」⇒ 常驻层凭空收起，静默错值从"显示不出"升级成"界面自己少了一条导航"。
    ///
    /// ① **集合字段回退**：先按标量取值，取不到再按行数取（见 [`View::collection_row_count`]）。
    /// 于是 `{{has_data}}`（bool 字段）、`{{rows}}`（行 Vec 有无）、`{{rows > 0}}`（显式比较）
    /// 三种写法共用同一个出口——`get_field` 对 `Vec<T>` 恒回 `None`，没有这条回退，
    /// 点名的「table_items 驱动 visible」就根本取不到值。
    /// ② **字段可达性前置校验**：绑定重放沿用历史口径「纯字段缺值**不算失败**（`Ok("")` 且无诊断）」
    /// ⇒ 属性级下发时空串只是显示为空。本出口把这一档判为**失败**（`None` ⇒ 冻结门控）：
    /// 字段名写错时宁可停在上一轮的显隐态，也不要按空串把 rail 收掉。诊断按  进程级去重。
    ///
    /// 真值判据取自 `interp::truth_of_text`（与表达式内 `truth` 同源），其中「可转数 ⇒ 按数值」
    /// 这一档正是让行数 `"0"` 判假的依据；若漏掉它，空表会因「非空文本 ⇒ 真」而凭空显示一条常驻层。
    fn eval_rail_visible_expr(view: &dyn View, expr: &str) -> Option<String> {
        let get = |name: &str| -> Option<String> {
            view.get_field(name).or_else(|| view.collection_row_count(name).map(|n| n.to_string()))
        };
        // 入表原文一律带 `{{}}`（见 `WindowConfig::rail_visible`）；这条裸字段名分支只为让本函数
        // 与 `eval_binding_expr` 形态同构、并便于单测/诊断直接喂表达式文本。缺字段同样落 `None`
        // （`get` 直接回 `None`），与下面的可达性校验口径一致。
        if !expr.contains("{{") {
            return get(expr);
        }
        let mut names: Vec<String> = Vec::new();
        huiyu_gui_ui::tree::interp::fields_of_binding(expr, &mut names);
        if let Some(missing) = names.iter().find(|n| get(n.as_str()).is_none()) {
            let diag = huiyu_gui_ui::tree::interp::Diag {
                message: format!(
                    "字段 `{missing}` 既不可读为标量字段、也不在集合字段名单内，rail-visible 保持上一轮显隐态"
                ),
                offset: 0,
            };
            huiyu_gui_ui::tree::interp::warn_diag_once(expr, &diag);
            return None;
        }
        let (out, diag) = huiyu_gui_ui::tree::interp::render_template(expr, &get);
        if let Some(d) = diag {
            huiyu_gui_ui::tree::interp::warn_diag_once(expr, &d);
            return None;
        }
        Some(out)
    }

    /// 求值 + **当场落地**：值翻转即走 的「重排 + 全量重绘」。
    ///
    /// 供**本身不经过重排**的接线点调用（回调收尾：模型行数据在本轮被改过，而没人会再触发导航）。
    /// [`Self::build_view_content_with_persistent_inset`] 里**不**用本函数——那条路径自己就在重排，
    /// 再套一层会把一次导航放大成两遍整树重建（那里改用只登记门控的 [`Self::apply_rail_visible_expr`]）。
    pub(crate) async fn sync_rail_visible_binding(window: Option<u64>, content_view_id: ViewId) {
        if !Self::apply_rail_visible_expr(window, content_view_id).await {
            return;
        }
        let Some((win_w, win_h)) = Self::view_window_size(content_view_id) else {
            // 尺寸不可得（建窗早期/无头）：门控已就位，随下一次导航/resize 生效（同  口径）。
            return;
        };
        let window = window.or_else(|| Self::owner_window_of_view(content_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(content_view_id)));
        Self::relayout_persistent_layers(window, content_view_id, win_w as u32, win_h as u32).await;
    }

    /// 让全部常驻层视图各请求一次**全量渲染**（口径同 [`Self::relayout_persistent_layers`] 末尾：
    /// rail「消失/搬家」后旧像素仍留在帧缓冲里，增量帧只重绘脏控件、清不掉空壳）。。
    fn request_persistent_full_render(window: Option<u64>) {
        for id in crate::ui::persistent_layer::built_for(window).into_iter().map(|l| l.view_id) {
            if let Some(reg) = Self::get_widget_registry_sync(id)
                && let Ok(mut registry) = reg.lock() {
                    registry.request_full_render();
                }
        }
    }

    /// 摘除某窗的**窗口级**策略，使其回落进程级默认策略。
    pub fn clear_persistent_retention_for_window(window: u64) {
        crate::ui::persistent_layer::clear_retention_for_window(window)
    }

    /// 清空**全部**窗口的窗口级策略（热重载/重装配重置，转
    /// [`crate::ui::persistent_layer::clear_all_window_retention`]）。
    pub fn clear_all_persistent_retention_for_windows() {
        crate::ui::persistent_layer::clear_all_window_retention()
    }

    /// 首次有真实窗口尺寸时构建 RailView；已建则幂等早退。
    ///
    /// 由 app.rs 的导航/渲染/resize 公共入口按当前窗口尺寸惰性触发。常驻层按其条带矩形
    /// 定位（Left 停靠即 (0,0,dock_w,win_h)），内容层另行内缩，两层矩形在 x 方向不相交。
    ///
    ///  多例化：遍历全部已登记规格，逐条构建「尚未构建」的常驻层（按 `ui_name` 判重），
    /// 单条旧用例仍只登记一条 → 行为与改造前完全一致（零回归）。
    /// rail 落位经 `resolved_rail_rect`（多带并存时水平带让出角落，各 rail 互不相交）。
    ///
    /// **窗口级门控（A 档）**：`window` + `content_view_id` 表明「本次是**哪个窗口的哪个界面**在触发
    /// 构建」。该窗口不显示常驻层时**整函数早退**——rail 视图按 `ui_name` 全局去重、是进程单例，
    /// 若让一个不带 rail 的窗口（弹层窗/独立编辑窗）先跑进来，它会用**自己的尺寸**把这条 rail 的
    /// 几何烘死，带 rail 的窗口随后只能拿到这块错位尺寸。
    ///
    /// 两者取 `None`（无从判定所在窗口/内容界面）时不设门，行为与引入本门控前逐字节一致（零回归）。
    pub async fn ensure_persistent_layer(window: Option<u64>, content_view_id: Option<ViewId>, win_w: u32, win_h: u32) {
        if win_w == 0 || win_h == 0 {
            return;
        }
        // 显示门控：本窗此刻显示的界面不保留常驻层 ⇒ 不参与 rail 构建/几何烘焙。
        if let Some(view_id) = content_view_id
            && !Self::is_persistent_retained_for_view(window, view_id) {
                return;
            }
        let window = window.or_else(|| content_view_id.and_then(Self::owner_window_of_view)).or_else(|| content_view_id.and_then(crate::app::app::Application::try_window_id_of_view));
        let specs = crate::ui::persistent_layer::specs();
        if specs.is_empty() {
            return;
        }
        // 全部停靠锚（决定各 rail 让角/内移后的实际矩形）：以登记规格为准，构建前后集合一致。
        let all_anchors: Vec<crate::ui::persistent_layer::LayerAnchor> = specs.iter().map(|(_, a)| *a).collect();
        // 已构建的 ui_name 集合：命中即跳过，保证幂等（跨多次 ensure 不重复建）。
        let built: Vec<String> = crate::ui::persistent_layer::built_for(Some(window.unwrap_or(0)))
            .into_iter()
            .map(|l| l.ui_name)
            .collect();
        for (ui_name, anchor) in specs {
            if built.contains(&ui_name) {
                continue;
            }
            let Some(view) = Self::create_view(&ui_name) else {
                tracing::warn!("ensure_persistent_layer: 未找到常驻层视图工厂 '{}'", ui_name);
                continue;
            };
            let ui_content = view.get_ui_content();
            let (components, _) = crate::ui::parse_cache::parse_layout_cached(&ui_name, ui_content);
            // 常驻层按「让角/内移后」的矩形尺寸定位，再平移到该矩形原点（多锚并存时原点/宽高随邻锚变化）。
            let (rx, ry, rw, rh) =
                crate::ui::persistent_layer::resolved_rect(&anchor, &all_anchors, win_w as f32, win_h as f32);
            let mut layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, rw.max(1.0) as u32, rh.max(1.0) as u32);
            crate::ui::persistent_layer::place_rail_layouts_at(&mut layouts, rx, ry);
            let rail_id = Self::register_view_with_box(
                "persistent_rail".to_string(),
                ui_name.clone(),
                view,
                components,
                layouts,
            )
            .await;
            crate::ui::persistent_layer::set_built(crate::ui::persistent_layer::PersistentLayer {
                view_id: rail_id,
                window: window.unwrap_or(0),
                win_w: win_w as f32,
                win_h: win_h as f32,
                ui_name,
                anchor,
            });
            // on_create 已在 register_view_with_box 内运行并按登录身份写好 Rail 的显隐字段；上面那次
            // locate_with_size 用的是解析前的组件树（全显），且 apply_layout_bindings 对 Rail 早退。故此处
            // 补一次“按模型解析布局绑定 → 依条带矩形重排 → 重建”，让隐藏项在建件后即回流让位（无绑定立即
            // 返回、不产生额外重排，零回归）。
            if let Some(mut rail_components) = Self::get_view_components(rail_id)
                && Self::resolve_layout_bindings_for_rebuild(rail_id, &mut rail_components) {
                    let mut rail_layouts = huiyu_gui_ui::tree::locate::locate_with_size(
                        &rail_components, rw.max(1.0) as u32, rh.max(1.0) as u32
                    );
                    crate::ui::persistent_layer::place_rail_layouts_at(&mut rail_layouts, rx, ry);
                    Self::build_widgets_for_view_sync(rail_id, &rail_components, &rail_layouts);
                }
            tracing::debug!("ensure_persistent_layer: 已构建常驻层 (id={}, anchor={:?})", rail_id, anchor);
        }
    }

    /// 按真实窗口尺寸构建某视图的内容布局，并自动让位已登记的常驻层（与 resize/navigate 路径同一内缩口径）。
    ///
    /// 存在理由：平台 backend 初次建窗时，若直接用 `locate` 让内容铺满整窗、不做常驻层内缩，起始视图内容
    /// 会从停靠侧（如左侧 48px）的 `x=0` 起画。全量帧因常驻层叠绘在其上尚看不出，但一旦某内容控件（如 List）
    /// 因悬停/滚动触发**增量重绘**——只重画自身、不重画常驻层——其不透明底色便会盖住常驻条，表现为
    /// 「List 覆盖常驻条」。且紧随其后的首个 `Resized` 事件逻辑尺寸与建窗时相同 → `size_changed` 为假 →
    /// resize 路径的内缩重建被跳过，偏差被永久固化。本函数先惰性构建常驻层、再按合成可用区定位内容并平移
    /// 让位，保证内容矩形与常驻条带严格不相交。无常驻层时退化为普通 `locate_with_size`（零回归）。
    ///
    /// `window` 为该内容视图所在窗口 id（口径见 [`Self::is_persistent_retained_for_view`]），
    /// 它同时决定是否让位、以及是否允许顺带构建/烘焙 rail 几何。
    pub async fn build_view_content_with_persistent_inset(window: Option<u64>, view_id: ViewId, win_w: u32, win_h: u32) {
        if let Some(window) = window
            && let Some(vi) = VIEW_REGISTRY.write().unwrap().get_mut(view_id) { vi.owner_window = Some(window); }

        // 数据驱动的常驻层显隐——本函数是「建窗 / 导航 / resize」三条
        // 入口的公共收口，故首次观测与「.ui 改了声明」后的重挂都挂在这里（另一条接线点是回调收尾，
        // 见 `callback_pump::run_round`；那里改用一步到位的 `sync_rail_visible_binding`）。
        // 只登记门控、不在此重排：下面的 `ensure_persistent_layer` 与 `persistent_anchors_for`
        // 读到的已是新值，翻转后的这一次内缩/让位本身就是 的落地通路。
        let rail_flipped = Self::apply_rail_visible_expr(window, view_id).await;
        Self::ensure_persistent_layer(window, Some(view_id), win_w, win_h).await;
        // Loader 装载判定必须在**取树之前**跑完——同步回落那一条会就地改组件树
        // （把片段挂进 Loader 的 children），晚一步取到的就是没挂的树，这块界面要空一帧。
        // `rebuild: false`：下面紧接着就按 anchors 内缩 locate + 重建，那已经是 的落地通路；
        // 这里若自己再重建一遍，一次导航会被放大成两遍整树重建（口径同上面 `apply_rail_visible_expr`
        // 「只登记门控、不重排」）。异步那条路只登记在途，等 `UiMessage::LoaderLoaded` 回投。
        Self::sync_loaders(view_id, false).await;
        let Some(mut components) = Self::get_view_components(view_id) else {
            return;
        };
        // 本收口此前直接拿原始树定位：`hidden: {{表达式}}` 未解析 ⇒ `is_hidden_component` 判不出
        // 隐藏 ⇒ 首帧互斥分支同显（现场读数：`: view=N 整树重建后仍有 N/N 条布局绑定未解析`
        // 告警），要等首个回调收尾的 `apply_layout_bindings` 二次整树重建才纠正——一次错帧 +
        // 一次重复重建。与 navigate（app::handle_inner_event）与 resize（handle_window_resize）
        // 同口径：locate 前用同一张 layout_bindings 把布局绑定按当前模型烘回具体值，
        // 隐藏件即在几何阶段被截断为零尺寸（resolve 内部已同步 applied_layout 缓存，
        // 紧随的回调收尾重放不会再把刚重建完的树重复重建）。
        Self::resolve_layout_bindings_for_rebuild(view_id, &mut components);
        // 门控版锚：该窗口 + 该界面不保留常驻层时为空 → 内容铺满整窗、不让位（零回归时为空同普通 locate）。
        let (layouts, _inset) = Self::locate_content_with_persistent_inset(window, view_id, &components, win_w, win_h, None);
        let anchors = Self::persistent_anchors_for(window, view_id);
        Self::build_widgets_for_view_sync(view_id, &components, &layouts);
        // 显隐刚翻转、且此刻 rail 应显示：rail 视图自身也要各请一次全量渲染，清掉内容搬家后
        // 留在帧缓冲里的旧像素（口径同 [`Self::relayout_persistent_layers`] 末尾）。判 `!anchors.is_empty()`
        // 而非 `rail_flipped` 单条件：翻转为「隐藏」时 rail 已不参与叠绘，内容的全量帧会盖住那条带，
        // 此时去动 rail 注册表只会凭空多一帧。
        if rail_flipped && !anchors.is_empty() {
            Self::request_persistent_full_render(window);
        }
    }

    /// **整页定位的唯一出口**：按「常驻层让位后的可用区」定位一份完整内容树。
    ///
    /// 建窗 / 导航 / resize / 最大化 / resumed 本就经 [`Self::build_view_content_with_persistent_inset`]
    /// 收口，而热重载（`reload_view` / `reload_view_sync`）此前各自调 `locate_with_window_config_and_dpi`
    /// （按**整窗**）——于是热重载一次整页上移 `inset`、页内 `position: center` 浮层偏 `inset/2`，
    /// 与正常路径静默不一致（advice §65）。本函数把「取门控锚 → `content_area` →
    /// `locate_with_size(aw, ah)` → `inset_layouts_multi`」四步收成一处，所有整页定位入口都改走它，
    /// 避免再出现「某条路径忘了让位」这类只在特定时序下暴露的偏差。
    ///
    /// 返回 `(layouts, Some((dx, dy, aw, ah)))`；无常驻层（或该界面不保留）时返回整窗定位 + `None`。
    /// `dpi: None` 走 `locate_with_size`（与建窗路径既有口径一致），`Some(dpi)` 走带 DPI 折算式，
    /// 供热重载这类原本就带 `dpi` 的入口使用。
    pub fn locate_content_with_persistent_inset(
        window: Option<u64>,
        view_id: ViewId,
        components: &[Component],
        win_w: u32,
        win_h: u32,
        dpi: Option<f32>,
    ) -> LocateContentResult {
        let anchors = Self::persistent_anchors_for(window, view_id);
        Self::locate_content_with_anchors(&anchors, components, win_w, win_h, dpi)
    }

    /// [`Self::locate_content_with_persistent_inset`] 的纯计算内核：锚从参数进，不读全局。
    ///
    /// 拆出来是为了可测——门禁用例直接喂 `Dock::Top(50)` 的锚，不必往全局注册常驻层
    /// （那会连带污染同进程其他「无常驻层」用例）。
    pub fn locate_content_with_anchors(
        anchors: &[crate::ui::persistent_layer::LayerAnchor],
        components: &[Component],
        win_w: u32,
        win_h: u32,
        dpi: Option<f32>,
    ) -> LocateContentResult {
        let locate = |w: u32, h: u32| match dpi {
            Some(d) => {
                huiyu_gui_ui::tree::locate::locate_with_window_config_and_dpi(components, w, h, d).layouts
            }
            None => huiyu_gui_ui::tree::locate::locate_with_size(components, w, h),
        };
        if anchors.is_empty() {
            return (locate(win_w, win_h), None);
        }
        let (dx, dy, aw, ah) =
            crate::ui::persistent_layer::content_area(anchors, win_w as f32, win_h as f32);
        let mut layouts = locate(aw.max(1.0) as u32, ah.max(1.0) as u32);
        crate::ui::persistent_layer::inset_layouts_multi(&mut layouts, (dx, dy));
        // 常驻顶栏让位后，按「内容区」居中的浮层会整体下移 dy/2，视觉上偏离窗口中心。
        // 对纵向居中的浮层补偿 -dy/2，使其按**整窗**居中；贴边 / custom / 显式 x/y 不动。
        if dy > 0.0 {
            Self::center_floating_in_full_window(components, &mut layouts, dy);
        }
        (layouts, Some((dx, dy, aw, ah)))
    }

    /// 把纵向居中的浮层从「内容区居中」校正为「整窗居中」（补偿常驻顶栏让位 dy/2）。
    ///
    /// 内容区顶端为 `dy`、高 `H - dy`，故 `position: center` 落在
    /// `dy + (H - dy - h)/2 = (H - h)/2 + dy/2`；减去 `dy/2` 即整窗居中。
    /// 面板过高时钳到 `dy`，保证不盖住常驻顶栏。默认无 `position` 的
    /// `Dialog`/`Popup`/`FileDialog`/`MessageBox`/`ProgressDialog`/`AnimalDialog`
    /// 与 `locate.rs` 的缺省居中名单保持一致。
    fn center_floating_in_full_window(
        components: &[Component],
        layouts: &mut [LayoutResult],
        top_inset: f32,
    ) {
        for (c, l) in components.iter().zip(layouts.iter_mut()) {
            if huiyu_gui_ui::tree::locate::is_floating_component(&c.tag) {
                let pos = match c.attributes.get("position") {
                    Some(AttrValue::String(s)) => Some(s.to_lowercase().replace('_', "-")),
                    _ => None,
                };
                let y_centered = match pos.as_deref() {
                    Some("custom") | Some("manual") => false,
                    Some(p) => matches!(
                        p,
                        "center" | "left" | "center-left" | "right" | "center-right"
                    ),
                    None => {
                        let has_xy = c.attributes.contains_key("x")
                            || c.attributes.contains_key("y");
                        !has_xy && c.tag.as_str() != "SpeedDial"
                    }
                };
                if y_centered {
                    l.y = (l.y - top_inset / 2.0).max(top_inset);
                }
            }
            Self::center_floating_in_full_window(&c.children, &mut l.children, top_inset);
        }
    }

    /// 运行期写布局属性并**立即重排**（advice §67 建议 1 的运行期闭环）。
    ///
    /// 布局属性（`weight` / `space` / `padding` / `padding-*`）只在构建期 `Component` 树上被
    /// `locate` 读取；组件实例里的镜像字段（`Layout::weight` 等）不会自己重排——实例没有父容器
    /// 指针，整树重建又按 DSL 复位。故本函数闭环三步：
    /// ① 把新值**写回该视图的 `Component` 树**（与 DSL 同键同类型，保证下次 `locate` 读到）；
    /// ② 按当前窗口尺寸 + 常驻层让位重跑 `locate`（走 [`Self::locate_content_with_persistent_inset`]）；
    /// ③ 整树重建（运行期态按既有机制回注）并请求全量帧。
    ///
    /// 返回 `false`：视图不存在 / 非布局属性 / 找不到该 id 的节点 / 值解析失败——三种情况都不动树。
    pub async fn apply_layout_attr(view_id: ViewId, widget_id: u64, attr: &str, value: &str) -> bool {
        // 只接布局族：其它属性的运行期写入走各组件自己的 `set_attr`，本入口不越权。
        if !matches!(
            attr,
            "weight" | "space" | "padding" | "padding-left" | "padding-top" | "padding-right" | "padding-bottom"
                // Layout 方向切换：写回 Component 树后整树重建，locate::flow_is_vertical 下一帧读新值。
                | "direction"
        ) {
            return false;
        }
        let Some(new_value) = Self::layout_attr_value(attr, value) else {
            // 解析失败不写树：写个空值会把布局改坏且毫无反馈（advice §67 的「静默」教训）。
            tracing::warn!("apply_layout_attr: cannot parse `{}` value `{}` for widget {}", attr, value, widget_id);
            return false;
        };
        let (hit, w, h) = {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            match registry.get_mut(view_id) {
                Some(vi) => {
                    let hit = Self::write_attr_into_components(&mut vi.components, widget_id, attr, new_value);
                    (hit, vi.window_width, vi.window_height)
                }
                None => (false, 0, 0),
            }
        };
        if !hit {
            return false;
        }
        let window = crate::app::app::Application::try_window_id_of_view(view_id);
        Self::build_view_content_with_persistent_inset(window, view_id, w, h).await;
        tracing::debug!(
            "layout attr `{}` = `{}` applied to widget {} in view {} ⇒ relayout {}x{}",
            attr, value, widget_id, view_id, w, h
        );
        true
    }

    /// 按 DSL `id` 切换 Layout 方向：先取 widget_id（立刻释放注册表锁），反查所属 view，
    /// 再交给 [`Self::apply_layout_attr`] 走完整闭环（写回树 → 让位重排 → 整树重建）。
    ///
    /// 与 `set_label_text` 的「widget 实例级 set_attr」不同：direction 是**布局属性**，
    /// 只改实例字段不会被 locate 读到，必须回写 Component 树并重排。
    pub async fn set_layout_direction(id: &str, direction: &str) -> bool {
        if id.is_empty() {
            return false;
        }
        let widget_id = {
            let mut found = None;
            for reg in Self::snapshot_widget_registries() {
                if let Ok(r) = reg.lock()
                    && let Some((wid, _)) = r.resolve_dsl_id(id) {
                        found = Some(wid);
                        break;
                    }
            }
            if let Some(wid) = found { wid } else {
                Self::warn_id_miss::<crate::component::widget::layout::Layout>("任一视图", id);
                return false;
            }
        };
        let Some(view_id) = Self::find_view_id_for_widget(widget_id) else {
            return false;
        };
        Self::apply_layout_attr(view_id, widget_id, "direction", direction).await
    }

    /// 把布局属性的字符串值折成 `Component` 树上的 `AttrValue`（与 DSL 解析出的类型一致）。
    ///
    /// 类型必须对齐读端：`weight` 读 `AttrValue::Weight(i32)`；`padding` 简写读
    /// `AttrValue::Values(..)`（`expand_box_shorthand` 只认这个变体）；`space` 与
    /// `padding-*` 读 `get_attr_as_float`（`Number(_, Some("px"))` 通吃）。
    fn layout_attr_value(attr: &str, value: &str) -> Option<AttrValue> {
        match attr {
            "weight" => crate::ui::attr_parse::parse_f32(value)
                .map(|v| AttrValue::Weight(v.max(0.0).round() as i32)),
            // direction 是枚举而非数值：经共享 Direction 归一化后存规范 String，
            // 与 locate::flow_direction / 工厂臂 create_widget_inner 用同一份词表（vertical|horizontal + v|h）。
            "direction" => {
                let key = huiyu_gui_ui::tree::attr_enum::normalize_keyword(value);
                Direction::from_keyword(&key).map(|d| AttrValue::String(d.as_str().to_string()))
            }
            "padding" => {
                let vals: Vec<AttrValue> = value
                    .split_whitespace()
                    .map(|s| {
                        crate::ui::attr_parse::parse_f32(s)
                            .map(|v| AttrValue::Number(v, Some("px".to_string())))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if vals.is_empty() || vals.len() > 4 {
                    None
                } else {
                    Some(AttrValue::Values(vals))
                }
            }
            _ => crate::ui::attr_parse::parse_f32(value)
                .map(|v| AttrValue::Number(v, Some("px".to_string()))),
        }
    }

    /// 在 `Component` 树中按 `id` 写一个属性（深度优先，命中即返回）。
    fn write_attr_into_components(
        components: &mut [Component],
        id: u64,
        attr: &str,
        value: AttrValue,
    ) -> bool {
        for c in components.iter_mut() {
            if c.id == id {
                c.attributes.insert(attr.to_string(), value);
                return true;
            }
            if Self::write_attr_into_components(&mut c.children, id, attr, value.clone()) {
                return true;
            }
        }
        false
    }

    ///  停靠变更后按当前窗口尺寸重排「内容 + 全部常驻层」（把手改锚/改厚度后的落地入口）。
    ///
    /// 与 `App::handle_window_resize` 的 `size_changed` 分支同源（那段是内联代码），差异仅在于：
    /// 窗口尺寸未变、而停靠锚已被 [`crate::ui::persistent_layer::re_anchor`]/
    /// [`crate::ui::persistent_layer::set_strip`] 改过——内容内缩可用区与各 rail 落位矩形随之变化，
    /// 故两层都要重新 locate + 整树重建（重建会按既有机制回注选中/滚动/数据等运行期态）。
    /// 末尾显式请求一次全量渲染：控件“搬家”后旧位置像素仍留在帧缓冲里，增量帧只重绘脏控件、
    /// 清不掉空壳，表现为“侧边栏拖个位置留个残影”。
    ///
    /// `window`：发起重排的窗口。门控关掉时（本窗不显示 rail）只重排内容、**不进 rail 重排循环**——
    /// 否则会对不属于当前窗口的 rail 发起无效重排。
    pub async fn relayout_persistent_layers(window: Option<u64>, view_id: ViewId, win_w: u32, win_h: u32) {
        if win_w == 0 || win_h == 0 {
            return;
        }
        // 内容层：按新的合成内缩重算可用区并平移让位（无常驻层时退化为普通 locate）。
        Self::build_view_content_with_persistent_inset(window, view_id, win_w, win_h).await;
        // 按窗门控：空锚与「本窗无常驻层 / 该界面不保留」同义，此时跳过整条 rail 重排循环。
        let show_rail = !Self::persistent_anchors_for(window, view_id).is_empty();
        // 常驻层：逐条按 resolved_rect 落位（水平带让角、角落块内移，各 rail 与内容严格不相交）。
        let window = window.or_else(|| Self::owner_window_of_view(view_id)).or_else(|| crate::app::app::Application::try_window_id_of_view(view_id));
        crate::ui::persistent_layer::update_window_size(window.unwrap_or(0), win_w as f32, win_h as f32);
        let anchors = crate::ui::persistent_layer::anchors_for(window);
        if show_rail {
            for layer in crate::ui::persistent_layer::built_for(window) {
                if let Some(mut rail_components) = Self::get_view_components(layer.view_id) {
                    // 与 ensure 建件后补重排同一出口：先按模型当前字段解析 Rail 的 hidden 等布局绑定，令
                    // 隐藏件在 locate 阶段即被截断为零尺寸、随条带回流（resize 不解析会把未解析表达式判成
                    // “不隐藏”，角色不该出现的菜单又被摆回）。
                    Self::resolve_layout_bindings_for_rebuild(layer.view_id, &mut rail_components);
                    let (rx, ry, rw, rh) =
                        crate::ui::persistent_layer::resolved_rect(&layer.anchor, &anchors, win_w as f32, win_h as f32);
                    let mut rail_layouts = huiyu_gui_ui::tree::locate::locate_with_size(
                        &rail_components, rw.max(1.0) as u32, rh.max(1.0) as u32
                    );
                    crate::ui::persistent_layer::place_rail_layouts_at(&mut rail_layouts, rx, ry);
                    Self::build_widgets_for_view_sync(layer.view_id, &rail_components, &rail_layouts);
                }
            }
        }
        // 与 resize 同源：先让视图按新尺寸重绘自渲染画布，再请全量帧（随后由调用方触发渲染）。
        Self::on_dirty_update(view_id).await;
        let rail_ids = if show_rail {
            crate::ui::persistent_layer::built_for(window).into_iter().map(|l| l.view_id).collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        for id in std::iter::once(view_id).chain(rail_ids) {
            if let Some(reg) = Self::get_widget_registry_sync(id)
                && let Ok(mut registry) = reg.lock() {
                    registry.request_full_render();
                }
        }
    }

    /// 同步常驻层高亮：把「当前内容视图 ui_name」映射为 rail 上应 active 的按钮（选组 "nav"）。
    /// 标脏由后续整帧渲染消费（导航/首帧走全量叠加常驻层）。
    ///
    ///  多例 + D3 独立高亮：遍历全部已构建常驻层，但**仅对真正拥有该 `active-value` 的 rail**
    /// 施加高亮（[`WidgetRegistry::has_active_key`] 成员资格守卫）。因 `set_active_by_key` 会把整条
    /// rail 的同组按钮按「是否等于 key」整体设值，若不守卫而施加到不含该 key 的 rail 上，会清空其当前
    /// 高亮——即「第二条 rail 被第一条的导航污染」。守卫后：导航型 rail 各自独立、装饰/工具型 rail 不受打扰；
    /// designer 单 rail 时该 rail 必含当前 key，守卫恒真 → 行为与改造前完全一致（零回归）。
    pub fn sync_persistent_active(ui_name: &str) {
        Self::sync_persistent_active_in(crate::app::app::Application::get_current_window_id(), ui_name);
    }

    fn sync_persistent_active_in(window: Option<u64>, ui_name: &str) {
        let Some(key) = crate::ui::persistent_layer::rail_active_key(ui_name) else { return };
        for rail_id in crate::ui::persistent_layer::built_for(window).into_iter().map(|l| l.view_id) {
            if let Some(reg) = Self::get_widget_registry_sync(rail_id) {
                let mut r = reg.lock().unwrap();
                // 仅当这条 rail 拥有该高亮项才施加，避免清空其它 rail 的当前选项。
                if r.has_active_key(crate::ui::persistent_layer::NAV_GROUP, key) {
                    r.set_active_by_key(crate::ui::persistent_layer::NAV_GROUP, key);
                }
            }
        }
    }

    /// **窗口级门控版**高亮同步：`window` 这个窗口不显示常驻层时直接早退。
    ///
    /// 常驻层实例按窗口保存高亮态；同步前同时校验窗口与内容页的保留策略。若不门控，
    /// 在不带 rail 的弹层窗里导航会把主窗 rail 的当前项换掉（用户观感：「主窗侧边栏自己跳了」）。
    /// `window` 传 `None`（单窗应用/无从得知窗口）时与 [`Self::sync_persistent_active`] 等价。
    pub fn sync_persistent_active_for(window: Option<u64>, ui_name: &str) {
        if !crate::ui::persistent_layer::is_retained_for(window, ui_name) {
            return;
        }
        Self::sync_persistent_active_in(window, ui_name);
    }

    /// 在内容层之后叠加渲染常驻层（若存在）。常驻层布局已在条带、天然落在内容一侧、互不覆盖。
    /// 供 app.rs 各全量渲染站点在 `render_tree_for_view_sync(render, content_id)` 之后调用。
    ///  多例：按构建顺序逐条叠加全部常驻层。
    ///
    /// `content_view_id` = 当前内容视图 id，用于按「**窗口 × 内容界面**」门控保留：不保留时整棵
    /// rail 树直接跳过——与内容内缩取消、事件剔除同口径，三链路必须同步门控，否则不保留界面会
    /// 残留 rail 像素或空白条带。`window` 口径见 [`Self::is_persistent_retained_for_view`]。
    pub fn render_persistent_tree_sync(render: &mut dyn Render, window: Option<u64>, content_view_id: crate::ui::widget_factory::ViewId) {
        let window = window.or_else(|| Self::owner_window_of_view(content_view_id)).or(Some(render.window_id()));
        // 按窗口 + 内容界面门控：不保留则不叠加任何常驻层（内容已铺满整窗，无让位条带）。
        if !Self::is_persistent_retained_for_view(window, content_view_id) {
            return;
        }
        for rail_id in crate::ui::persistent_layer::built_for(window).into_iter().map(|l| l.view_id) {
            Self::render_tree_for_view_sync(render, rail_id);
        }
    }

    pub async fn render_tree_for_view(render: &mut dyn Render, view_id: ViewId) {
        Self::render_tree_for_view_async(render, view_id).await;
    }

    pub async fn render_tree_for_view_async(render: &mut dyn Render, view_id: ViewId) {
        let (view_ref, first_render) = {
            let mut view_registry = VIEW_REGISTRY.write().unwrap();
            if let Some(view_info) = view_registry.get_mut(view_id) {
                let view_ref = view_info.get_view_ref();
                let first_render = !view_info.first_render_done;
                if first_render {
                    view_info.first_render_done = true;
                }
                (view_ref, first_render)
            } else {
                (None, false)
            }
        };
        
        Self::render_tree_for_view_sync(render, view_id);
        
        if first_render
            && let Some(view_ref) = view_ref {
                // 归类：渲染路径（D3），但 `on_render` 是**一次性事件投递**——故拿不到锁时不是
                // 简单早退，而是回退 `first_render_done` 标志，让下一帧重新投递：渲染不等锁，
                // 事件也不丢（其它让路点都有「下一次自动补做」，唯独这里没有）。
                match Self::lock_for_render(view_id, &view_ref) {
                    Some(mut v) => v.on_render().await,
                    None => Self::clear_first_render_done(view_id),
                }
            }
    }

    pub fn render_tree_for_view_sync(render: &mut dyn Render, view_id: ViewId) {
        Self::flush_runtime_layout_attrs_for(Some(render.window_id()), view_id);
        // 本层以下的一切 `::render` 日志行都能取到 view/window 归属。
        let _scope = enter_render_scope(Some(view_id), Some(render.window_id()));
        let view_registry = VIEW_REGISTRY.read().unwrap();
        if let Some(view_info) = view_registry.get(view_id) {
            let mut widget_registry = view_info.widget_registry.lock().unwrap();
            tracing::debug!("Rendering tree for view {}, window {}, registry size: {}", view_id, render.window_id(), widget_registry.len());
            // 全帧渲染入口统一复位 Canvas 脏子矩形：调用方均已 clear 整帧，若遗留 damage_rects
            // 会让 Canvas 仅重画脏条带、其余像素空白（ECG 平行尺拖拽后偶发大面积白屏的根因）。
            widget_registry.reset_all_canvas_damage();
            // 整树渲染入口清空主树徽标收集表，随后由主递归重新收集本视图的 Badge。
            // 常驻层(rail)经本函数渲染时清的是 rail 自己的表，与内容表互不串扰。
            widget_registry.reset_badge_marks();
            // 全树帧标记：present 据此区分「Scene3D 不在页面上（清视口缓存）」与
            // 「增量帧未重渲 Scene3D（沿用缓存合成）」，避免 hover 闪烁（见 mark 函数注释）。
            // 收集器已随 render3d 外迁 render-wgpu；非 3d 构建无消费者，标记跳过。
            #[cfg(feature = "3d")]
            crate::render3d::collector::mark_full_tree_render(render.window_id());
            Self::render_widgets_recursive(render, &view_info.components, &view_info.layout_results, &widget_registry);
        }
    }

    /// 注册表锁内只收集布局变更；这里释放锁后复用既有的重排与状态恢复通路。
    pub fn flush_runtime_layout_attrs(view_id: ViewId) {
        Self::flush_runtime_layout_attrs_for(None, view_id);
    }

    pub fn flush_runtime_layout_attrs_for(window: Option<u64>, view_id: ViewId) {
        let Some(registry) = Self::get_widget_registry_sync(view_id) else { return; };
        let updates = registry.lock().unwrap().take_pending_layout_attrs();
        if updates.is_empty() { return; }
        let Some((components, w, h)) = ({
            let mut views = VIEW_REGISTRY.write().unwrap();
            views.get_mut(view_id).map(|vi| {
                for ((id, attr), value) in updates {
                    let parsed = Self::parse_layout_value(&attr, &value);
                    Self::write_attr_into_components(&mut vi.components, id, &attr, parsed);
                }
                (vi.components.clone(), vi.window_width, vi.window_height)
            })
        }) else { return; };
        let window = window.or_else(|| Self::owner_window_of_view(view_id)).or_else(|| crate::app::app::Application::try_window_id_of_view(view_id));
        let (layouts, _) = Self::locate_content_with_persistent_inset(window, view_id, &components, w, h, None);
        Self::build_widgets_for_view_sync(view_id, &components, &layouts);
    }

    pub fn update_view_layout_results(view_id: ViewId, layout_results: Vec<LayoutResult>) {
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = view_registry.get_mut(view_id) {
            view_info.layout_results = layout_results;
        }
    }

    pub fn render_with_layout(render: &mut dyn Render, view_id: ViewId, components: &[Component], layout_results: &[LayoutResult]) {
        // 与 [`render_tree_for_view_sync`] 同一渲染作用域口径。
        let _scope = enter_render_scope(Some(view_id), Some(render.window_id()));
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        if let Some(view_info) = view_registry.get_mut(view_id) {
            view_info.layout_results = layout_results.to_vec();
            view_info.components = components.to_vec();
            
            let widget_registry = view_info.widget_registry.lock().unwrap();
            #[cfg(feature = "3d")]
            crate::render3d::collector::mark_full_tree_render(render.window_id());
            // 与 render_tree_for_view_sync 同口径：全量重绘入口先清主树徽标收集表再由递归重收集。
            widget_registry.reset_badge_marks();
            Self::render_widgets_recursive(render, components, layout_results, &widget_registry);
        }
    }

    /// 脏渲染**收尾**：回调该视图的 `on_update`。
    ///
    /// 全仓只有两条路径会跑到这里（本函数与 resize 收尾各一处），故它是
    /// [`View::on_update`] 唯一的真实触发口——「投一次重绘就会调到 `on_update`」是错的，
    /// 全量重绘那条臂根本不叫它。显式催刷请用 [`crate::common::global_api::request_view_update`]
    /// （它按「先顶门、后投递」的正确顺序做完这两步）。
    ///
    /// 取锁是**让路版**（`Self::lock_for_render`）：本函数属渲染路径，回调在途时跳一帧，
    /// 由回调收尾的补投找回；不阻塞渲染节拍。
    ///
    /// `on_update` 里对本视图调 `sync_view_data` /
    /// `apply_attr_bindings` / `apply_layout_bindings` 过去是**静默空操作**（锁被自己持着，
    /// 让路版取锁直接失败）。现在框架记下请求、在 guard 释放后**就地补做**这几步；
    /// 判据与「为什么不转投消息」见 `crate::app::callback_pump::defer_service_if_reentrant`。
    pub async fn on_dirty_update(view_id: ViewId) {
        let view_ref = {
            let view_registry = VIEW_REGISTRY.read().unwrap();
            view_registry.get(view_id).and_then(|v| v.get_view_ref())
        };
        
        if let Some(view_ref) = view_ref {
            // 归类：渲染路径（D3）——`on_update` 负责让自渲染画布按新尺寸重登记 shapes。
            // 让路一帧不丢终态：调用点在 `render_dirty_window` 里已 clear 脏位之后，而回调收尾的
            // `sync_view_data` 会重新标脏并补投一帧，下一次 `on_dirty_update` 即补回。
            // ⚠ 不在此回置 full_render 标志「保证重试」——那会让回调在途期间每帧都全量重绘，
            // 与本改造「渲染让路、不烧 CPU」的目标正相反。
            let Some(mut v) = Self::lock_for_render(view_id, &view_ref) else { return; };
            // 钩子体内 `await` 本视图的回灌 / 绑定重放**不再是静默
            // 空操作**——`scoped_lifecycle` 记下它请求了哪几步，guard 一放手就**就地补做**。
            // 刻意不走「转投 `SyncViewData` 消息」：那条臂末尾会调 `render_dirty_window`，而其收尾
            // 正是本函数 ⇒ 无条件写在 `on_update` 里的一行回灌请求会结成每帧全量回灌的消息环。
            // 补做留在作用域外，故补做自身不会再被判为重入（一次钩子至多补做一遍）。
            let ((), requested) =
                crate::app::callback_pump::scoped_lifecycle(view_id, v.on_update()).await;
            drop(v);
            use crate::app::callback_pump::DeferredService as Ds;
            if requested & Ds::DataSync.bit() != 0 {
                Self::sync_view_data(view_id).await;
            }
            if requested & Ds::AttrReplay.bit() != 0 {
                Self::apply_attr_bindings(view_id).await;
            }
            if requested & Ds::LayoutReplay.bit() != 0 {
                Self::apply_layout_bindings(view_id).await;
            }
        }
    }

    pub async fn sync_bindings_to_view(view_id: ViewId) {
        let (view_ref, bindings) = {
            let view_registry = VIEW_REGISTRY.read().unwrap();
            if let Some(view_info) = view_registry.get(view_id) {
                let view_ref = view_info.get_view_ref();
                let widget_registry = view_info.widget_registry.lock().unwrap();
                let bindings = widget_registry.get_input_bindings();
                (view_ref, bindings)
            } else {
                (None, Vec::new())
            }
        };
        
        if let Some(view_ref) = view_ref {
            // 归类：渲染路径（D3），方向是 widget→model（把输入框当前文本写回字段）。调用点在泵内
            // 的键入 / IME / 松键处理里，**必须先于**该视图的事件派发；此处若改为 `lock().await`
            // 就等于让泵 park 在回调持有的锁上，节拍指标直接不达标，故只能让路。
            // 后果有界：本函数每次都推送组件的**全量最新值**（非增量），下一次输入事件即把漏掉的
            // 那次回写一并补上，不存在「丢字符」，只可能「模型晚一拍反映最新输入」。
            // ⚠ 上面那句「等下一次输入事件」在**用户打完字就走**时并不成立 —— 见 `advice §7.1`，
            // 故让路分支不再裸 return，而是把刚取到的全量快照记入 pending 交下一轮回调补做。
            let Some(mut v) = Self::lock_for_render(view_id, &view_ref) else {
                note_pending_input_sync(view_id, bindings);
                return;
            };
            // 回写成功 ⇒ 作废该视图的待补做：本轮推的已是全量现值，补做旧快照只会往回退。
            clear_pending_input_sync(view_id);
            for (field_name, value) in bindings {
                v.set_field(&field_name, &value);
                tracing::debug!("Synced binding: {} = {}", field_name, value);
            }
        }
    }

    /// 从 View 获取绑定字段的值，并应用到绑定的 Widget 属性上
    /// advice #55：运行期 `{{}}` 回灌的属性是否参与样式选择器匹配。
    /// 样式属性自身受 `apply_styles_rec` 的 live_bindings 保护，不回写组件树；
    /// 事件属性也不参与选择器。
    fn is_selector_relevant_attr(attr: &str, keys: &HashSet<String>) -> bool {
        !attr.starts_with('@')
            && !huiyu_gui_ui::tree::style::ALL_STYLE_PROPS.contains(&attr)
            && keys.contains(attr)
    }

    /// 采集子树中每个组件的当前样式值（按组件 id 分组）。
    fn styles_in_subtree<'a>(
        components: &'a [huiyu_gui_ui::tree::tokenizer::Component],
        path: &[usize],
        out: &mut HashMap<u64, HashMap<String, String>>,
    ) {
        let Some(comp) = huiyu_gui_ui::tree::style::component_at_path(components, path) else { return };
        Self::collect_styles(comp, out);
    }

    fn collect_styles(
        comp: &huiyu_gui_ui::tree::tokenizer::Component,
        out: &mut HashMap<u64, HashMap<String, String>>,
    ) {
        use huiyu_gui_ui::tree::style::current_style_values;
        out.insert(comp.id, current_style_values(comp));
        for c in &comp.children {
            Self::collect_styles(c, out);
        }
    }

    /// advice #55/#56：运行期 `{{}}` 绑定回灌改写了 `[key=value]` 属性选择器依赖的
    /// `data-*` / `class` 等属性后，局部重跑样式规则，并把命中的样式属性 diff 下发活件。
    ///
    /// 设计要点：
    /// - 求值字面值只登记进 `view.runtime_selector_attrs` 覆盖层，**绝不写 `view.components`**：
    ///   组件树是 `var(--token)`（advice #53）与 `{{}}` 绑定（advice #56）的唯一重放源，
    ///   一旦被字面值覆盖，`apply_layout_bindings` 整树重建重登 `attr_bindings` 会永久丢绑定；
    /// - 在 `view.components` 的克隆上按真实路径重算（`reapply_styles_at_path_with_overrides`），
    ///   保留祖先链与 inline 基线（advice #54），换肤重放同用覆盖层 ⇒ 连续换肤不丢运行期状态；
    /// - 锁序：`VIEW_REGISTRY` 写锁 → `widget_registry` 锁，与 `reapply_styles_to_live_views` 同序；
    ///   本函数只在绑定重放**释放 widget 锁之后**调用，避免 widget → VIEW 反序。
    fn refresh_selector_styles(view_id: ViewId, updates: &[(u64, String, String)]) {
        use huiyu_gui_ui::tree::style::widget_attr_for_style_prop;
        if updates.is_empty() {
            return;
        }
        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        let Some(view) = view_registry.get_mut(view_id) else { return };
        let mut touched: Vec<Vec<usize>> = Vec::new();
        for (wid, attr, value) in updates {
            let Some(path) = huiyu_gui_ui::tree::style::component_path(&view.components, *wid) else { continue };
            view.runtime_selector_attrs
                .entry(*wid)
                .or_default()
                .insert(attr.clone(), value.clone());
            touched.push(path);
        }
        if touched.is_empty() {
            return;
        }
        // 浅层优先：父节点重放先于子节点，避免子节点属性被父的重算结果覆盖。
        touched.sort_by_key(|p| p.len());
        touched.dedup();
        let mut styled = view.components.clone();
        for path in &touched {
            crate::ui::style_sheet::reapply_styles_at_path_with_overrides(
                &mut styled, path, &view.runtime_selector_attrs,
            );
        }
        // 以「上次推给活件的运行期样式」为基线逐项 diff（含 err→ok 回落），再刷新账本。
        let mut after_all = HashMap::new();
        for path in &touched {
            Self::styles_in_subtree(&styled, path, &mut after_all);
        }
        let mut changes: Vec<(u64, String, String)> = Vec::new();
        for (id, after_map) in &after_all {
            let before_map = view.runtime_style_applied.get(id);
            for (key, val) in after_map {
                if before_map.and_then(|m| m.get(key)) != Some(val) {
                    changes.push((*id, key.clone(), val.clone()));
                }
            }
            view.runtime_style_applied.insert(*id, after_map.clone());
        }
        if changes.is_empty() {
            return;
        }
        let mut reg = view.widget_registry.lock().unwrap();
        for (id, key, val) in changes {
            let widget_key = widget_attr_for_style_prop(&key);
            reg.set_widget_attr(id, widget_key, &val);
        }
        reg.request_full_render();
    }

    /// advice #57：建件 / 整树重建 / Repeater 增量建件收尾，把运行期选择器样式补推给活件。
    ///
    /// 补齐两条 `refresh_selector_styles`（绑定变化 → 局部重算）覆盖不到的缺口：
    /// 1. **初始 `hidden` 首次显现**：回调收尾阶段 ① 的属性最小重放先于阶段 ② 的布局重建，
    ///    ① 算出的 `set_widget_attr` 落在当时尚不存在的控件上；② 新建件只按原始 `components`
    ///    烘 DSL 样式，故停在默认色，直到下一次换肤全树重放才纠正；
    /// 2. **Repeater 合成节点**：行数据由 `expand_repeaters_in` 烘成字面值注入 `components`
    ///    后才建件，这些节点不在 `attr_bindings` 里，`refresh_selector_styles` 拿不到它们的更新。
    ///
    /// 设计要点：
    /// - 仅在克隆树上 `apply_to_tree_with_overrides`（含 `runtime_selector_attrs` 覆盖层），
    ///   `view.components` 始终是原始 `var(--token)` 与 `{{}}` 的唯一重放源（advice #53/#56）；
    /// - 以 `runtime_style_applied`（建件期基线）逐项 diff，只下发「运行期选择器命中」的差异，
    ///   已烘入的 DSL 样式零重复下发；无属性选择器规则时零开销早退；
    /// - 锁序固定 `VIEW_REGISTRY` 写锁 → `widget_registry` 锁，调用点均在释放 VIEW 写锁之后。
    fn sync_runtime_selector_styles(view_id: ViewId, components: &[Component]) {
        use huiyu_gui_ui::tree::style::widget_attr_for_style_prop;
        if !crate::ui::style_sheet::has_attribute_selectors() {
            return;
        }
        let (styled, changes, reg_arc) = {
            let mut view_registry = VIEW_REGISTRY.write().unwrap();
            let Some(view) = view_registry.get_mut(view_id) else { return };
            // 视图级早退：全局 ATTR_SELECTOR_KEYS 会被同进程其它视图的规则污染，
            // 若本视图既无运行期覆盖层、组件树里也没有选择器关注的属性键，就不必全树重算。
            let keys = crate::ui::style_sheet::selector_attr_keys();
            if view.runtime_selector_attrs.is_empty()
                && !Self::subtree_has_selector_attrs(components, &keys) {
                return;
            }
            let mut styled = components.to_vec();
            crate::ui::style_sheet::apply_to_tree_with_overrides(&mut styled, &view.runtime_selector_attrs);
            let mut after = HashMap::new();
            for c in &styled {
                Self::collect_styles(c, &mut after);
            }
            let mut changes = Vec::new();
            for (id, after_map) in &after {
                let before = view.runtime_style_applied.get(id);
                for (key, val) in after_map {
                    if before.and_then(|m| m.get(key)) != Some(val) {
                        changes.push((*id, key.clone(), val.clone()));
                    }
                }
            }
            view.runtime_style_applied = after;
            (styled, changes, view.widget_registry.clone())
        };
        if changes.is_empty() {
            return;
        }
        let mut reg = reg_arc.lock().unwrap();
        reg.reapply_template_styles(&styled);
        crate::component::widget::widget_trait::refresh_inherited_bg(&reg, &styled);
        for (id, key, val) in changes {
            reg.set_widget_attr(id, widget_attr_for_style_prop(&key), &val);
        }
        reg.request_full_render();
    }

    /// 组件树中是否存在全局已登记选择器关注的属性键（含类选择器时由
    /// `style_sheet::extract_dsl_styles` 登记对应键）。
    fn subtree_has_selector_attrs(nodes: &[Component], keys: &HashSet<String>) -> bool {
        fn walk(nodes: &[Component], keys: &HashSet<String>) -> bool {
            for c in nodes {
                if keys.iter().any(|k| c.attributes.contains_key(k)) {
                    return true;
                }
                if walk(&c.children, keys) {
                    return true;
                }
            }
            false
        }
        walk(nodes, keys)
    }

    /// 在 on_create 后调用，实现 View→Widget 的初始数据同步
    ///
    /// 返回 [`ReplayOutcome`] 记账（下发 / 同值短路计数）。计数查询走
    /// `WidgetRegistry::is_binding_value_unchanged`——它读的是 `set_widget_attr` 里那份
    /// memo 的**同一个键**，故仪表不会与真实短路行为漂移；且**只在门内**取（门关零开销）。
    /// 本函数是「全量重放」入口， 的最小重放（`apply_attr_bindings_min`）返回同一形状，
    /// 两者才能在 V1 里直接对比降幅。
    pub async fn apply_attr_bindings(view_id: ViewId) -> ReplayOutcome {
        // Phase 3（重入降级）：回调内 `await` 本方法 = 等自己正持着的那把 `view_ref` 锁，
        // 改造前是永久自锁；现在转投 `UiMessage::SyncViewData` 并立即返回，下帧生效。
        if crate::app::callback_pump::defer_service_if_reentrant(
            view_id,
            crate::app::callback_pump::DeferredService::AttrReplay,
        ) {
            return ReplayOutcome::default();
        }
        let (view_ref, attr_bindings, widget_registry) = {
            let view_registry = VIEW_REGISTRY.read().unwrap();
            if let Some(view_info) = view_registry.get(view_id) {
                (view_info.get_view_ref(), view_info.attr_bindings.clone(), view_info.widget_registry.clone())
            } else {
                return ReplayOutcome::default();
            }
        };

        let mut outcome = ReplayOutcome::default();
        let perf_on = crate::common::perf::enabled();
        // advice #55：无属性选择器规则时保持零分配、零重算。
        let selector_keys = if crate::ui::style_sheet::has_attribute_selectors() {
            crate::ui::style_sheet::selector_attr_keys()
        } else {
            HashSet::new()
        };
        let mut relevant_updates: Vec<(u64, String, String)> = Vec::new();
        if let Some(view_ref) = view_ref {
            // 归类：只读取值路径（D3）——model→widget 的属性绑定重放（`{{}}` 取值整体替换 /
            // 反引号模板插值）。它的取值与 `set_widget_attr` 全程无 `.await`，故持锁区间极短，
            // 真撞上「回调在途」才会让路；下一次绑定变更（回调收尾、`UpdateRegion`、resize 重建）
            // 都会重放**全部**绑定，被跳过的那次不会留下永久不一致。
            let Some(v) = Self::lock_for_render(view_id, &view_ref) else { return outcome; };
            let mut reg = widget_registry.lock().unwrap();
            // **advice §7.2**：整段下发都在「绑定重放」作用域内 —— `Input` / `TextArea` 据此
            // 对「焦点内且用户正改着」的文本框跳过覆盖（作用域外的 `set_widget_attr` 语义不变）。
            // 本循环全程同步（无 `.await`），thread_local 作用域不会跨任务串味。
            let _replay = AttrReplayScope::new();

            for (widget_id, attr_list) in &attr_bindings {
                for (attr_name, expr) in attr_list {
                    // expr 有三形态（裸字段名 / `{{表达式}}` / 反引号模板），求值口径统一走
                    // [`Self::eval_binding_expr`]（本函数原先自带一份手写 `{{}}` 字节扫描，
                    // 与 `eval_layout_expr` 各写一遍、改一处漏一处）。
                    // 返回 `None` ⇒ 缺字段或表达式诊断失败 ⇒ **保持属性原值**（不拿空串去覆盖）。
                    let Some(value) = Self::eval_binding_expr(&**v, expr) else { continue };
                    // 门内才查 memo（一次 `String` 键分配的代价留在仪表里）；
                    // 无论命中与否都**照常下发**，本计数只观测、不改变行为。
                    if perf_on && reg.is_binding_value_unchanged(*widget_id, attr_name, &value) {
                        outcome.skipped += 1;
                    } else {
                        outcome.calls += 1;
                    }
                    reg.set_widget_attr(*widget_id, attr_name, &value);
                    if !selector_keys.is_empty() && Self::is_selector_relevant_attr(attr_name, &selector_keys) {
                        relevant_updates.push((*widget_id, attr_name.clone(), value.clone()));
                    }
                    tracing::debug!("Applied attr binding: widget={} attr={} expr={} value={}", widget_id, attr_name, expr, value);
                }
            }
        }
        // 锁已释放（不应在持有 reg / 视图锁时再取 VIEW_REGISTRY 写锁）。
        Self::refresh_selector_styles(view_id, &relevant_updates);
        outcome
    }

    /// [`ViewInfo::take_attr_index`] 的反操作：在**释放全部视图锁之后**把索引与快照放回。
    ///
    /// 写成独立函数是为了让「归还」在每条早退路径上都不被漏掉（让路 / 视图无 `view_ref` /
    /// 正常推完三处都要还），漏一次就等于该视图此后永远带着一张空索引跑最小重放。
    /// 搬表与归还之间**无任何 `.await`**（取值走同步 `try_lock`、求值全同步），故归还时
    /// 绑定表不可能已被别人改写而不被 `ensure_attr_index` 察觉——不存在「放回陈旧索引」的时序。
    fn restore_attr_index(
        view_id: ViewId,
        field_attrs: HashMap<String, Vec<BoundAttr>>,
        field_stamp: HashMap<String, Option<String>>,
    ) {
        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(vi) = registry.get_mut(view_id) {
            vi.put_attr_index(field_attrs, field_stamp);
        }
    }

    ///  **字段级最小回灌**入口：只推送「字段值自上次观测以来确实变过」的那些绑定。
    ///
    /// 与全量入口 [`Self::apply_attr_bindings`] 的分工：本函数只替换**回调收尾**那一处调用点
    /// （`invoke_callback`，即每帧都可能跑的热路径）；`UpdateRegion` / `SyncViewData` 两处仍走
    /// 全量——那两条路径的绑定表刚刚被改写、索引处于失效态，重建索引再比快照反而多付一遍。
    /// 两者返回形状相近（[`MinReplay`] ⊃ [`ReplayOutcome`]），V1 才能直接对比降幅。
    ///
    /// 三条不可让的口径（Roadmap B2 铁律 + B1 的快照语义）：
    /// 1. **首行必重入降级**：本方法是**第四个**会锁视图的入口，`app::callback_pump` 模块头的
    ///    降级清单必须同步——漏记它，回调里 `await` 框架服务就退回「永久自锁」；
    /// 2. **持 VIEW_REGISTRY 锁期间不得 `set_widget_attr`**（锁序铁律）⇒ 索引必须先 `take` 到
    ///    栈上，取值与下发全部在全局锁**之外**完成，最后再短写锁归还；
    /// 3. **让路绝不写快照**：拿不到视图锁时把索引原样放回并置 `applied=false`——写了快照就等于
    ///    把「这一轮没推」固化成「已推」，该字段此后永不一致（判据 6 的反例）。
    ///
    /// 与全量重放的**已知行为差异**（判据 5 只约束绑定字段的终值，不覆盖此点）：外部代码直接
    /// `set_widget_attr` 覆盖了某个绑定属性后，若绑定字段本身没再变，下一轮回调**不会**把它
    /// 「纠正回」模型值。这既是本函数存在的理由（省下的是纯浪费的下发），也是刻意接受的语义。
    pub async fn apply_attr_bindings_min(view_id: ViewId) -> MinReplay {
        if crate::app::callback_pump::defer_service_if_reentrant(
            view_id,
            crate::app::callback_pump::DeferredService::AttrReplay,
        ) {
            return MinReplay::default();
        }
        // 阶段1：短**写**锁——惰性建表（已对齐则零成本）+ 把索引与快照搬到栈上。
        // 用写锁而非读锁是因为 `take`/`ensure` 都要改 `ViewInfo`；锁内不做任何求值与下发。
        let (view_ref, widget_registry, field_attrs, mut field_stamp) = {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            match registry.get_mut(view_id) {
                Some(vi) => {
                    vi.ensure_attr_index();
                    if vi.field_attrs.is_empty() {
                        // 该视图一条 `{{}}` 绑定都没有（多数页面）：连搬表都省掉。
                        return MinReplay::default();
                    }
                    let (fa, fs) = vi.take_attr_index();
                    (vi.view_ref.clone(), vi.widget_registry.clone(), fa, fs)
                }
                None => return MinReplay::default(),
            }
        };
        // 归类：只读取值路径（D3）⇒ 让路版 `try_lock`。被让路的这一轮不写快照，
        // 下一轮回调收尾会以「字段仍未观测过」的形态自动补推，不存在永久不一致。
        let Some(view_ref) = view_ref else {
            Self::restore_attr_index(view_id, field_attrs, field_stamp);
            return MinReplay::default();
        };
        let Some(v) = Self::lock_for_render(view_id, &view_ref) else {
            Self::restore_attr_index(view_id, field_attrs, field_stamp);
            return MinReplay { applied: false, ..MinReplay::default() };
        };

        let perf_on = crate::common::perf::enabled();
        // advice #55：最小重放同样要触发属性选择器重算（无规则表时零开销）。
        let selector_keys = if crate::ui::style_sheet::has_attribute_selectors() {
            crate::ui::style_sheet::selector_attr_keys()
        } else {
            HashSet::new()
        };
        let mut relevant_updates: Vec<(u64, String, String)> = Vec::new();
        let mut outcome = MinReplay::default();
        // 同一表达式引用多个字段时，最小重放会按字段逐个命中**同一条**绑定（全量重放按
        // 组件遍历、天然不会重复）。去重键取 (widget, attr, 原文) 全等——只在真的重复推送时
        // 才建表，且不合并「同属性不同表达式」的情形（那属既有 DSL 歧义，不在此改语义）。
        let mut seen: Option<HashSet<(u64, String, String)>> = None;
        {
            let mut reg = widget_registry.lock().unwrap();
            // **advice §7.2**：与全量重放同一个作用域口径（回调收尾每轮走的就是这一条）。
            let _replay = AttrReplayScope::new();
            for (field, bindings) in &field_attrs {
                let current = v.get_field(field);
                // 快照语义：键不存在 = 没观测过 ⇒ 当作「已变」推一次（首轮即等价于全量）。
                if let Some(prev) = field_stamp.get(field)
                    && *prev == current {
                        // 字段没变 ⇒ 其全部绑定整条跳过（这正是被省下来的那笔成本）。
                        if perf_on {
                            outcome.skipped += bindings.iter().filter(|b| !b.layout).count() as u64;
                        }
                        continue;
                    }
                // 变了：布局绑定只点亮 B3 的门（须经 ② 的重排通道消费），不在此下发。
                if bindings.iter().any(|b| b.layout) {
                    outcome.changed_layout = true;
                }
                let mut refused_any = false;
                for b in bindings.iter().filter(|b| !b.layout) {
                    // 求值口径与全量重放**同一个出口**：失败（缺字段 / 表达式诊断）保持属性原值。
                    let Some(value) = Self::eval_binding_expr(&**v, &b.expr) else { continue };
                    if !seen
                        .get_or_insert_with(HashSet::new)
                        .insert((b.widget_id, b.attr.clone(), b.expr.clone()))
                    {
                        continue;
                    }
                    if perf_on && reg.is_binding_value_unchanged(b.widget_id, &b.attr, &value) {
                        outcome.skipped += 1;
                    } else {
                        outcome.calls += 1;
                    }
                    let guard_before = guard_skip_count();
                    let updates_before = relevant_updates.len();
                    reg.set_widget_attr(b.widget_id, &b.attr, &value);
                    if !selector_keys.is_empty() && Self::is_selector_relevant_attr(&b.attr, &selector_keys) {
                        relevant_updates.push((b.widget_id, b.attr.clone(), value.clone()));
                    }
                    // **advice §8.1**：护栏拒收 = 没送达。`set_widget_attr` 是无返回值的公共
                    // 出口（应用侧也在直接调，不改签名），故按「拒收计数有没有涨」判本条是否落笔。
                    if guard_skip_count() != guard_before {
                        relevant_updates.truncate(updates_before);
                        refused_any = true;
                        outcome.refused += 1;
                        tracing::debug!(
                            "Attr binding refused by edit guard (min): widget={} attr={} field={} value={}",
                            b.widget_id, b.attr, field, value
                        );
                        continue;
                    }
                    tracing::debug!(
                        "Applied attr binding (min): widget={} attr={} field={} value={}",
                        b.widget_id, b.attr, field, value
                    );
                }
                // 推完才写快照：取值与下发均已发生，`None`（视图没这个字段）同样是有效观测。
                // ⚠ 被护栏拒收的字段**不写快照**（连旧条目一并清掉）：拒收不是送达，写下去等于把
                // 「框里还是旧值」固化成「已推过新值」——此后模型再改回同一个值就整条跳过，
                // 框内永久停在旧值（这正是 advice §8.1 的形态）。清掉后下一轮回调收尾自动补推。
                if refused_any {
                    field_stamp.remove(field);
                } else {
                    field_stamp.insert(field.clone(), current);
                }
            }
            outcome.applied = true;
            // 锁序要求：归还索引前必须放掉 widget 锁与视图锁（否则会构成 widget → VIEW 的反序）。
            drop(reg);
        }
        drop(v);
        Self::restore_attr_index(view_id, field_attrs, field_stamp);
        // 所有视图/widget 锁均已释放，再按建议 #55 重算属性选择器样式。
        Self::refresh_selector_styles(view_id, &relevant_updates);
        outcome
    }

    /// 回调收尾 **①② 两段的分档执行**（实际入口 + V1 的对照档）。
    ///
    /// 为什么把这两段包成一个函数、而不是在 `invoke_callback` 里直接写 `if`：判据要能**喂参数
    /// 直测**（与 `callback_pump::plan_view_sync` 同一范式）。若把 `perf::replay_strict()` 嵌进
    /// 调用点，单测就只能改环境变量，而 `OnceLock` 缓存 + 并行测试会让两档互相污染——读数看着
    /// 「绿」，实际什么都没对照到。
    ///
    /// `strict` 两档语义：
    /// - `false`（默认，B2/B3 交付形态）：① 走 [`Self::apply_attr_bindings_min`]（只推「字段值
    ///   变过」的绑定），② 的门取 ① 的读数（`applied=false` ⇒ 未知 ⇒ 照跑原路径）；
    /// - `true`（`HYGUI_REPLAY_STRICT=1`，逐字复现改造前剖面）：① 走 [`Self::apply_attr_bindings`]
    ///   全量重放，② 的门恒开。返回的 [`MinReplay`] 只填与全量同口径的 `calls/skipped`，
    ///   `applied`/`changed_layout` 一并置 `true` = 「本档不做任何跳过判定」。
    ///
    /// ⚠ 两档的**绑定终值必须逐条相等**（与判据 5 同一条约束），差异只在成本；常驻门禁
    /// `strict_replay_stage_matches_min_replay_end_state` 钉这一点，V1 的降幅才有意义
    /// （否则「快」可能是因为少推了东西）。
    pub(crate) async fn apply_callback_replay(view_id: ViewId, strict: bool) -> (MinReplay, u128, u128) {
        let attr_start = crate::common::perf::now_opt();
        let replay = if strict {
            let full = Self::apply_attr_bindings(view_id).await;
            MinReplay {
                calls: full.calls,
                skipped: full.skipped,
                // 全量档不做拒收记账（它每轮都重推，不存在「记成送过」的风险）。
                refused: 0,
                applied: true,
                changed_layout: true,
            }
        } else {
            Self::apply_attr_bindings_min(view_id).await
        };
        let attr_us = crate::common::perf::elapsed_us(&attr_start);
        let layout_start = crate::common::perf::now_opt();
        let layout_dirty = if strict {
            Some(true)
        } else {
            replay.applied.then_some(replay.changed_layout)
        };
        Self::apply_layout_bindings_gated(view_id, layout_dirty).await;
        (replay, attr_us, crate::common::perf::elapsed_us(&layout_start))
    }

    /// 判定属性名是否为「布局类」属性：这类属性被 locate 在组件构建前消费
    /// （决定组件在父容器中的位置/尺寸/间距），须走独立的 layout_bindings 通道而非
    /// 普通 widget 字段绑定（后者经 set_widget_attr 只改控件自身矩形、不重排父/兄弟）。
    /// 名称做 kebab→snake、小写归一后匹配，兼容 `padding-left`/`padding_left` 两种写法。
    ///
    /// **`opacity` 为何也在本表**：它**不是**几何属性、locate 并不消费它，但它是
    /// 「由 **组件属性树** 在渲染期读取」的属性（唯一取值出口 `locate::component_alpha`），而
    /// **能把绑定解析值烘回组件树的只有这条通道**（`substitute_layout_attrs`）——走 attr 通道
    /// 只会 `set_widget_attr` 到控件字段上，控件与组件树都拿不到新值 ⇒ `opacity: {{v}}` 静默失效。
    /// 代价是「只有透明度变化」时也会随本通道整树重排一次，与 `hidden` 同规格（既有门控
    /// `applied_layout` 值比较已挡住「值没变不重建」，稳态零额外开销）。
    pub(crate) fn is_layout_attr(name: &str) -> bool {
        let n = name.to_lowercase().replace('-', "_");
        matches!(
            n.as_str(),
            "width" | "height" | "x" | "y" | "weight"
                | "min_width" | "min_height" | "max_width" | "max_height"
                | "padding" | "padding_left" | "padding_right" | "padding_top" | "padding_bottom"
                | "margin" | "margin_left" | "margin_right" | "margin_top" | "margin_bottom"
                | "space" | "gap"
                | "hidden"
                | "opacity"
                // 建件期聚焦（FloatLayout/Input 声明式 `focused: {{flag}}`）：
                // 随布局绑定重放烘回组件树，供建件时消费而非只推给活体控件。
                | "focused"
                // Layout 方向：跟随数据绑定切纵/横，与 apply_layout_attr 命令式腿共用同一闭环。
                | "direction"
        )
    }

    /// 表达式入表前的包装——`w * 0.6` ⇒ `{{w * 0.6}}`。
    ///
    /// 为何要包回花括号：`attr_bindings` 的元素类型是 `(属性名, 文本)`，消费侧
    /// （[`Self::eval_binding_expr`]）靠 `contains("{{")` 区分「裸字段名」与「带标记文本」。
    /// 表达式存的是**无花括号原文**（`AttrValue::Expression` 的定案口径，为了设计器
    /// 侧词法与诊断偏移简单），入表时补回花括号即可复用整套现有类型与判据，
    /// 不必把绑定表改成第三种形态（Roadmap A3「绑定表类型不动」）。
    ///
    /// `data`/`options`/`model` 是**数据源**绑定（`sync_view_data` 靠字段名反查行集），
    /// 而一期表达式只产出标量文本（无数组/行集类型）⇒ 不登记，但出**定向诊断**
    /// 而非静默丢弃（A5：用户写错了要看得见）。
    fn wrap_expr_binding(attr_name: &str, expr: &str) -> Option<String> {
        if matches!(attr_name, "options" | "data" | "model") {
            huiyu_gui_ui::tree::interp::warn_diag_once(
                expr,
                &huiyu_gui_ui::tree::interp::Diag {
                    message: format!("`{attr_name}` 需要数据源字段名，表达式一期只产出标量文本，不能当行集用"),
                    offset: 0,
                },
            );
            return None;
        }
        Some(format!("{{{{{expr}}}}}"))
    }

    /// 拆分数值字符串为 (数值, 可选单位)。兼容纯数字与带 DSL 单位（px/hx/dp/pt/xh）两种写法。
    fn split_num_unit(v: &str) -> Option<(f32, Option<String>)> {
        for unit in ["px", "hx", "dp", "pt", "xh"] {
            if let Some(stripped) = v.strip_suffix(unit) {
                let num: f32 = stripped.trim().parse().ok()?;
                return Some((num, Some(unit.to_string())));
            }
        }
        let num: f32 = v.trim().parse().ok()?;
        Some((num, None))
    }

    /// 把布局绑定解析出的字符串值转成 locate 可消费的 [`AttrValue`]。
    /// 支持 `match_parent`/`wrap_content`/带单位数值；`weight` 归一为 [`AttrValue::Weight`]（整型
    /// 权重），其余数值为 [`AttrValue::Number`]。无法识别时保留字符串（locate 的 `_` 分支会
    /// 退回内容尺寸估算，行为安全）。
    ///
    /// **：`text`/`title` 一律烘成 [`AttrValue::String`]** —— 否则 `
    /// 绑定值恰为数字串（如 `"123"`）会被下面的 `split_num_unit` 误判成 Number、落到 locate
    /// 里 `AttrValue::String` 测量臂以外，又回到旧的兜底行为。文本轴上的运行期值就是**字符串**，
    /// 数字/布尔串也当字符串处理（与 `substitute_layout_attrs` 将文本烘回组件树的语义一致）。
    pub(crate) fn parse_layout_value(attr_name: &str, raw: &str) -> AttrValue {
        let v = raw.trim();
        // 文本轴强制 String：不管内容能否拆成数字，都走 locate 的 `AttrValue::String ⇒ estimate_text_width`
        // 真测那一条臂（ 完整解）。仅对 `text`/`title` 开这一口子，不影响几何轴。
        if matches!(attr_name, "text" | "title") {
            return AttrValue::String(v.to_string());
        }
        if v.eq_ignore_ascii_case("match_parent") {
            return AttrValue::MatchParent;
        }
        if v.eq_ignore_ascii_case("wrap_content") {
            return AttrValue::WrapContent;
        }
        if let Some((num, unit)) = Self::split_num_unit(v) {
            let n = attr_name.to_lowercase().replace('-', "_");
            if n == "weight" {
                return AttrValue::Weight(num as i32);
            }
            return AttrValue::Number(num, unit);
        }
        AttrValue::String(v.to_string())
    }

    /// 判定一条 **非布局属性**的绑定是否应额外下发到 `layout_bindings`，
    /// 以便 `locate` 能在 wrap_content 测量臂里拿到已解析的具体字符串宽度。
    ///
    /// 极窄集合（四者均成立才进本通道）：
    /// - `attr_name == "text"`；
    /// - `component.attributes["text"]` 为**绑定形态**（`Interpolation` / `Expression` / `Template`），
    ///   字面 `AttrValue::String` 不需要通道（建件时初值已直接烘进组件属性、locate 已能量宽）；
    /// - `component.tag ∈ {Label, Button}`（locate 里只有这两类对 `AttrValue::String` 走 `estimate_text_width` 真测）；
    /// - 且**依赖内容测量**：`width: wrap_content`（量宽）**或** `height: wrap_content` + `multiline: true`
    ///   的 Label（量高）。其余定长/百分比/`match_parent` 不依赖内容测量。
    ///
    /// 其余控件（Input/Select/Tab 等）即便写 `text: {{x}} width: wrap_content`，locate 侧也不走真测
    /// （见 locate.rs `calculate_content_size_with_context`）⇒ 不进本通道，避免无意义重排。
    ///
    /// **height 轴为什么也必须接**：locate 的 Label 臂只在 `text` 是**字面量**时才按可用宽折行算行数，
    /// 绑定形态直接落到「文本非字面量 ⇒ 上面那条真实测量整条走不到」那一支，高度恒按 `font_size` 算成
    /// **单行**。于是页面级（非 Repeater）的 `width: match_parent` + `height: wrap_content` +
    /// `multiline: true` 绑定长文本，运行期被裁成一行、并压到下一兄弟上——而 Repeater 项不受影响，
    /// 因为 `expand_repeater_content` 已把 `{{字段}}` 烘成字面值再重排。本轴只收 Label：Button 无多行
    /// 渲染（只有 `elide`），接进来只会白重排。
    fn is_wrap_bound_text_candidate(attr_name: &str, component: &Component) -> bool {
        if attr_name != "text" {
            return false;
        }
        if !(component.tag == "Label" || component.tag == "Button") {
            return false;
        }
        if !matches!(
            component.attributes.get("text"),
            Some(AttrValue::Interpolation(_)) | Some(AttrValue::Expression(_)) | Some(AttrValue::Template(_))
        ) {
            return false;
        }
        if matches!(component.attributes.get("width"), Some(AttrValue::WrapContent)) {
            return true;
        }
        component.tag == "Label"
            && matches!(component.attributes.get("height"), Some(AttrValue::WrapContent))
            && matches!(component.attributes.get("multiline"), Some(AttrValue::Bool(true)))
    }

    /// 把布局重放解析结果归一成「几何签名」，供 [`Self::apply_layout_bindings`] 做变更检测。
    ///
    /// 背景：`width: wrap_content` 的绑定文本被额外登记进 `layout_bindings`，只是为了让
    /// locate 能量到具体文本宽度。但若拿解析出的**原始字符串**做变更检测键，每次文案变化
    ///（即使估算宽完全不变，如 `心跳 #1 → 心跳 #2`）都会判成布局变化并触发整树重建。
    /// 这里把这类 wrap 文本归一成「内容自然宽度」签名：宽度不变 ⇒ 布局几何不变 ⇒ 可跳过
    /// 重建，由跳过分支把新文本直接推给活体控件（走 Label 的 C8 增量路径）。
    ///
    /// 归一化口径（保守）：
    /// - 仅对 `layout_bindings` 里的 `text`（非布局属性，只能由 wrap 文本通道登记）且组件为
    ///   `Label`/`Button`、`width` 为 `wrap_content`
    /// - 排除 `Label` 且 `height: wrap_content` + `multiline: true`（高度随断行变化，
    ///   同宽不同断行可能行数不同 ⇒ 宽度签名不够，保持原文按变化重建）
    /// - 其余属性（`hidden`/`width`/`opacity`/…）一律保留原值，任何变化照常触发重建
    /// - 判宽与 locate 共用 [`huiyu_gui_ui::tree::locate::resolved_bound_text_width`]；
    ///   组件树快照里静态属性（font-size/padding/elide/...）保持不变，重建后仍可复用
    fn layout_replay_signature(
        resolved: &HashMap<u64, Vec<(String, String)>>,
        components: &[Component],
    ) -> HashMap<u64, Vec<(String, String)>> {
        fn find_component(comps: &[Component], id: u64) -> Option<&Component> {
            for c in comps {
                if c.id == id {
                    return Some(c);
                }
                if let Some(hit) = find_component(&c.children, id) {
                    return Some(hit);
                }
            }
            None
        }
        let mut out: HashMap<u64, Vec<(String, String)>> = HashMap::with_capacity(resolved.len());
        for (&id, attrs) in resolved {
            let comp = find_component(components, id);
            let mut list = Vec::with_capacity(attrs.len());
            for (name, value) in attrs {
                let sig_value = match comp {
                    Some(c) if name == "text" && (c.tag == "Label" || c.tag == "Button") => {
                        let width_wrap = matches!(c.attributes.get("width"), Some(AttrValue::WrapContent));
                        let label_multiline_wrap = c.tag == "Label"
                            && matches!(c.attributes.get("height"), Some(AttrValue::WrapContent))
                            && matches!(c.attributes.get("multiline"), Some(AttrValue::Bool(true)));
                        if width_wrap && !label_multiline_wrap {
                            let w = huiyu_gui_ui::tree::locate::resolved_bound_text_width(c, value);
                            format!("#tw:{w:.3}")
                        } else {
                            value.clone()
                        }
                    }
                    _ => value.clone(),
                };
                list.push((name.clone(), sig_value));
            }
            out.insert(id, list);
        }
        out
    }

    /// 把解析结果中的**非布局属性**（目前即 wrap 文本）直接下发给活体控件。
    /// 供 [`Self::apply_layout_bindings`] 在几何签名未变、跳过整树重建时使用：
    /// 文本更新走 `set_widget_attr` → `Label::set_attr("text")` 的 C8 增量路径，
    /// 由 `attr_value_memo` 去重，重复推同值不会多标脏。
    ///
    /// 锁序：调用方已释放 VIEW 读锁与异步 view 锁，此处仅持 widget 注册表锁。
    fn push_resolved_non_layout_attrs(
        widget_registry: &Arc<Mutex<WidgetRegistry>>,
        resolved: &HashMap<u64, Vec<(String, String)>>,
    ) {
        let mut reg = widget_registry.lock().unwrap();
        let _replay = AttrReplayScope::new();
        for (id, attrs) in resolved {
            for (name, value) in attrs {
                if !Self::is_layout_attr(name) {
                    reg.set_widget_attr(*id, name, value);
                }
            }
        }
    }

    /// 递归地把已解析的布局值写回组件树：按组件 id 命中，将对应属性从
    /// `Interpolation/Template` 覆盖为具体 [`AttrValue`]，供随后的 locate 消费。
    fn substitute_layout_attrs(components: &mut [Component], resolved: &HashMap<u64, Vec<(String, String)>>) {
        for c in components.iter_mut() {
            if let Some(attrs) = resolved.get(&c.id) {
                for (name, val) in attrs {
                    // `focused` 是建件期属性（FloatLayout 及其内层 Input 在建件时消费），
                    // 不进 live widget 的 set_widget_attr 通道故须一并烘回组件树；
                    // 其余非布局绑定仍由 push_resolved_non_layout_attrs 推给活体控件。
                    if name == "focused" {
                        c.attributes.insert(name.clone(), AttrValue::Bool(val == "true" || val == "1"));
                    } else {
                        c.attributes.insert(name.clone(), Self::parse_layout_value(name, val));
                    }
                }
            }
            if !c.children.is_empty() {
                Self::substitute_layout_attrs(&mut c.children, resolved);
            }
        }
    }

    /// 为「直接走 [`Self::build_widgets_for_view_sync`]、
    /// 不经过 [`Self::apply_layout_bindings`]」的整树重建路径（典型即窗口最小化→还原的 resize）
    /// 就地补齐布局绑定。
    ///
    /// 根因：`hidden: {{表达式}}` 折叠/登记后，在 `view_info.components` 里仍是**未解析的
    /// `Expression`**；只有 [`Self::apply_layout_bindings`] 会把它「解析 → `Self::substitute_layout_attrs`
    /// 写回具体值」再重排。而 [`super::super::app::app::Application::handle_window_resize`] 出于常驻层
    /// 按窗门控（不同锚定口径）的考虑，自己 `locate_with_size` + `build_widgets_for_view_sync`，
    /// **从不重放这条布局通道**——于是 resize 后 `is_hidden_component` 对未解析 `Expression` 返
    /// `false`，互斥分支（如四张 `hidden: {{appt_tab != N}}` 的表）整屏同显。
    ///
    /// 本函数严格复用与 `apply_layout_bindings` 阶段 2/3 **同一张 `layout_bindings`、同一个求值出口
    /// `Self::eval_binding_expr`、同一个 `Self::substitute_layout_attrs`**（即「两处共用一套
    /// RE-SYNC 清单」），把传入的 `components` 就地烘成具体布局值。调用点务必在 `locate_with_size`
    /// **之前**：隐藏件在几何计算阶段即被截断为零尺寸，无需二次整树重建。
    ///
    /// 视图锁被在途回调持着时返回 `false`（本轮维持传入原样）——与 `Self::lock_for_resync` 同口径的
    /// 非阻塞 `try_lock`，绝不在 resize 热路径 park。无布局绑定的视图直接返回 `true`（无需解析）。
    pub fn resolve_layout_bindings_for_rebuild(view_id: ViewId, components: &mut [Component]) -> bool {
        let (view_ref, mut layout_bindings) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            match registry.get(view_id) {
                Some(vi) => (vi.view_ref.clone(), vi.layout_bindings.clone()),
                None => return true,
            }
        };
        if layout_bindings.is_empty() {
            // 首帧 / 新视图的整树重建在 locate 前跑，而 `layout_bindings` 表要等建件递归
            // （locate 之后）才逐条登记——此刻表必空。按建件登记的同一口径就地收集，并
            // **写回 vi 表**：substitute 会把绑定烘成具体值、绑定形态从组件树消失，建件
            // 递归不再登记；收集若只活在临时变量里，后续 `apply_layout_bindings` 的布局
            // 重放通道将永久失联。`push_layout_binding` 自带去重，求值失败仍保持绑定形态
            // 的条目不会被重复登记。
            let mut collected: HashMap<u64, Vec<(String, String)>> = HashMap::new();
            Self::collect_layout_bindings_from_tree(components, &mut collected);
            if collected.is_empty() {
                return true;
            }
            {
                let mut registry = VIEW_REGISTRY.write().unwrap();
                if let Some(vi) = registry.get_mut(view_id) {
                    for (id, attrs) in &collected {
                        for (name, expr) in attrs {
                            Self::push_layout_binding(&mut vi.layout_bindings, *id, name, expr);
                        }
                    }
                }
            }
            layout_bindings = collected;
        }
        let Some(view_ref) = view_ref else { return true };
        let Some(v) = Self::lock_for_resync(&view_ref) else {
            // （诊断埋点）：登记了 hidden 却因视图锁占用而本轮无法重放 → debug 构建下告警，
            // 把「重建跳过了布局绑定重放」这一缺口直接暴露出来（release 零开销）。
            #[cfg(debug_assertions)]
            if layout_bindings.values().any(|attrs| attrs.iter().any(|(k, _)| k == "hidden")) {
                tracing::warn!(
                    ": view={} resize 重建前解析布局绑定失败（视图锁被在途回调占用）：\
                     已登记 hidden 布局绑定但本轮未能重放，互斥分支可能在还原后同显，将由下一轮回调收尾补重放",
                    view_id
                );
            }
            return false;
        };
        let mut resolved: HashMap<u64, Vec<(String, String)>> = HashMap::new();
        for (id, attrs) in &layout_bindings {
            for (attr_name, expr) in attrs {
                if let Some(val) = Self::eval_binding_expr(&**v, expr) {
                    resolved.entry(*id).or_default().push((attr_name.clone(), val));
                }
            }
        }
        drop(v);
        // 本次解析即将经调用方「locate + build_widgets_for_view_sync」真正落地，故同时把
        // `applied_layout` 变更检测缓存记成「已应用」（几何签名 + 当前窗口尺寸）：
        // 首帧建件 / 导航 / resize / 热重载之后的回调收尾都会无条件补做
        // `apply_layout_bindings`，若缓存还是旧值（或空），同一份解析会被判成「布局有变化」，
        // 把刚重建完的整树再重建一遍——一次纯重复的整树 locate + 重建 + 全量渲染。
        // 与 apply_layout_bindings 阶段 2/3 用同一张 layout_bindings、同一个求值出口、
        // 同一个签名函数（见该函数变更检测段），尺寸取当前 vi 值（三条调用路径均已先
        // update_view_window_size 更新尺寸，与后续 apply 读到的窗口尺寸严格一致）。
        {
            let signature = Self::layout_replay_signature(&resolved, components);
            let mut registry = VIEW_REGISTRY.write().unwrap();
            if let Some(vi) = registry.get_mut(view_id) {
                vi.applied_layout = Some((signature, vi.window_width, vi.window_height));
            }
        }
        Self::substitute_layout_attrs(components, &resolved);
        true
    }

    /// 统计「重建输入组件树里登记进 `layout_bindings` 的布局绑定数」
    /// 与「其中仍为未解析表达式（`Expression`/`Interpolation`）的那些」，返回 `(登记数, 未解析数)`。
    /// 二者不等即说明本轮整树重建没有把这些布局绑定解析回具体值（漏掉属性类别的直接信号），
    /// 由调用方据此发 `warn!`。`find` 按 id 深度优先命中首个含该属性名的组件，O(树)，仅 debug 构建使用。
    // 调用点只在 `#[cfg(debug_assertions)]` 块内，函数同样门控，避免 release 下报 dead_code。
    #[cfg(debug_assertions)]
    fn tally_unresolved_layout_bindings(
        components: &[Component],
        layout_bindings: &HashMap<u64, Vec<(String, String)>>,
    ) -> (usize, usize) {
        fn find_attr<'a>(comps: &'a [Component], id: u64, name: &str) -> Option<&'a AttrValue> {
            for c in comps {
                if c.id == id
                    && let Some(v) = c.attributes.get(name) {
                        return Some(v);
                    }
                if let Some(v) = find_attr(&c.children, id, name) {
                    return Some(v);
                }
            }
            None
        }
        let mut registered = 0usize;
        let mut unresolved = 0usize;
        for (id, attrs) in layout_bindings {
            for (name, _) in attrs {
                registered += 1;
                match find_attr(components, *id, name) {
                    Some(AttrValue::Expression(_)) | Some(AttrValue::Interpolation(_)) => unresolved += 1,
                    _ => {}
                }
            }
        }
        (registered, unresolved)
    }

    /// 把条件属性值归一成可嵌入 `hidden` 的**表达式原文**（`StackLayout current` 折叠复用）。
    fn condition_text(v: &AttrValue) -> Option<String> {
        match v {
            AttrValue::Interpolation(name) => Some(name.clone()),
            AttrValue::Expression(expr) => Some(expr.clone()),
            AttrValue::Bool(b) => Some(b.to_string()),
            AttrValue::Number(n, _) => Some(n.to_string()),
            _ => None,
        }
    }

    /// 进程内切换 DSL 严格档（单测与自检工具用；委托给 `case_when` 的 `HYGUI_STRICT_DSL` 旋钮）。
    /// 条件分支的 `Case`/`When`/`Else` 在解析期脱糖，诊断与严格档归 `huiyu_gui_ui::tree::case_when`。
    pub fn set_strict_dsl(on: bool) {
        huiyu_gui_ui::tree::case_when::set_strict_dsl(on);
    }

    /// 进程内切换「焦点内正在编辑的框不被绑定重放盖回」护栏（`advice §7.2`）。
    ///
    /// 缺省**开**；`false` 逐字退回旧行为（重放一律覆盖文本并把光标移到末尾）。
    /// 与 `set_strict_dsl` 同理由用 `TriKnob` 的进程内旁路：常驻单测要在同一进程里跑两档对照。
    pub fn set_input_edit_guard(on: bool) {
        INPUT_EDIT_GUARD.set(on);
    }

    /// 当前编辑护栏档位（只读，供自检与文档示例核对）。
    pub fn input_edit_guard() -> bool {
        INPUT_EDIT_GUARD.get()
    }

    ///  `StackLayout` 叠放容器的**构建期折叠**：把容器里「非当前页」的子件折叠成
    /// `hidden`，使其既不进布局（`is_hidden_component` → 零尺寸空占位）、也不建控件 / 不进渲染
    /// （`build_widgets_recursive` 直接 `continue`）——即「只布局并只渲染当前页」的懒渲染语义。
    ///
    /// 与解析期 `case_when::fold_case_when` 同构：复用同一 `Self::condition_text` 归一 +
    /// 同一 `hidden` 反应式通道，**不新写求值器、不新增第二套显隐链路**。落笔后 locate 侧只需把
    /// `StackLayout` 路由到 `calculate_box_layout`（无 current 分支），叠放主体天然只放当前页：
    /// - `current: {{i}}`（Interpolation/Expression）⇒ 各子件折叠为 `hidden: Expression((i) != {j})`，
    ///   随既有 layout_bindings 登记，`i` 变化时 `apply_layout_bindings` 自动重解析 + 重排 + 重建；
    /// - `current: 1`（Number）或缺省（0）⇒ 非当前页直接 `hidden: Bool(true)`，无绑定、首次构建即截断。
    ///
    /// 浮层子件（`is_floating_component` 词表，locate 侧唯一来源）跳过折叠：它们本就以 overlay
    /// 呈现、不占叠放位，语义上不受 `current` 约束。折叠后从容器移除 `current` 属性（locate 不再需要，
    /// 留着会被 catalog 门禁③判为「有属性无消费点」）。
    ///
    /// ⚠ 切走的页 widget **重建**（非存活）：与懒渲染一致，代价是 TextField 输入态等在切走时丢失，
    /// 详见 `documents/zh/container.md` 的 StackLayout 小节。子件原有 `hidden` 与折叠条件并存时按「原有条件 || 非当前页」合成。
    pub fn fold_stack_layouts(components: &mut [Component]) {
        for comp in components.iter_mut() {
            // 行绑定由各数据行解析；在全树阶段折叠会丢失每行的 current。
            if matches!(comp.tag.as_str(), "ListItemLayout" | "TreeItemLayout" | "TableRowLayout" | "GridItemLayout") { continue; }

            // 先递归折叠后代容器（叠放可嵌套），再处理本层——与条件分支折叠同序。
            if !comp.children.is_empty() {
                Self::fold_stack_layouts(&mut comp.children);
            }
            if comp.tag != "StackLayout" {
                continue;
            }
            // current 绑定基名：Interpolation=纯字段名、Expression=表达式原文；否则按静态取值。
            let binding_base = match comp.attributes.get("current") {
                Some(AttrValue::Interpolation(name)) => Some(name.clone()),
                Some(AttrValue::Expression(expr)) => Some(expr.clone()),
                _ => None,
            };
            let static_current = match comp.attributes.get("current") {
                Some(AttrValue::Number(n, _)) => (*n).max(0.0).round() as usize,
                _ => 0,
            };
            match binding_base {
                Some(base) => {
                    for (j, child) in comp.children.iter_mut().enumerate() {
                        if huiyu_gui_ui::tree::locate::is_floating_component(&child.tag) {
                            continue;
                        }
                        let cond = format!("({base}) != {j}");
                        let hidden = match child.attributes.get("hidden").and_then(Self::condition_text) {
                            Some(o) => format!("({o}) || {cond}"),
                            None => cond,
                        };
                        child.attributes.insert("hidden".to_string(), AttrValue::Expression(hidden));
                    }
                }
                None => {
                    for (j, child) in comp.children.iter_mut().enumerate() {
                        if huiyu_gui_ui::tree::locate::is_floating_component(&child.tag) {
                            continue;
                        }
                        if j != static_current {
                            child.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
                        }
                    }
                }
            }
            comp.attributes.remove("current");
        }
    }

    ///  声明式 Action 的**构建期折叠**（与解析期 `case_when::fold_case_when` /
    /// [`Self::fold_stack_layouts`] 同一唯一接线点、紧随其后）：**递归摘除**树中 `tag == "Action"`
    /// 节点、解析成 [`ActionDef`](crate::app::action::ActionDef) 列表返回。摘除后这些结构节点不再
    /// 被当作组件建件、不进焦点链 / 无障碍树（Action 非可视件）。`owner` 用视图 `ui_name`，供
    /// 显式反注册 / 测试清理归属。
    ///
    /// ⚠ 纯结构 pass，不触碰进程级 `ACTION_REGISTRY`——登记与快捷键装配由调用方
    /// （`register_view_with_box`）据返回值完成，使本函数可直接在无头单测中验证解析 / 摘除 / 去重。
    pub fn collect_action_definitions(
        components: &mut Vec<Component>,
        owner: &str,
    ) -> Vec<crate::app::action::ActionDef> {
        let mut out = Vec::new();
        Self::collect_actions_rec(components, owner, &mut out);
        out
    }

    fn collect_actions_rec(
        components: &mut Vec<Component>,
        owner: &str,
        out: &mut Vec<crate::app::action::ActionDef>,
    ) {
        let mut i = 0;
        while i < components.len() {
            if components[i].tag == "Action" {
                // 摘除本节点（后续元素前移，故不前进 i）。
                let node = components.remove(i);
                out.push(Self::parse_action_def(&node, owner));
            } else {
                if !components[i].children.is_empty() {
                    Self::collect_actions_rec(&mut components[i].children, owner, out);
                }
                i += 1;
            }
        }
    }

    /// 把一个 `Action` 节点解析成 [`ActionDef`](crate::app::action::ActionDef)：
    /// `id`/`text`/`shortcut`/`on-trigger` 均为文本；`text` 缺省回退 `id`；`on-trigger`→handler。
    fn parse_action_def(c: &Component, owner: &str) -> crate::app::action::ActionDef {
        let id = attr_text(&c.attributes, "id").unwrap_or_default();
        let text = attr_text(&c.attributes, "text").unwrap_or_else(|| id.clone());
        let shortcut = attr_text(&c.attributes, "shortcut");
        let handler = attr_text(&c.attributes, "on-trigger").unwrap_or_default();
        crate::app::action::ActionDef { id, text, shortcut, handler, owner: owner.to_string() }
    }

    // =============================  状态机与隐式动画：构建期摘除与解析 =============================
    //
    // 与 [`Self::collect_action_definitions`] 同族，但**必须与 `layout_results` 锁步同步摘除**：
    // `build_widgets_recursive` 对 `components` 与 `layout_results` 做**位置配对** `iter().zip()`，
    // 且 `layout.id == component.id` 恒成立。`locate` 对每个子节点（含这三个非可视结构 tag）都
    // 产出一个 `LayoutResult`，故摘除某 component 时必须摘除同下标的 layout，否则后续兄弟全部
    // 错位一格（把 A 件的布局套到 B 件上）。 的 Action 摘除只删 `components` 不删 layout，是因
    // Action 恒为**最外层叶节点**、错位不显现——本处不可照搬，务必锁步移除二者。
    //
    // 宿主归属：状态 tag 的宿主 = **其直接父组件** `Component.id`（= 建件后的 widget id，跨 resize/
    // 热重载整树重建保持稳定）。故 `CollectedStates` 直接以宿主 id 为键，无需再经名字反查。
    pub fn collect_state_declarations(
        components: &mut Vec<Component>,
        layout_results: &mut Vec<LayoutResult>,
    ) -> crate::app::state::CollectedStates {
        let mut out = crate::app::state::CollectedStates::default();
        // 顶层 siblings 无宿主（视图根 / Window 直属的结构 tag 无法归属到某个可创建件）⇒ 告警丢弃。
        Self::collect_states_walk(components, layout_results, None, None, &mut out);
        out
    }

    /// 逐层锁步摘除三 tag。`host_id`/`host_attrs` = 当前 siblings 列表所属的宿主组件（顶层为 `None`）。
    /// 命中结构 tag ⇒ 从 `siblings` 与 `layouts` **同下标**移除并解析入 `out`；命中普通件 ⇒ 以其为新宿主
    /// 递归其 children/子布局（克隆宿主属性表供基态字面量回读，规避同元素 `&mut children` 与 `&attributes` 冲突）。
    fn collect_states_walk(
        siblings: &mut Vec<Component>,
        layouts: &mut Vec<LayoutResult>,
        host_id: Option<u64>,
        host_attrs: Option<&HashMap<String, AttrValue>>,
        out: &mut crate::app::state::CollectedStates,
    ) {
        let mut i = 0;
        while i < siblings.len() {
            let tag = siblings[i].tag.as_str();
            let is_structural = matches!(tag, "VisualState" | "VisualStateTransition" | "ImplicitAnimation");
            if is_structural {
                let tag_owned = tag.to_string();
                let node = siblings.remove(i);
                if i < layouts.len() {
                    layouts.remove(i);
                }
                match host_id {
                    Some(hid) => match tag_owned.as_str() {
                        "VisualState" => {
                            let def = Self::parse_visual_state(&node, host_attrs);
                            // 顺带登记宿主对每个覆盖键的基态字面量（供回基态 / 补间 from 回落）。
                            let base = out.host_base.entry(hid).or_default();
                            for (k, _) in &def.overrides {
                                if !base.contains_key(k)
                                    && let Some(v) =
                                        host_attrs.and_then(|m| m.get(k)).and_then(Self::override_literal)
                                    {
                                        base.insert(k.clone(), v);
                                    }
                            }
                            out.visual_states.entry(hid).or_default().push(def);
                        }
                        "VisualStateTransition" => {
                            out.transitions.entry(hid).or_default().push(Self::parse_state_transition(&node));
                        }
                        "ImplicitAnimation" => {
                            out.implicit.entry(hid).or_default().push(Self::parse_implicit_anim(&node));
                        }
                        _ => {}
                    },
                    // 孤儿结构 tag（顶层 / Window 直属，无宿主可归属）：告警丢弃，不建件、不进注册表。
                    None => tracing::warn!(
                        "结构标签 `{}` 必须声明在具体容器/视图根内（作为其直接子节点），已忽略孤儿节点",
                        tag_owned
                    ),
                }
                // 移除后后续元素前移，故不前进 i。
                continue;
            }
            // 普通件：以自身为新宿主递归其子树（其子级若含结构 tag 即归属到本件 id）。
            let child_host = siblings[i].id;
            let has_children = !siblings[i].children.is_empty();
            if has_children {
                let child_attrs = siblings[i].attributes.clone();
                let child_layouts = layouts.get_mut(i).map(|l| &mut l.children);
                if let Some(ly) = child_layouts {
                    Self::collect_states_walk(&mut siblings[i].children, ly, Some(child_host), Some(&child_attrs), out);
                } else {
                    // layout 与 component 不同构（异常/已被上层截断）：仅在 components 侧摘除，
                    // 传空 layout 保证不因越界 panic（结构 tag 摘除后 zip 只会少配、不会错配到已存在件）。
                    let mut empty_layouts: Vec<LayoutResult> = Vec::new();
                    Self::collect_states_walk(&mut siblings[i].children, &mut empty_layouts, Some(child_host), Some(&child_attrs), out);
                }
            }
            i += 1;
        }
    }

    /// 解析 `VisualState` 节点：`name` 取文本；`when` 取绑定原文（裸字段 / `{{expr}}` / 模板 / 布尔字面量）；
    /// **其余属性** = 覆盖块 `(attr, 字面量)`（跳过 `name`/`when`/`@event`；值经 [`Self::override_literal`] 归一）。
    fn parse_visual_state(
        c: &Component,
        _host_attrs: Option<&HashMap<String, AttrValue>>,
    ) -> crate::app::state::VisualStateDef {
        let name = attr_text(&c.attributes, "name").unwrap_or_default();
        let when = c.attributes.get("when").and_then(Self::binding_raw);
        let mut overrides = Vec::new();
        for (k, v) in &c.attributes {
            if k == "name" || k == "when" || k.starts_with('@') {
                continue;
            }
            if let Some(text) = Self::override_literal(v) {
                overrides.push((k.clone(), text));
            }
        }
        // 稳定顺序：HashMap 迭代序不定，按属性名排序保证 overrides 下发顺序可预测（测试金标依赖）。
        overrides.sort();
        crate::app::state::VisualStateDef { name, when, overrides }
    }

    /// 解析 `VisualStateTransition` 节点：`from`/`to`（缺省 `"*"`）/`property`（缺省空 = 全部）/
    /// `duration`（毫秒，缺省 300）/`easing`（缺省 EaseInOut，无法识别落 EaseInOut + 去重告警）。
    fn parse_state_transition(c: &Component) -> crate::app::state::StateTransitionDef {
        let from = attr_text(&c.attributes, "from").unwrap_or_else(|| "*".to_string());
        let to = attr_text(&c.attributes, "to").unwrap_or_else(|| "*".to_string());
        let property = attr_text(&c.attributes, "property").unwrap_or_default();
        let duration_ms = Self::attr_duration_ms(c, 300);
        let easing = Self::attr_easing(c);
        crate::app::state::StateTransitionDef { from, to, property, duration_ms, easing }
    }

    /// 解析 `ImplicitAnimation` 节点：`property`（缺省空 = 任意可补间属性）/`duration`/`easing`。
    fn parse_implicit_anim(c: &Component) -> crate::app::state::ImplicitAnimDef {
        let property = attr_text(&c.attributes, "property").unwrap_or_default();
        let duration_ms = Self::attr_duration_ms(c, 200);
        let easing = Self::attr_easing(c);
        crate::app::state::ImplicitAnimDef { property, duration_ms, easing }
    }

    /// 读 `duration`（毫秒）：兼容 `Number(v,_)` 与文本形态；缺失/不可解析 ⇒ 回 `default_ms`。
    fn attr_duration_ms(c: &Component, default_ms: u64) -> u64 {
        if let Some(AttrValue::Number(n, _)) = c.attributes.get("duration")
            && *n >= 0.0 {
                return *n as u64;
            }
        if let Some(s) = attr_text(&c.attributes, "duration")
            && let Ok(v) = s.trim().parse::<u64>() {
                return v;
            }
        default_ms
    }

    /// 读 `easing`：交 [`EasingCurve::from_str`]；缺失/不识别 ⇒ `EaseInOut`（不 panic，去重告警由调用侧从略）。
    fn attr_easing(c: &Component) -> crate::component::widget::property_animation::EasingCurve {
        use crate::component::widget::property_animation::EasingCurve;
        if let Some(s) = attr_text(&c.attributes, "easing")
            && let Some(e) = EasingCurve::from_dsl(&s) {
                return e;
            }
        EasingCurve::EaseInOut
    }

    /// 把绑定型属性值归一成「交 [`Self::eval_binding_expr`] 求值」的原文：裸字段（`Interpolation`）保持裸，
    /// 表达式（`Expression`）包回 `{{}}`，模板/字符串/布尔原样。供 `when` 与动态覆盖值共用。
    fn binding_raw(v: &AttrValue) -> Option<String> {
        match v {
            AttrValue::Interpolation(s) => Some(s.clone()),
            AttrValue::Expression(s) => Some(format!("{{{{{}}}}}", s)),
            AttrValue::Template(s) => Some(s.clone()),
            AttrValue::String(s) => Some(s.clone()),
            AttrValue::Bool(b) => Some(if *b { "true".to_string() } else { "false".to_string() }),
            _ => None,
        }
    }

    /// 把覆盖块 / 基态的属性值归一为字面量字符串（覆盖 [`AttrValue`] 各字面量形态）；
    /// 动态绑定形态包回 `{{}}`（由 `reconcile_states` 经唯一求值器就地解析），无法归一者返回 `None` ⇒ 跳过该覆盖项。
    fn override_literal(v: &AttrValue) -> Option<String> {
        match v {
            AttrValue::String(s) => Some(s.clone()),
            AttrValue::Color(c) => Some(c.clone()),
            AttrValue::Url(u) => Some(u.clone()),
            AttrValue::Number(n, unit) => Some(format!("{}{}", n, unit.clone().unwrap_or_default())),
            AttrValue::Bool(b) => Some(if *b { "true".to_string() } else { "false".to_string() }),
            AttrValue::MatchParent => Some("match_parent".to_string()),
            AttrValue::WrapContent => Some("wrap_content".to_string()),
            AttrValue::Weight(w) => Some(format!("{}", w)),
            AttrValue::Interpolation(s) => Some(format!("{{{{{}}}}}", s)),
            AttrValue::Expression(s) => Some(format!("{{{{{}}}}}", s)),
            AttrValue::Template(s) => Some(s.clone()),
            // 复合/数组形态（border 简写、values 多值）非单一可补间量 ⇒ 不作为覆盖项。
            AttrValue::Border(_, _, _) | AttrValue::Values(_) => None,
        }
    }

    ///  声明式 Action 的**三消费折叠**：把带 `action:` 引用的 Button/ToolButton/MenuItem/Menu
    /// 就地改写成所引用 `ActionDef` 的 `@click` handler、文本缺省、菜单快捷键提示——令三处引用同一
    /// id 触发**同一 handler + 同一快捷键**（roadmap 判据 3）。在 `register_view_with_box` 内、
    /// [`Self::collect_action_definitions`] 登记之后、建件之前调用。
    ///
    /// 消费口径（读的是各宿主 `create_widget` 分支既有的属性键，零新增消费点）：
    /// - `Button`：`@click`←handler；无 `text` 时 `text`←ActionDef.text。
    /// - `ToolButton`：`@click`←handler；无 `label` 时 `label`←ActionDef.text。
    /// - `MenuItem`/`Menu`：`@click`←handler；无 `label` 且无 `text` 时 `label`←ActionDef.text；
    ///   无 `shortcut` 且 Action 有快捷键时 `shortcut`←其原文（行尾提示）。
    ///
    /// 引用了未登记的 id ⇒ 静默跳过（该 `action` 属性不消费、不改写），不 panic。
    pub fn apply_action_bindings(components: &mut [Component]) {
        Self::apply_actions_rec(components);
    }

    fn apply_actions_rec(components: &mut [Component]) {
        for c in components.iter_mut() {
            if let Some(aid) = attr_text(&c.attributes, "action")
                && let Some(def) = crate::app::action::get_action(&aid) {
                    if !def.handler.is_empty() {
                        c.attributes
                            .insert("@click".to_string(), AttrValue::String(def.handler.clone()));
                    }
                    match c.tag.to_lowercase().as_str() {
                        "button" => {
                            if !c.attributes.contains_key("text") {
                                c.attributes
                                    .insert("text".to_string(), AttrValue::String(def.text.clone()));
                            }
                        }
                        "toolbutton" => {
                            if !c.attributes.contains_key("label") {
                                c.attributes
                                    .insert("label".to_string(), AttrValue::String(def.text.clone()));
                            }
                        }
                        "menuitem" | "menu-item" | "menu" => {
                            if !c.attributes.contains_key("label") && !c.attributes.contains_key("text") {
                                c.attributes
                                    .insert("label".to_string(), AttrValue::String(def.text.clone()));
                            }
                            if let Some(sc) = &def.shortcut
                                && !c.attributes.contains_key("shortcut") {
                                    c.attributes
                                        .insert("shortcut".to_string(), AttrValue::String(sc.clone()));
                                }
                        }
                        _ => {}
                    }
                }
            if !c.children.is_empty() {
                Self::apply_actions_rec(&mut c.children);
            }
        }
    }

    /// 把「实际数据行数」写回组件树中指定 Table 的 `item-count`，供布局引擎
    /// （`calculate_content_size` 的 `"Table"` 分支）测算 `height: wrap_content`。
    ///
    /// 仅对 `height` 为 [`AttrValue::WrapContent`] 的表生效并返回 `true`：固定高度的表
    /// 不受行数影响，不写属性也就不会触发重排（零回归、零开销）。行数未变同样返回 `false`。
    fn set_table_row_count(components: &mut [Component], id: u64, rows: usize) -> bool {
        for c in components.iter_mut() {
            if c.id == id && matches!(c.tag.as_str(), "Table" | "GridView") {
                if !matches!(c.attributes.get("height"), Some(AttrValue::WrapContent)) {
                    return false;
                }
                if matches!(c.attributes.get("item-count"), Some(AttrValue::Number(n, _)) if *n == rows as f32) {
                    return false;
                }
                c.attributes.insert("item-count".to_string(), AttrValue::Number(rows as f32, None));
                return true;
            }
            if !c.children.is_empty() && Self::set_table_row_count(&mut c.children, id, rows) {
                return true;
            }
        }
        false
    }

    /// 绑定求值的**唯一入口**（收口）：把 `attr_bindings`/`layout_bindings` 里的一条
    /// 表达式文本求成最终字符串值。三种形态：
    ///
    /// 1. **裸字段名**（不含 `{{`）：来自 [`AttrValue::Interpolation`]，直接取字段值；
    ///    缺字段 ⇒ `None`，调用侧 `continue` ⇒ **保持属性原值**（与改造前逐字节一致）；
    /// 2. **`{{表达式}}`**：来自 [`AttrValue::Expression`]（入表时已包回花括号），交
    ///    [`huiyu_gui_ui::tree::interp`] 的 AST 求值；任何失败 ⇒ 去重诊断 + `None`，
    ///    **绝不下传** `NaN`/空串去覆盖已有值；
    /// 3. **反引号模板**：内含若干 `{{...}}` 标记，逐标记走同一条子器，静态文本原样保留。
    ///
    /// ⚠ **降级粒度：属性级冻结（定案 A，2026-11-13 用户拍板）**——形态 2/3 里**任一**标记出错
    /// ⇒ 本函数回 `None` ⇒ **整个属性保持原值**，不下发「其余标记已刷新、失败标记是空洞」的半旧文本。
    /// 取舍理由：宁可整串旧，也不在用户看得见的文案/颜色/尺寸里留洞（静默错值比短暂陈旧更难查）；
    /// 代价是失败时同串的其余标记也停在旧值，需等下一次成功求值才一起跟上。
    /// [`huiyu_gui_ui::tree::interp::render_template`] 那层仍会合成出带空洞的串（它只管合成，
    /// 冻结发生在这里）——这个分工正是本函数唯一保留的决策点，由常驻门禁
    /// `template_eval_failure_freezes_the_whole_attribute` 钉住，勿改判为「标记级下发」而不动门禁。
    ///
    /// 与冻结**正交**的一条：纯字段缺值**不算失败**（`Ok("")` 且无诊断）⇒ 空串照常下发，
    /// 既有页面写错字段名时行为逐字不变。
    ///
    /// 本函数取代了 `apply_attr_bindings` 的内联字节扫描与旧的 `eval_layout_expr`（已删）两份
    /// 重复实现——同一套语义此前要维护两处，是「改一处漏一处」的温床（立项理由）。
    fn eval_binding_expr(view: &dyn View, expr: &str) -> Option<String> {
        let out = if !expr.contains("{{") {
            view.get_field(expr)?
        } else {
            let get = |name: &str| -> Option<String> { view.get_field(name) };
            let (out, diag) = huiyu_gui_ui::tree::interp::render_template(expr, &get);
            if let Some(d) = diag {
                huiyu_gui_ui::tree::interp::warn_diag_once(expr, &d);
                return None;
            }
            out
        };
        // 动态表达式（如 hover/active 条件切换主题色）的结果可能含 `var(--token)`：
        // 与解析期 inline 样式同口径按当前 token 表展开，避免把字面 `"var(--x)"` 下发给
        // `set_widget_attr` 导致颜色/边框解析失败、悬浮看起来“不变色”。
        Some(Self::resolve_expr_style_tokens(&out))
    }

    /// 仅展开作为样式值出现的 `var(--token)`（纯 token 或以逗号分隔的色表），
    /// 普通文本/路径不受影响；复用样式表唯一展开口径 `resolve_style_value`。
    fn resolve_expr_style_tokens(value: &str) -> String {
        if !value.contains("var(--") {
            return value.to_string();
        }
        let tokens = crate::ui::style_sheet::style_tokens();
        let resolved = huiyu_gui_ui::tree::style::resolve_style_value(
            &AttrValue::String(value.to_string()),
            &tokens,
        );
        huiyu_gui_ui::tree::style::attr_value_repr(&resolved)
    }

    ///  **布局重排的前置门**：直接复用 B2 算出的「被绑定引用的字段有没有变」，
    /// 而不是另立第二份布局侧快照（Roadmap B3 的「不建第三套状态」）。
    ///
    /// 入参 `bound_fields_dirty` 三态，与 [`MinReplay`] 的读数严格对应：
    /// - `None` = **未知**（最小重放让路 / 重入降级 / 该视图压根没有绑定）⇒ 一律照旧求值，
    ///   宁可多跑一次也不能把布局改动判没；
    /// - `Some(false)` = 已确证没有任何被布局绑定的字段变化 ⇒ 连「解析各布局表达式」这一步
    ///   都不做（那一步要克隆整棵 DSL 组件树 + 逐条求值，是 ② 的固定成本所在）；
    /// - `Some(true)` = 有变化 ⇒ 走 [`Self::apply_layout_bindings`] 的原三步（其内部另有
    ///   `applied_layout` 的「解析值 + 窗口尺寸」变更检测兜底，门只负责省下前置开销）。
    ///
    /// 为何不能把 `applied_layout` 那层检测直接删掉、完全交给本门：布局解析值还随**窗口尺寸**
    /// 变化（resize 路径自带重建，但那一步的 `applied_layout` 仍是旧尺寸），两层判据互补，
    /// 删任一层都会带来重复重建或漏重建。两层同时保留 = 只多一次布尔分支。
    ///
    /// 边界：只有布局绑定、没有属性绑定的视图，其字段同样登记在倒排索引里
    /// （`BoundAttr::layout`）⇒ 门能正确打开；若把布局字段排除在索引外，这类页面会变成
    /// 「改了字段画面不动」的静默 bug。
    pub async fn apply_layout_bindings_gated(view_id: ViewId, bound_fields_dirty: Option<bool>) {
        if bound_fields_dirty == Some(false) {
            return;
        }
        Self::apply_layout_bindings(view_id).await;
    }

    /// 应用**布局属性绑定**：模型字段变化后，把 `width/height/padding/...` 等布局类 `{{}}`
    /// 绑定解析为具体值，写回组件属性树，按当前窗口尺寸重跑 locate，再经
    /// `build_widgets_for_view_sync` 整树重建——复用其与 resize 相同的「重排 + 状态保留 +
    /// 全量重绘」管线，使 `width: {{w}}` 等随模型实时重排而不丢滚动/焦点等状态。
    ///
    /// 锁序：全程严格「先短锁快照、释放后再取下一把锁」——读 VIEW_REGISTRY 快照后释放，
    /// 异步锁 view_ref 解析取值后释放，最后才调 build_widgets_for_view_sync（其内部自取
    /// VIEW 写锁 + widget 锁 + 对同一 view_ref 的 try_lock）。我方不并发持有任一把，无死锁。
    pub async fn apply_layout_bindings(view_id: ViewId) {
        // 常驻层(Rail)的几何由 persistent_layer 按 resolved_rect（条带矩形）单独决定，而非整窗尺寸。
        // 本函数按 vi.window_width/height 重排——Rail 的 ViewInfo 里那是建件前的默认/整窗值，会把 50px
        // 顶栏条带拽成整窗、破坏停靠与事件双发的“矩形不相交”不变式。故 Rail 视图整体早退，其 hidden/布局
        // 绑定重排统一交给 ensure_persistent_layer 建件后与 relayout_persistent_layers 的条带矩形通道
        // （两处都走 resolve_layout_bindings_for_rebuild 同一出口）。内容视图不受影响（零回归）。
        if crate::ui::persistent_layer::persistent_view_ids().contains(&view_id) {
            return;
        }
        // Phase 3（重入降级）：回调内 `await` 本方法即等自己持有的那把 `view_ref` 锁 → 转投消息、
        // 立即返回（判据与理由见 `app::callback_pump::defer_service_if_reentrant`）。放在函数最前，
        // 让重入路径连「快照绑定表」这笔开销也省掉。生命周期钩子那一支不转投，
        // 由 [`Self::on_dirty_update`] 在钩子返回后就地补做。
        if crate::app::callback_pump::defer_service_if_reentrant(
            view_id,
            crate::app::callback_pump::DeferredService::LayoutReplay,
        ) {
            return;
        }
        // 阶段1：短读锁快照所需数据后立即释放，避免与后续写锁/异步锁嵌套。
        // 无布局绑定的视图（绝大多数）在锁内即早返回——不克隆 `components`：本函数随每个
        // 回调后执行，那份 DSL 树克隆与被本次改造移除的「派发前整表克隆」是同一类白付成本。
        let (view_ref, widget_registry, layout_bindings, components, win_w, win_h, applied) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            match registry.get(view_id) {
                Some(vi) if vi.layout_bindings.is_empty() => return,
                Some(vi) => (
                    vi.view_ref.clone(),
                    vi.widget_registry.clone(),
                    vi.layout_bindings.clone(),
                    vi.components.clone(),
                    vi.window_width,
                    vi.window_height,
                    vi.applied_layout.clone(),
                ),
                None => return,
            }
        };
        if layout_bindings.is_empty() {
            return;
        }
        let view_ref = match view_ref {
            Some(vr) => vr,
            None => return,
        };

        // 阶段2：仅持异步 view 锁解析各布局绑定的当前值，解析完立即释放——随后
        // build_widgets_for_view_sync 内部会 try_lock 同一 view_ref 恢复数据，须保证其未被
        // 我方持有，否则 try_lock 失败会跳过 options/数据状态恢复。
        // 归类：只读取值路径（D3）。此处必须让路而非 `lock().await`：本函数在每轮回调收尾都会
        // 重放，让路的那一次由下一次重放补回；更重要的是它若 park，泵侧（导航 / resize / 常驻层
        // relayout）会连着整树重建一起停住。
        // 变更检测键含 `applied_layout`（上次已应用的解析值），故「跳过」不会污染该缓存——
        // 下一次重放解析出的值仍与回调前的旧值不同，照常触发一次重排，不会把改动误判为「无变化」。
        let resolved: HashMap<u64, Vec<(String, String)>> = {
            let Some(v) = Self::lock_for_render(view_id, &view_ref) else { return; };
            let mut out: HashMap<u64, Vec<(String, String)>> = HashMap::new();
            for (id, attrs) in &layout_bindings {
                for (attr_name, expr) in attrs {
                    if let Some(val) = Self::eval_binding_expr(&**v, expr) {
                        out.entry(*id).or_default().push((attr_name.clone(), val));
                    }
                }
            }
            out
        };
        if resolved.is_empty() {
            // 异常态埋点：登记过布局绑定却一条都解析不出值（表达式全失败 / 表里的 id 与
            // 组件树脱钩），本函数会静默跳过重排——真机上正是「互斥分支全显」的一种可能路径，
            // 无此日志时与「无变化所以跳过」不可区分。稳态零开销（只有真异常才打）。
            tracing::debug!(
                "apply_layout_bindings: view={view_id} 登记 {} 条布局绑定但解析出 0 条值，本轮跳过重排",
                layout_bindings.len()
            );
            return;
        }

        // 变更检测：几何签名与窗口尺寸均与上次应用一致时，跳过整树重建。
        // 关键——常驻帧 tick 等每帧回调后都会重放本函数，若无此门控则每帧全量重排/重建，
        // 造成 CPU 空转与编辑器滚动/焦点等交互态抖动。尺寸入键确保 resize 仍能触发重排。
        //
        // wrap_bound_text 的文本值在签名里归一成「内容自然宽度」（见
        // [`Self::layout_replay_signature`]）：等宽文案变化（心跳/时钟）不会触发重建，
        // 但跳过必须把新文本直接推给活体控件，否则画面停在旧值（重建被省了、更新也被省了）。
        let signature = Self::layout_replay_signature(&resolved, &components);
        if let Some((last_vals, last_w, last_h)) = &applied
            && *last_w == win_w && *last_h == win_h && last_vals == &signature {
                Self::push_resolved_non_layout_attrs(&widget_registry, &resolved);
                return;
            }
        // 记录本次将应用的几何签名与尺寸（供下次门控）；短写锁后立即释放，再进重建。
        {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            if let Some(vi) = registry.get_mut(view_id) {
                vi.applied_layout = Some((signature, win_w, win_h));
            }
        }

        // 阶段3：克隆组件树并把解析值写回布局属性；按真实窗口尺寸重算整树布局。
        // 须与 navigate/resize/update_region 同口径应用常驻层内缩：win_w/win_h 为整窗尺寸，
        // 若直接按整窗定位，布局绑定重排（如切 `.ui` 改 preview_panel_width 引发的整树重建）
        // 会把内容铺回 x=0 盖住停靠侧常驻导航条。无常驻锚点时退化为普通整窗定位（零回归）。
        let mut substituted = components;
        Self::substitute_layout_attrs(&mut substituted, &resolved);
        // 本链只有 view_id、不持窗口锁：传 `None` 由门控函数内部做一次非阻塞反查（拿不到即走全局策略）。
        let anchors = Self::persistent_anchors_for(None, view_id);
        let new_layouts = if anchors.is_empty() {
            huiyu_gui_ui::tree::locate::locate_with_size(&substituted, win_w, win_h)
        } else {
            let (dx, dy, aw, ah) =
                crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
            let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&substituted, aw.max(1.0) as u32, ah.max(1.0) as u32);
            crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
            l
        };

        // 阶段4：整树重建（内部获取 VIEW 写锁 + widget 锁：重排容器内部、保留交互状态、
        // request_full_render 全量重绘）。substituted 内布局属性已是具体值，非布局字段绑定仍
        // 为 Interpolation，会经其内部 attr_bindings 重放逻辑一并重新推送。
        Self::build_widgets_for_view_sync(view_id, &substituted, &new_layouts);
    }

    /// 数据回填后把 Table 的真实行数写回组件树，并按新表高**重排一次**：
    /// 声明 `height: wrap_content` 的表高 = 表头 + 行数 × 行高，数据不够一页就收缩到
    /// 最后一行下缘——既不出现纵向滚动条，也不在底部留白。
    ///
    /// 为何必须补这一步：locate 只读组件属性树（`&Component`），看不到行数据；而
    /// `data: {{field}}` 首次布局时还是未解析的绑定，没有行数就算不出内容高度。故由
    /// [`Self::sync_view_data`] 的 Table 分支在回填成功后调用本函数补写 `item-count`。
    /// 行数未变时 [`Self::set_table_row_count`] 全返 `false`、本函数直接返回，不做整树重建
    /// ——点击等高频 sync 路径因此不会产生额外开销。
    fn apply_table_content_height(view_id: ViewId, updates: &[(u64, usize)]) {
        let (mut components, win_w, win_h) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            match registry.get(view_id) {
                Some(vi) => (vi.components.clone(), vi.window_width, vi.window_height),
                None => return,
            }
        };
        let mut changed = false;
        for (id, rows) in updates {
            changed |= Self::set_table_row_count(&mut components, *id, *rows);
        }
        if !changed {
            return;
        }
        // 本路径克隆的是 `ViewInfo.components`——首轮 SYNC（行数初值回填）时树里的布局绑定
        // 尚未经 apply_layout_bindings 烘值，直接重建会带着未解析表达式建件（hidden 判不出、
        // 互斥分支同显，且触发重建后埋点 warn）。与 resize/导航同口径：locate 前烘一把；它同时
        // 把 `applied_layout` 变更检测缓存记成已应用，随后的 apply_layout_bindings 同签名跳过，
        // 不再把刚重建完的整树再重建一遍（首轮启动路径少一次整树重建）。
        Self::resolve_layout_bindings_for_rebuild(view_id, &mut components);
        // 与 resize/布局绑定同口径：有常驻锚点时按合成可用区内缩再平移，避免重排后内容被
        // 拽回 x=0 盖住停靠侧的常驻导航条。
        let anchors = Self::persistent_anchors_for(None, view_id);
        let new_layouts = if anchors.is_empty() {
            huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h)
        } else {
            let (dx, dy, aw, ah) =
                crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
            let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&components, aw.max(1.0) as u32, ah.max(1.0) as u32);
            crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
            l
        };
        Self::build_widgets_for_view_sync(view_id, &components, &new_layouts);
    }

    /// 数据到达后把每个 Repeater 的委托模板按项克隆、`{{字段}}`/`{{index}}` 烘成字面值、
    /// **注入其父布局容器的 children**（紧邻 Repeater 锚点之后），再整树重排 + 重建。
    ///
    /// 仿 [`Self::apply_table_content_height`]：克隆 `ViewInfo.components` → 改树 → `locate_with_size`
    /// （含常驻锚点内缩口径）→ [`Self::build_widgets_for_view_sync`]。与 Table 只补 `item-count` 不同，
    /// Repeater 要真正把 N 份委托节点插进组件树，使展开项成为父布局直接成员、原生参与 locate/事件。
    ///
    /// 增量复用：每个 Repeater 的注入项「骨架」（已换发稳定 id、仍保留 `{{}}` 未烘值）快照在
    /// [`RepeaterRenderState::slots`]；本次按 index 复用旧骨架（保留其 id）、只在尾部增删，再从骨架
    /// clone + 烘当前项值注入。项数与模板引用字段值拼成的签名未变时整体跳过，不产生重建。
    fn expand_repeater_content(
        view_id: ViewId,
        updates: &[(u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>)],
    ) {
        // 快路径：先做「只读、不改树」的判据。没有任何 Repeater 需要重建时直接返回——
        // 否则每轮 sync 都要先把整棵组件树（含上一轮注入的全部展开项）深拷贝一份，
        // 再在拷贝上走完发现「无变化」后丢弃。
        if !Self::repeater_expansion_needed(view_id, updates) {
            Self::refresh_repeater_items(view_id, updates);
            return;
        }

        // 「Repeater 不做虚拟化」硬约束的可执行提醒：行数一多就把整列卡片建成真实件，
        // 布局 / 同步成本随行数线性上涨（词汇库 128 卡即实测的 layout=20ms / sync=22ms）。
        // 每进程只提示一次，避免逐帧刷屏；迁移口径见 documents/zh/repeater.md「暂不支持」。
        const REPEATER_NO_VIRTUALIZE_LIMIT: usize = 64;
        static REPEATER_WARNED: std::sync::Once = std::sync::Once::new();
        if updates.iter().any(|(_, items)| items.len() > REPEATER_NO_VIRTUALIZE_LIMIT) {
            REPEATER_WARNED.call_once(|| {
                tracing::warn!(
                    "Repeater 展开 {} 行以上（无虚拟化）：大列表请改用 GridView / List，否则整列卡片都会成为真实件。迁移示例见 documents/zh/repeater.md。",
                    REPEATER_NO_VIRTUALIZE_LIMIT
                );
            });
        }

        let (mut components, win_w, win_h, mut repeater_state, old_sigs, old_item_index) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            match registry.get(view_id) {
                Some(vi) => (
                    vi.components.clone(),
                    vi.window_width,
                    vi.window_height,
                    vi.repeater_state.clone(),
                    // M106·D 条件① 要用「展开前」那一份签名名单：本轮到底哪些 Repeater 真变了，
                    // 只能拿新旧签名比（结构不变而文本变了的行不在 `removed/created` 里，照名字比看不出来）。
                    // 只拷字符串，不拷骨架（`slots` 是整棵组件树规模）。
                    vi.repeater_state
                        .iter()
                        .map(|(rid, st)| (*rid, st.signature.clone()))
                        .collect::<HashMap<u64, String>>(),
                    // 上一轮的注入全集（差分的**左集**）：本表每轮新建、建完件才整体覆盖回 ViewInfo
                    // ⇒ 展开前读到的天然就是上轮那一份（B 阶段立项口径）。
                    vi.repeater_item_index.clone(),
                ),
                None => return,
            }
        };

        // widget_id → 本次数据项。
        let update_map: HashMap<u64, &[std::sync::Arc<dyn crate::component::widget::list::ListItemData>]> =
            updates.iter().map(|(id, items)| (*id, items.as_slice())).collect();

        let mut changed = false;
        // 本轮为所有出现过的 Repeater（含内容未变者）重新登记注入子 id → (repeater_id, item_index)。
        let mut repeater_item_index: HashMap<u64, (u64, usize)> = HashMap::new();
        // 内层 Repeater id → (外层 Repeater id, 外层 item_index)：嵌套时逐层记录外层归属。
        let mut repeater_enclosing: HashMap<u64, (u64, usize)> = HashMap::new();
        // 每一层 Repeater（含内层）本轮数据项快照，供就近字段反查。
        let mut repeater_items: HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>> = HashMap::new();

        let source = ItemSource::View(&update_map);
        Self::expand_repeaters_in(ExpandRepeatersInArgs { children: &mut components, source: &source, repeater_state: &mut repeater_state, parent_tag: None, depth: 0, enclosing: None, changed: &mut changed, index_map: &mut repeater_item_index, enclosing_map: &mut repeater_enclosing, items_log: &mut repeater_items });

        if !changed {
            return;
        }

        // 与 [`Self::apply_table_content_height`] 同理：本路径克隆的是 `ViewInfo.components`，
        // locate 前把布局绑定烘回树（消除重建后埋点 warn），并把 `applied_layout` 缓存记成已应用，
        // 随后的 apply_layout_bindings 同签名跳过重复整树重建。
        Self::resolve_layout_bindings_for_rebuild(view_id, &mut components);

        let anchors = Self::persistent_anchors_for(None, view_id);
        let new_layouts = if anchors.is_empty() {
            huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h)
        } else {
            let (dx, dy, aw, ah) =
                crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
            let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&components, aw.max(1.0) as u32, ah.max(1.0) as u32);
            crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
            l
        };
        // M106·C/D：闸门过了就走增量建件，不过（或增量中途对不上账）就原路整树重建。
        // 两条腿互斥且都收在同一个 `components`/`new_layouts` 上，所以「增量失败回落」是幂等的：
        // 增量档改过的每一张表都在全量档 `clear()` + 全量建件的可覆盖范围内，不存在半增量态。
        // 原 `HYGUI_REPEATER_STRICT=1` 的「闸门短路成永不过」对照通道已固化删除（做成率 0/7、
        // 两档逐帧像素全等，见 [`crate::common::perf::repeater_strict`]），此处恒走闸门分流。
        let strict = crate::common::perf::repeater_strict();
        let plan = if strict { None } else {
            Self::repeater_incremental_plan(RepeaterIncrementalPlanArgs { updates, old_sigs: &old_sigs, old_index: &old_item_index, new_index: &repeater_item_index, enclosing: &repeater_enclosing, state: &repeater_state, components: &components, page_size: Self::count_layouts(&new_layouts) })
        };
        // E 要采的两个数全部落在这行 `perf|repeater.*` 里：**同口径的建件腿墙钟**（两档严格可比）
        // 与三列计数（能直接算出「省下了多少件」）。门关时 `now_opt()` 返回 `None` ⇒ 读数恒 0 且不
        // 多打一行（与 `pump.lag` 同一范式）。
        let leg_start = crate::common::perf::now_opt();
        let (admitted, created, removed, survivor) = match &plan {
            Some(d) => (true, d.created.len(), d.removed.len(), d.survivor.len()),
            None => (false, 0, 0, 0),
        };
        // 落空阶段名（只在 `admitted=true` 且增量没做成时有意义），直接进上面那行 `perf|repeater.*`。
        let mut bail: &'static str = "-";
        let incremental = match plan {
            Some(delta) => match Self::build_widgets_incremental_for_view_sync(view_id, &components, &new_layouts, &delta) {
                Ok(()) => true,
                Err(reason) => {
                    bail = reason;
                    false
                }
            },
            None => false,
        };
        if admitted && !incremental {
            // 闸门放行却没做成：只有可能是 C 自己那几道对账/锁检查落空（不看 HYGUI_PERF 也要能看见）。
            tracing::debug!("repeater.bail: view={view_id} 落空于 {bail}，回落整树重建");
        }
        if !incremental {
            Self::build_widgets_for_view_sync(view_id, &components, &new_layouts);
        }
        // `admitted=true` 却走了 `repeater.full` ⇒ 不是闸门拒的，而是 C 对账落空中途回落（三类分开才能
        // 定位「闸门太严」还是「账算错了」）；`strict=1` 则标明本轮是被环境变量强制退回的对照臂。
        crate::common::perf::mark(
            if incremental { "repeater.incremental" } else { "repeater.full" },
            crate::common::perf::elapsed_us(&leg_start),
            &format!(
                "view={view_id},admitted={admitted},created={created},removed={removed},survivor={survivor},strict={strict},bail={bail}"
            ),
        );

        // 重建已把展开后的 `components` 写回 ViewInfo.components；此处再补写展开记账与反查索引。
        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(vi) = registry.get_mut(view_id) {
            vi.repeater_state = repeater_state;
            vi.repeater_item_index = repeater_item_index;
            vi.repeater_enclosing = repeater_enclosing;
            vi.repeater_items = repeater_items;
        }
    }

    // ==================== GridView 真实件档：注入窗口的重注内核 ====================

    /// 为若干 `delegate-mode: widgets` 的网格**重注可视单元**：按 [`GridView::visible_cells`] 把委托
    /// 模板克隆注入 `GridView` 节点自己的 `children`（紧随 `GridItemLayout` 母版之后），再重排重建。
    ///
    /// 与 [`Self::expand_repeater_content`] 的三点差异，正是「虚拟化」的落点：
    /// - **注入落点是网格自身而不是父容器**：Repeater 是纯结构标签（不建 widget），展开项必须借父
    ///   布局容器的位置；GridView 自己就是一个有矩形的件，注入件是它的直接子件 ⇒ 天然拿到
    ///   `parent_id = 网格 id` 的父链（滚动平移整棵子树、事件冒泡都靠这条链）。
    /// - **只注入可视区间**：Repeater 把 N 项全建出来（所以 128 卡就有 128 份真实件），网格只建
    ///   `visible_cells()` 那十来格 ⇒ 判据 ①「只为可见下标建件」与 ②「滑出即回收」（旧注入件由下面
    ///   的 `retain` 按 `grid-cell` 标记整批摘除）在这里成立。
    /// - **几何来自烘进去的字面量**：`grid-cell: "x,y,w,h"` 由 `cell_rect` 算出，locate 只当哑放位器
    ///   读（见 `calculate_grid_view_layout`），布局层不再抄一份行列算式。
    ///
    /// 锁序：`VIEW_REGISTRY(短读) → widget_registry(短锁) → 放开 → VIEW_REGISTRY(短写) →
    /// widget_registry(短锁)`。`build_widgets_for_view_sync` 必须在**不持**任何 registry 锁时调用；
    /// 回写 `injected_window` 的那把锁排在它之后（函数内部 `drop(view_registry)` 才返回）。
    ///
    /// 对 `pub(crate)` 开放：滚动引发的重注发生在 app 层的事件臂里（`sync_grid_cells` 的出口），
    /// 数据变化引发的重注走本文件的 sync 腿，两条腿共用这一个内核。
    pub(crate) fn expand_grid_content(view_id: ViewId, grid_ids: &[u64]) {
        use crate::component::widget::grid_view::GridView;

        if grid_ids.is_empty() {
            return;
        }

        // ---- 1) 短读锁备齐判据（**不克隆组件树**）----
        // 快路径只要「模板引用了哪些字段 + 行数据 + 上一轮记账」，三样都能借出来算。先克隆整棵树
        // 再判「无事可做」，等于给每轮 sync 白付一次深拷贝（与 Repeater 那边同一条教训）。
        let want: std::collections::HashSet<u64> = grid_ids.iter().copied().collect();
        let (win_w, win_h, old_baked, item_cache, field_cache, widget_registry) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            let Some(vi) = registry.get(view_id) else { return };
            let mut field_cache: HashMap<u64, Vec<String>> = HashMap::new();
            Self::collect_grid_fields(&vi.components, &want, &mut field_cache);
            (
                vi.window_width,
                vi.window_height,
                vi.grid_baked.clone(),
                vi.list_data_cache
                    .iter()
                    .filter(|(gid, _)| want.contains(gid))
                    .map(|(gid, its)| (*gid, its.clone()))
                    .collect::<HashMap<u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>>>(),
                field_cache,
                vi.widget_registry.clone(),
            )
        };

        // ---- 2) 逐网格算计划：可视区间 + 单元矩形 + 变更签名，顺带走「无事可做」快路径 ----
        // 模板根先按**当前树**取出来（`create_widget` 那份 delegate 规则的第二遍读法）：签名字段集
        // 依赖模板里引用了哪些 `{{字段}}`，而这是树上的信息，拿不到 widget 也能算。
        let mut plans: HashMap<u64, GridBakePlan> = HashMap::new();
        // 签名只算一次：第 5 步写回 `grid_baked` 要用同一个值，重算是白付（128 行 × 字段数的字符串拼接）。
        let mut sigs: HashMap<u64, String> = HashMap::new();
        {
            let reg = widget_registry.lock().unwrap();
            for gid in grid_ids {
                let Some(fields) = field_cache.get(gid) else { continue };
                // 没有绑定数据 = 只写了 `item-count` 的静态档位：模板无处烘值。这里**完全不碰**它，
                // widget 侧的 `injected_window` 留在 `None` ⇒ `render` 自动走自绘档，存量写法零回归。
                let Some(items) = item_cache.get(gid) else { continue };
                let Some(ptr) = reg.get(*gid) else { continue };
                let Ok(w) = ptr.lock() else { continue };
                let Some(grid) = w.as_any().downcast_ref::<GridView>() else { continue };
                if !grid.is_widget_delegate() {
                    continue;
                }
                // 注入窗口取**缓冲窗**（可视区 ± `BAKE_BUFFER_ROWS` 行）：跨行滚动落在缓冲里由
                // `GridSyncAction::Translate` 就地平移，不必每跨一行就整树重建一次。
                let win = grid.bake_window();
                let sig = Self::repeater_signature(items.len(), fields, items);
                // 快路径：签名没变、且**已烘窗口覆盖当前可视区** ⇒ 注入件就是这一帧该显示的东西。
                // 判「覆盖」而不是「相等」：烘的是缓冲窗（可视区 ± 2 行），滚进缓冲后窗口自然不再与
                // 可视区同值，但件仍然够用；按相等判会把每次数据回灌都打成一次整树重建。
                // 少了这条，每轮回调收尾的 sync 都要克隆整棵树 + 整树重建（≥5ms），
                // 而其中绝大多数轮次数据与滚动都没动——那正是本次迁移要消灭的地板成本。
                let vis = grid.visible_cells();
                let already = old_baked.get(gid).map(|(_, _, old)| *old == sig).unwrap_or(false)
                    && grid
                        .injected_window()
                        .is_some_and(|(s, e)| vis.start >= s && vis.end <= e);
                if already {
                    continue;
                }
                // 矩形逐格现算（`cell_rect` 已含 `scroll_offset`，与 marker 的口径一致）。
                // 截断到 `items.len()`：可视区间按 `item_count` 算，缓存与它同一次写入，正常情况下
                // 不会截到；真截到了（缓存滞后一轮）也只少画一格，比拿 `None` 项去烘出 `$name` 字面量好。
                let rects = (win.start..win.end)
                    .take(items.len())
                    .map(|i| grid.cell_rect(i))
                    .collect();
                sigs.insert(*gid, sig);
                plans.insert(*gid, (win.start, win.end, rects, items.clone()));
            }
        }
        if plans.is_empty() {
            return;
        }

        // ---- 2b) 短读锁克隆组件树：只有真需要重注的轮次才付这笔深拷贝 ----
        let mut components = {
            let registry = VIEW_REGISTRY.read().unwrap();
            let Some(vi) = registry.get(view_id) else { return };
            vi.components.clone()
        };

        // ---- 3) 改树：摘旧注入件 → 克隆 + 换发 id + 烘值 + 写 marker → 紧随母版 splice ----
        let mut changed = false;
        let mut grid_item_index: HashMap<u64, (u64, usize)> = HashMap::new();
        let mut landed: std::collections::HashSet<u64> = std::collections::HashSet::new();
        Self::expand_grids_in(
            &mut components,
            &plans,
            &mut grid_item_index,
            &mut landed,
            &mut changed,
        );

        // 树里找不到某个网格节点（例如同名 id 被宿主内层件占用）：它每帧都会要重注，而这里每次都是
        // 空转。就地把它退回自绘档并提示一次——**必须落档位**，否则「每帧一次整树克隆」静默常驻。
        if landed.len() != plans.len() {
            let missing: Vec<u64> = plans.keys().copied().filter(|id| !landed.contains(id)).collect();
            static GRID_ORPHAN_WARNED: std::sync::Once = std::sync::Once::new();
            GRID_ORPHAN_WARNED.call_once(|| {
                tracing::warn!(
                    "GridView 真实件档（delegate-mode: widgets）未能在组件树里定位到网格节点（view={view_id}）：\
                     该网格已退回自绘档；请确认它没有嵌在 ScrollView / Dialog / Tab / Splitter 等宿主自持容器里。"
                );
            });
            let reg = widget_registry.lock().unwrap();
            for id in missing {
                if let Some(ptr) = reg.get(id)
                    && let Ok(mut w) = ptr.lock()
                        && let Some(grid) = w.as_any_mut().downcast_mut::<GridView>() {
                            grid.set_delegate_mode(crate::component::widget::grid_view::DelegateMode::Draw);
                        }
            }
        }
        if !changed {
            return;
        }

        // 与 [`Self::apply_table_content_height`] 同理：克隆树在 locate 前烘布局绑定，
        // 并把 `applied_layout` 缓存记成已应用（同签名跳过后续 apply 的重复整树重建）。
        Self::resolve_layout_bindings_for_rebuild(view_id, &mut components);

        // ---- 4) 重排 + 整树重建（口径与 expand_repeater_content 逐字相同：常驻锚点要内缩）----
        let anchors = Self::persistent_anchors_for(None, view_id);
        let new_layouts = if anchors.is_empty() {
            huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h)
        } else {
            let (dx, dy, aw, ah) =
                crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
            let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&components, aw.max(1.0) as u32, ah.max(1.0) as u32);
            crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
            l
        };
        Self::build_widgets_for_view_sync(view_id, &components, &new_layouts);

        // ---- 5) 写注入账（`grid_baked` 跨重建存活，是快路径的唯一判据来源）----
        {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            if let Some(vi) = registry.get_mut(view_id) {
                for (gid, (start, end, _, _)) in &plans {
                    // 签名沿用第 2 步算好的那份：同一批 items、同一份字段表，重算只会得到同一个串。
                    let Some(sig) = sigs.get(gid) else { continue };
                    vi.grid_baked.insert(*gid, (*start, *end, sig.clone()));
                }
                vi.grid_item_index = grid_item_index;
            }
        }

        // ---- 6) 回写新实例的注入窗口 ----
        // 排在 `build_widgets_for_view_sync` **之后**：那里面把 `injected_window` 随旧实例一起丢了，
        // 且它内部已按第 3 步抓到的偏移 `restore_scroll_offsets` 过，此刻的 `scroll_offset` 才与
        // marker 烘进去的落位同源（`set_baked_window` 会把区间与偏移一起记账）。
        {
            let reg = widget_registry.lock().unwrap();
            for (gid, (start, end, _, _)) in &plans {
                if let Some(ptr) = reg.get(*gid)
                    && let Ok(mut w) = ptr.lock()
                        && let Some(grid) = w.as_any_mut().downcast_mut::<GridView>() {
                            grid.set_baked_window(*start, *end);
                        }
            }
        }
    }

    /// 为每个待注入网格取出它的**委托模板引用了哪些字段**：与 `create_widget("GridView")` 取 delegate
    /// 逐字同规则（母版有子节点取第一个，否则取母版自身），语义与 [`Self::collect_grid_templates`]
    /// 相同，但**只读不克隆**——快路径要在克隆整棵树之前先算出变更签名。
    ///
    /// 命中网格后**不下探**：网格的 children 里除了母版就是上一轮的注入件，下探只会把注入件里的
    /// 同名标签误当成模板（表现为「卡片里再套一张卡片」）。
    ///
    /// 找不到 `GridItemLayout` 母版时**不登记**：与旧口径一致（没有母版就无从烘值），
    /// 若登记成空字段表，网格会每轮都被判「签名变了」而反复重注。
    fn collect_grid_fields(
        nodes: &[Component],
        want: &std::collections::HashSet<u64>,
        out: &mut HashMap<u64, Vec<String>>,
    ) {
        use crate::component::widget::repeater as repeater_mod;

        for node in nodes {
            if node.tag == "GridView" {
                if want.contains(&node.id)
                    && let Some(master) = node.children.iter().find(|c| c.tag == "GridItemLayout") {
                        let tpl = master.children.first().unwrap_or(master);
                        out.insert(node.id, repeater_mod::collect_template_fields(std::slice::from_ref(tpl)));
                    }
                continue;
            }
            if !node.children.is_empty() {
                Self::collect_grid_fields(&node.children, want, out);
            }
        }
    }

    /// [`Self::expand_grid_content`] 的改树递归体。摘旧注入件的判据是**有没有 `grid-cell` 标记**，
    /// 不看标签、不看 id：注入件的标签就是模板根的标签（可能任意），而 id 每轮都换发新的。
    fn expand_grids_in(
        nodes: &mut [Component],
        plans: &HashMap<u64, GridBakePlan>,
        index_map: &mut HashMap<u64, (u64, usize)>,
        landed: &mut std::collections::HashSet<u64>,
        changed: &mut bool,
    ) {
        use crate::component::widget::repeater as repeater_mod;
        use huiyu_gui_ui::tree::tokenizer::{
            bake_cell_marker, cell_marker_of, GRID_CELL_MARKER, GRID_ITEM_INDEX_ATTR,
        };

        for node in nodes.iter_mut() {
            if node.tag == "GridView" {
                let Some((start, end, rects, items)) = plans.get(&node.id) else {
                    continue;
                };
                landed.insert(node.id);
                let gid = node.id;
                let win_start = *start;

                // 1. 摘掉上一轮的注入单元。母版没有 `grid-cell` ⇒ 必然留下，故无需先记下它再恢复。
                node.children.retain(|c| cell_marker_of(c).is_none());
                // 2. 本网格旧的反查登记整条作废：注入件已换发新 id，留着就是永不回收的堆积
                //    （滚动一行就攒几十个死条目，且「点到已销毁的件」还能查出旧下标）。
                index_map.retain(|_, v| v.0 != gid);

                // 3. 取模板母版。没写 `GridItemLayout` ⇒ 没东西可克隆，上一步的摘除已生效，
                //    本帧表现为空网格而不是残影。
                let Some(master_pos) = node.children.iter().position(|c| c.tag == "GridItemLayout") else {
                    *changed = true;
                    continue;
                };
                let master = &node.children[master_pos];
                let mut tpl = master.children.first().cloned().unwrap_or_else(|| master.clone());
                // 母版本身就是模板根时（`GridItemLayout { }` 没写内层容器）**必须换标签**：
                // `GridItemLayout` 是纯结构标签——`create_widget` 没有它的分支、两条主递归各有它的
                // 跳过臂。照原样注入就成了「有 layout、无 widget」，渲染侧落 `render_default`
                // 画出含标签名的深灰幽灵块（与当年 TabTemplate 那次真机缺陷同形）。
                // 换成中性的 `VLayout`：会建 widget、会画自身背景，与 draw 档「空母版本来就啥也不画」
                // 相比只会更符合预期。
                if tpl.tag == "GridItemLayout" {
                    tpl.tag = "VLayout".to_string();
                }

                // 4. 逐单元 clone + 换发新 id + 烘当前项值 + 写几何标记。
                //    `assign_new_ids` 是硬要求：`widget id == Component.id == LayoutResult.id` 是同一把
                //    尺，同页 N 份克隆共用一个 id 会互相顶掉注册表条目（只有最后一份能命中）。
                let mut injected = Vec::with_capacity(rects.len());
                for (slot, (cx, cy, cw, ch)) in rects.iter().enumerate() {
                    let i = win_start + slot;
                    let Some(item) = items.get(i) else { break };
                    let mut cell = tpl.clone();
                    cell.assign_new_ids();
                    repeater_mod::bake_component(&mut cell, item.as_ref(), i);
                    cell.attributes.insert(
                        GRID_CELL_MARKER.to_string(),
                        AttrValue::String(bake_cell_marker(*cx, *cy, *cw, *ch)),
                    );
                    cell.attributes.insert(
                        GRID_ITEM_INDEX_ATTR.to_string(),
                        AttrValue::Number(i as f32, None),
                    );
                    Self::collect_ids_into(&cell, gid, i, index_map);
                    injected.push(cell);
                }

                // 5. 紧随母版一次性 splice（逐条 `insert` 是 O(格数²) 的连续搬移，同 Repeater 的教训）。
                let at = (master_pos + 1).min(node.children.len());
                let count = injected.len();
                node.children.splice(at..at, injected);
                debug_assert!(win_start + count <= *end, "注入条数不该越过可视区间");
                *changed = true;
                // 注入件内部不再下探（同 collect_grid_templates 的口径）。
                continue;
            }
            if !node.children.is_empty() {
                Self::expand_grids_in(&mut node.children, plans, index_map, landed, changed);
            }
        }
    }

    // ==================== ：Loader 动态装载与按需实例化 ====================
    //
    // 分工（与 Repeater 的 `expand_repeater_content` 同构，一段决定拆成四步，每步只碰一把锁）：
    //   sync_loaders        评出期望态 → 决定「挂哪份 / 撤掉 / 还在途」
    //   spawn_loader_load   有调度平台时把读片段挪到后台段，结果经 UiMessage 回投
    //   apply_loader_changes把决定写进 DSL 树 → 重排重建 → 写装载账
    //   apply_loader_loaded 回投落地（UI 泵臂调用），复用同一条改树通路
    // 之所以必须拆：`build_widgets_for_view_sync` 会 `try_lock` 视图自身的 `view_ref` 做运行期
    // 回注，持着同一把锁进来就会让它的回注阶段被静默跳过（那条口径）。

    /// **装载/卸载一轮**（-L5）：按当前模型评出每个 `Loader` 的期望态，把差异落成改树。
    ///
    /// `rebuild` 开关只为消掉「导航被重做两遍」：
    /// - `true`（回调收尾那条路）：本函数自己 `locate` + [`Self::build_widgets_for_view_sync`]；
    /// - `false`（[`Self::build_view_content_with_persistent_inset`] 那条路）：那里紧接着就用改好的
    ///   树做「内缩 + 重建」，此处只把树写回去——同一份活干两遍既是白付，又会把一次导航放大成
    ///   两次整树重建（口径与 [`Self::apply_rail_visible_expr`]「只登记门控、不重排」完全同源）。
    ///
    /// 锁序全程为 `VIEW_REGISTRY(短读) → view_ref(求值, 放开) → 后台读片段 → VIEW_REGISTRY(短写)`，
    /// **装载期间不持** VIEW_REGISTRY 读锁（判据 L3）。
    ///
    /// 无 [`TaskOps`](crate::platform::TaskOps) 槽位的端（Web 单线程、core 无头测试）按
    /// [`crate::app::background_task`] 的既有口径**就地同步**装载并留一条 warn，行为等价、
    /// 不分两套语义——这条回落分支也正是无头判据 1-5 的执行通路。
    pub(crate) async fn sync_loaders(view_id: ViewId, rebuild: bool) {
        use crate::component::widget::loader::{
            self, ActiveDecl, LoaderSettled, SourceDecl, MAX_LOADER_DEPTH,
        };

        // 1) 短读锁取快照。绝大多数页面没有 Loader ⇒ 借用式早退，**不克隆**整棵 DSL 树
        //    （本函数每轮回调收尾都会跑，克隆一份页面树当值与改造前的「派发前整表克隆」同罪）。
        let (view_ref, components, settled, pending) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            let Some(vi) = registry.get(view_id) else { return };
            if !loader::tree_contains_loader(&vi.components) {
                if vi.loader_settled.is_empty() && vi.loader_pending.is_empty() {
                    return;
                }
                // 热重载把最后一个 Loader 整条删掉了 ⇒ 残账必须跟着清，否则表大小不再
                // 等于「活跃 Loader 数」（判据 2 的反向销毁正是查这个）。
                drop(registry);
                let mut registry = VIEW_REGISTRY.write().unwrap();
                if let Some(vi) = registry.get_mut(view_id) {
                    vi.loader_settled.clear();
                    vi.loader_pending.clear();
                }
                return;
            }
            (
                vi.view_ref.clone(),
                vi.components.clone(),
                vi.loader_settled.clone(),
                vi.loader_pending.clone(),
            )
        };

        let mut nodes = Vec::new();
        loader::collect_loader_nodes(&components, &mut nodes);
        let background = crate::platform::has_task_ops() && crate::common::task::supports_background_thread();

        // 2) 求值段：视图锁**只包住求值**，出了这个块就放开。全是字面量声明时连锁都不碰
        //    ——静态写法的 Loader 不产生任何视图锁流量。
        let (changes, spawn, failed) = {
            let need_view = nodes.iter().any(|n| {
                matches!(n.decl.active, ActiveDecl::Binding(_))
                    || matches!(n.decl.source, Some(SourceDecl::Binding(_)))
            });
            let view_guard = if need_view {
                view_ref.as_ref().and_then(|r| Self::lock_for_resync(r))
            } else {
                None
            };
            let eval = |expr: &str| -> Option<String> {
                match &view_guard {
                    Some(view) => Self::eval_binding_expr(&***view, expr),
                    // 视图句柄不可得（未注册/被回调持着）⇒ 按「求值失败」走冻结档，绝不猜。
                    None => None,
                }
            };
            let mut changes: Vec<LoaderChange> = Vec::new();
            let mut spawn: Vec<(u64, String)> = Vec::new();
            let mut failed: Vec<(u64, String)> = Vec::new();

            for node in &nodes {
                let was_mounted: Option<String> = match settled.get(&node.id) {
                    Some(LoaderSettled::Mounted(src)) => Some(src.clone()),
                    _ => None,
                };
                // `active`：没写 = 装载；求值失败 ⇒ **冻结**在上一轮的结论（宁可不作为，
                // 也不要因为一次表达式报错就把已挂的界面收掉）。
                let active = match &node.decl.active {
                    ActiveDecl::Default => true,
                    ActiveDecl::Literal(enabled) => *enabled,
                    ActiveDecl::Binding(expr) => match eval(expr) {
                        Some(text) => huiyu_gui_ui::tree::interp::truth_of_text(&text),
                        None => was_mounted.is_some(),
                    },
                };
                if !active {
                    if was_mounted.is_some() {
                        changes.push(LoaderChange {
                            id: node.id,
                            outcome: LoaderOutcome::Unmount,
                            nodes: Vec::new(),
                            on_loaded: None,
                            on_unloaded: node.decl.on_unloaded.clone(),
                        });
                    }
                    continue;
                }
                let Some(decl_source) = node.decl.source.as_ref() else {
                    // 没写 source：工厂臂已按「缺 source」去重告警过一次，这里只保持占位、不重复刷屏。
                    continue;
                };
                let source = match decl_source {
                    SourceDecl::Literal(path) => path.trim().to_string(),
                    SourceDecl::Binding(expr) => if let Some(value) = eval(expr) { value.trim().to_string() } else {
                        loader::warn_loader_once(
                            &format!("source-unresolved:{expr}"),
                            &format!(
                                "Loader(id={}) 的 `source` 绑定 `{expr}` 求值失败，本轮保持上一轮装载态（不猜路径）",
                                node.id
                            ),
                        );
                        continue;
                    },
                };
                if source.is_empty() {
                    loader::warn_loader_once(
                        &format!("source-empty:{}", node.id),
                        &format!("Loader(id={}) 的 source 求值为空串，这块保留占位尺寸、不装载", node.id),
                    );
                    continue;
                }
                // 循环防护：本条 Loader 的祖先装载链里已经出现过这一份 ⇒ 片段互相指回，拒挂。
                // （A→B→A 会在第三轮被同一条规则抓住：链里已经攒下了 A。）
                if node.ancestors.iter().any(|anc| anc == &source) {
                    loader::warn_loader_once(
                        &format!("self-reference:{source}"),
                        &format!(
                            "Loader(id={}) 的 source `{source}` 已在祖先装载链里（片段互相指回），本轮拒绝挂载",
                            node.id
                        ),
                    );
                    continue;
                }
                if node.depth >= MAX_LOADER_DEPTH {
                    loader::warn_loader_once(
                        &format!("too-deep:{MAX_LOADER_DEPTH}"),
                        &format!(
                            "Loader 嵌套装载深度已达上限 {MAX_LOADER_DEPTH}（id={} source=`{source}`），停止挂载；请检查片段是否层层互引",
                            node.id
                        ),
                    );
                    continue;
                }
                match settled.get(&node.id) {
                    // 同源已挂 ⇒ 幂等零动作（跨整树重建存活的就是这条判据）。
                    Some(LoaderSettled::Mounted(done)) if *done == source => continue,
                    // 同一个坏源 ⇒ 不再重复读盘、不再刷日志（判据 5）。换源才会再试。
                    Some(LoaderSettled::Failed(done)) if *done == source => continue,
                    _ => {}
                }
                if pending.get(&node.id).map(String::as_str) == Some(source.as_str()) {
                    // 这一份已在途：等回投，不重复发起（否则一次回调点出 N 份后台读盘）。
                    continue;
                }
                if background {
                    spawn.push((node.id, source));
                } else {
                    match loader::load_fragment(&source) {
                        Ok(frag) => changes.push(LoaderChange {
                            id: node.id,
                            outcome: LoaderOutcome::Mount { source },
                            nodes: frag,
                            on_loaded: node.decl.on_loaded.clone(),
                            on_unloaded: None,
                        }),
                        Err(err) => {
                            loader::warn_loader_once(
                                &format!("load-failed:{source}"),
                                &format!(
                                    "Loader(id={}) 装载 `{source}` 失败：{err}；这块保留占位尺寸，同一个坏源不会再重试",
                                    node.id
                                ),
                            );
                            if was_mounted.is_some() {
                                // 旧内容必须撤（见 `LoaderOutcome::Failed` 的半旧值口径）；
                                // 没挂过时不产生决定，只由下面的 `failed` 落一条账。
                                changes.push(LoaderChange {
                                    id: node.id,
                                    outcome: LoaderOutcome::Failed { source: source.clone() },
                                    nodes: Vec::new(),
                                    on_loaded: None,
                                    on_unloaded: node.decl.on_unloaded.clone(),
                                });
                            }
                            failed.push((node.id, source));
                        }
                    }
                }
            }
            // 求值段到此为止：显式放开视图锁，出了这个块就不再接触模型（改树只走注册表锁）。
            drop(view_guard);
            (changes, spawn, failed)
        };

        // 3) 在途登记与失败落账（短写锁，锁内**不**投递、**不**改树）。
        if !spawn.is_empty() || !failed.is_empty() {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            if let Some(vi) = registry.get_mut(view_id) {
                for (id, source) in &spawn {
                    vi.loader_pending.insert(*id, source.clone());
                }
                for (id, source) in &failed {
                    vi.loader_pending.remove(id);
                    vi.loader_settled.insert(*id, LoaderSettled::Failed(source.clone()));
                }
            }
        }
        // **先登记再投递**：反过来会出现「结果先到、登记后写」⇒ 回投被当成不期待而整包丢弃。
        // 后台段读到的字节最终只经 [`Self::apply_loader_loaded`] 落地，挂载一律回到主线程（L3）。
        if background {
            for (id, source) in spawn {
                Self::spawn_loader_load(view_id, id, source);
            }
        }

        // 4) 落地 + 回调 + 剪枝。
        let applied = Self::apply_loader_changes(view_id, changes, rebuild);
        // **异步递归的打断点**（E0733）：`dispatch_named_callback → CallbackScheduler::run_one →
        // callback_pump::run_round → sync_loaders → fire_loader_callbacks → dispatch_named_callback`
        // 构成一条异步调用环，编译器无法定出 future 尺寸 ⇒ 必须在环上某处 `Box::pin`。
        // 选这里而不是选 `dispatch_named_callback`：那一处是全仓回调派发的共用入口，
        // 为一条新组件改它会把盒装成本摊到所有回调上；此处只在「本轮真的落地了装载决定」时才付费。
        Box::pin(Self::fire_loader_callbacks(view_id, &applied)).await;
        // 账目只按**当前树里还活着的 Loader id** 保留：热重载删掉整条 Loader 之后不留残账，
        // `loader_settled`/`loader_pending` 的大小因此恒等于活跃 Loader 数（判据 2、5）。
        let alive: HashSet<u64> = nodes.iter().map(|n| n.id).collect();
        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(vi) = registry.get_mut(view_id) {
            vi.loader_settled.retain(|id, _| alive.contains(id));
            vi.loader_pending.retain(|id, _| alive.contains(id));
        }
    }

    /// 把一轮装载决定写进 DSL 树，并按 `rebuild` 决定是否立刻重排重建。
    ///
    /// 返回**真正落地**的那些决定（树里已找不到对应 Loader 节点的会被丢弃），调用方据此派回调。
    ///
    /// 三处细节都是判据级：
    /// 1. **id 换发只在撞号时**：同一份片段被两个 Loader 各挂一次时，第二次拿到的是解析缓存里
    ///    **同一批 id** ⇒ 必撞 ⇒ 换发；反之卸载再挂回同一份则**保留原 id**，
    ///    于是按 id 登记的事件回调、聚焦、增量脏件不至于整批错位（判据 3「ids 复用」）。
    ///    换发之前先把**本条 Loader 自己的旧内容** id 从宿主集合里摘掉，否则这条复用永远不成立。
    /// 2. **死 id 摘除**：卸载/换源/失败被打死的子树 id 要从 `layout_bindings` 里 `retain` 掉并
    ///    让派生索引作废——[`Self::build_widgets_for_view_sync`] 会重建 `attr_bindings` /
    ///    `widget_registry` / `callback_handlers`，却**不清** `layout_bindings`（它跨重建保留）。
    ///    不摘就是「1000 次装卸后这张表只增不减」， 的三表同步摘除正是要防这个（判据 2）。
    ///    先例见 `UpdateRegion` 泵臂里的同名 `retain`。
    /// 3. `rebuild = false` 只回写 `vi.components`，把重排留给调用方（见 [`Self::sync_loaders`] 文档）。
    fn apply_loader_changes(view_id: ViewId, changes: Vec<LoaderChange>, rebuild: bool) -> Vec<LoaderChange> {
        use crate::component::widget::loader::{self, LoaderSettled};

        if changes.is_empty() {
            return changes;
        }
        let (mut components, win_w, win_h) = {
            let registry = VIEW_REGISTRY.read().unwrap();
            match registry.get(view_id) {
                Some(vi) => (vi.components.clone(), vi.window_width, vi.window_height),
                None => return Vec::new(),
            }
        };
        // 宿主现有全部组件 id（含已挂片段）：片段撞号时据此换发。
        let mut host_ids: HashSet<u64> = HashSet::new();
        loader::collect_subtree_ids(&components, &mut host_ids);
        // 本轮被打死的旧子树 id（卸载 / 换源 / 失败三条路径都会）。
        let mut dead_ids: HashSet<u64> = HashSet::new();
        let mut applied: Vec<LoaderChange> = Vec::new();

        for mut change in changes {
            let Some(slot) = Self::find_loader_slot(&mut components, change.id) else {
                // 树里已经没有这个 Loader（热重载删了它）⇒ 本轮不动；尾部的剪枝会把账摘掉。
                continue;
            };
            let mut old_ids: HashSet<u64> = HashSet::new();
            loader::collect_subtree_ids(&slot.children, &mut old_ids);
            dead_ids.extend(old_ids.iter().copied());
            host_ids.retain(|id| !old_ids.contains(id));

            match &change.outcome {
                LoaderOutcome::Mount { .. } => {
                    let mut frag = std::mem::take(&mut change.nodes);
                    let mut frag_ids: HashSet<u64> = HashSet::new();
                    loader::collect_subtree_ids(&frag, &mut frag_ids);
                    if frag_ids.iter().any(|id| host_ids.contains(id)) {
                        for node in &mut frag {
                            node.assign_new_ids();
                        }
                        frag_ids.clear();
                        loader::collect_subtree_ids(&frag, &mut frag_ids);
                    }
                    host_ids.extend(frag_ids.iter().copied());
                    slot.children = frag;
                }
                LoaderOutcome::Unmount | LoaderOutcome::Failed { .. } => {
                    slot.children.clear();
                }
            }
            applied.push(change);
        }

        if applied.is_empty() {
            return applied;
        }

        if rebuild {
            // 与 resize / Repeater / Table 同口径：有常驻锚点时按合成可用区内缩再平移，
            // 否则装载一次就把内容拽回 x=0 盖住停靠侧的 rail。
            let anchors = Self::persistent_anchors_for(None, view_id);
            let new_layouts = if anchors.is_empty() {
                huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h)
            } else {
                let (dx, dy, aw, ah) =
                    crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
                let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&components, aw.max(1.0) as u32, ah.max(1.0) as u32);
                crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
                l
            };
            Self::build_widgets_for_view_sync(view_id, &components, &new_layouts);
        } else {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            if let Some(vi) = registry.get_mut(view_id) {
                vi.components = components;
            }
        }

        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(vi) = registry.get_mut(view_id) {
            for change in &applied {
                vi.loader_pending.remove(&change.id);
                match &change.outcome {
                    LoaderOutcome::Mount { source } => {
                        vi.loader_settled.insert(change.id, LoaderSettled::Mounted(source.clone()));
                    }
                    LoaderOutcome::Unmount => {
                        vi.loader_settled.remove(&change.id);
                    }
                    LoaderOutcome::Failed { source } => {
                        vi.loader_settled.insert(change.id, LoaderSettled::Failed(source.clone()));
                    }
                }
            }
            if !dead_ids.is_empty() {
                vi.layout_bindings.retain(|wid, _| !dead_ids.contains(wid));
                vi.invalidate_attr_index();
            }
        }
        applied
    }

    /// 在 `nodes` 这一层递归找到 id 匹配的那个 Loader 节点并返回其可变引用。
    fn find_loader_slot(nodes: &mut [Component], id: u64) -> Option<&mut Component> {
        use crate::component::widget::loader;
        for node in nodes.iter_mut() {
            if node.id == id && loader::is_loader(node) {
                return Some(node);
            }
            if let Some(found) = Self::find_loader_slot(&mut node.children, id) {
                return Some(found);
            }
        }
        None
    }

    /// 派发本轮落地的装载/卸载回调。
    ///
    /// **不新造事件类型**：`on-loaded` / `on-unloaded` 沿用既有 `#[callback]` 名字派发，事件类型取
    /// [`EventType::VisibleChange`]（「这块界面出现了/消失了」正是它本义），`widget_id` 传 Loader
    /// 自身 id ⇒ 回调里按 id 反查是哪一块。
    ///
    /// 从回调收尾（`callback_pump::run_round`）里调用是安全的：[`Self::dispatch_named_callback`]
    /// 有 TaskOps 时只把这一笔排进该视图的 FIFO、不递归执行。
    async fn fire_loader_callbacks(view_id: ViewId, applied: &[LoaderChange]) {
        for change in applied {
            for handler in [change.on_loaded.as_deref(), change.on_unloaded.as_deref()] {
                let Some(handler) = handler else { continue };
                Self::dispatch_named_callback(
                    view_id,
                    handler,
                    Event::new(EventType::VisibleChange, change.id),
                )
                .await;
            }
        }
    }

    /// 后台段读片段，结果经 [`Self::post_loader_loaded`] 回投 UI 泵。
    ///
    /// 投递失败（TaskOps 槽位运行期消失）时**摘回在途登记**：不摘则该 id 永远停在「仍在期待」上，
    /// 之后同一个 source 再也不会重试——形态与 [`crate::app::background_task`] 里
    /// `spawn_ui` 失败分支的 `retire` 完全一致（那边不摘就会永远等不到 done）。
    ///
    /// 后台段只跑 [`loader::load_fragment`]（读字节 + 解析 DSL，纯 CPU/IO、无平台句柄），
    /// panic 由 [`crate::common::task::run_blocking`] 折成 `Err` 带出，UI 线程不受影响。
    fn spawn_loader_load(view_id: ViewId, loader_id: u64, source: String) {
        use crate::component::widget::loader;
        let read_source = source.clone();
        let future = async move {
            let outcome = crate::common::task::run_blocking(move || loader::load_fragment(&read_source)).await;
            let (nodes, error) = match outcome {
                Ok(Ok(nodes)) => (Some(nodes), None),
                Ok(Err(err)) => (None, Some(err)),
                Err(panic) => (None, Some(panic.message)),
            };
            Self::post_loader_loaded(view_id, loader_id, source, nodes, error);
        };
        if crate::platform::spawn_ui(std::boxed::Box::pin(future)) {
            return;
        }
        tracing::error!("Loader: spawn_ui 投递失败（TaskOps 槽位在运行期消失），loader={loader_id} 的装载请求被丢弃");
        let mut registry = VIEW_REGISTRY.write().unwrap();
        if let Some(vi) = registry.get_mut(view_id) {
            vi.loader_pending.remove(&loader_id);
        }
    }

    /// 回投入口：把装载结果投进 UI 泵（本函数可能在**任意线程**被调用，只碰 `UnboundedSender`，
    /// 不取任何视图锁——那才是跨线程死锁的真正来源，口径同 `background_task::post_to_pump`）。
    fn post_loader_loaded(
        view_id: ViewId,
        loader_id: u64,
        source: String,
        nodes: Option<Vec<Component>>,
        error: Option<String>,
    ) {
        match crate::app::app::Application::get_ui_sender() {
            Some(sender) => {
                if sender
                    .send(crate::event::UiMessage::LoaderLoaded { view_id, loader_id, source, nodes, error })
                    .is_err()
                {
                    tracing::error!("Loader: UI 消息通道已关闭，loader={loader_id} 的装载结果不会落地");
                }
            }
            None => {
                tracing::error!("Loader: 无 UI 消息泵（Application 未运行），loader={loader_id} 的装载结果无法回投");
            }
        }
    }

    /// 回投落地（UI 泵臂调用， 的后半程）：认领在途登记 → 改树重建 → 派 `on-loaded`。
    ///
    /// **不复核模型**是刻意的：判据只有两条——「还在不在期待」（`loader_pending` 里这条 id 的
    /// 来源串是否就是本次回投那一份）与「同源是否已经挂上」。回调期间模型又变了几轮都不要紧：
    /// 结果照挂，随后 `sync_loaders` 会按最新模型把它换成该挂的那一份（不 ping-pong，因为
    /// 每一步都由 pending 表单向认领，不存在两条在途互相顶掉）。
    /// 反过来，若在这里 await 视图锁去读模型，UI 泵就正面撞上了回调持锁——那正是停摆的形态。
    ///
    /// 返回 `true` = 本轮真的挂上了内容（泵臂据此请求一次脏区渲染）。
    pub(crate) async fn apply_loader_loaded(
        view_id: ViewId,
        loader_id: u64,
        source: String,
        nodes: Option<Vec<Component>>,
        error: Option<String>,
    ) -> bool {
        use crate::component::widget::loader;

        let change = {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            let Some(vi) = registry.get_mut(view_id) else { return false };
            // ① 还在不在期待：id 不在、或来源串不是当次发起那一份 ⇒ 整包丢弃（已被卸载/被换源取代）。
            if vi.loader_pending.get(&loader_id).map(String::as_str) != Some(source.as_str()) {
                return false;
            }
            let settled = vi.loader_settled.get(&loader_id).cloned();
            vi.loader_pending.remove(&loader_id);
            let was_mounted = matches!(settled, Some(loader::LoaderSettled::Mounted(_)));
            match nodes {
                None => {
                    let err = error.unwrap_or_else(|| "未知错误".to_string());
                    loader::warn_loader_once(
                        &format!("load-failed:{source}"),
                        &format!(
                            "Loader(id={loader_id}) 装载 `{source}` 失败：{err}；这块保留占位尺寸，同一个坏源不会再重试"
                        ),
                    );
                    // 失败也要落账（下面 `Failed` 分支会写），并把上一轮还挂着的内容撤掉：
                    // 留着就是「屏幕显示上一份、账上写这一份」的半旧态。
                    let on_unloaded = if was_mounted {
                        let mut found = None;
                        let mut all = Vec::new();
                        loader::collect_loader_nodes(&vi.components, &mut all);
                        if let Some(n) = all.into_iter().find(|n| n.id == loader_id) {
                            found = n.decl.on_unloaded;
                        }
                        found
                    } else {
                        None
                    };
                    Some(LoaderChange {
                        id: loader_id,
                        outcome: LoaderOutcome::Failed { source },
                        nodes: Vec::new(),
                        on_loaded: None,
                        on_unloaded,
                    })
                }
                Some(frag) => {
                    // ② 同源重复回投 ⇒ 丢弃（换源期间旧结果照挂，由下一轮 sync_loaders 收敛）。
                    if matches!(&settled, Some(loader::LoaderSettled::Mounted(done)) if *done == source) {
                        return false;
                    }
                    let mut on_loaded = None;
                    let mut all = Vec::new();
                    loader::collect_loader_nodes(&vi.components, &mut all);
                    if let Some(n) = all.into_iter().find(|n| n.id == loader_id) {
                        on_loaded = n.decl.on_loaded;
                    }
                    Some(LoaderChange {
                        id: loader_id,
                        outcome: LoaderOutcome::Mount { source },
                        nodes: frag,
                        on_loaded,
                        on_unloaded: None,
                    })
                }
            }
        };
        let Some(change) = change else { return false };
        // 回投落地一律重建（本函数就是「装载完成」这件事的唯一现场，没有人会紧接着再重排一次）。
        let applied = Self::apply_loader_changes(view_id, vec![change], true);
        let mounted = matches!(
            applied.first().map(|c| &c.outcome),
            Some(LoaderOutcome::Mount { .. })
        );
        Self::fire_loader_callbacks(view_id, &applied).await;
        mounted
    }

    /// 解析一个 Repeater 节点本轮的数据项（顶层/内层双轨）。
    ///
    /// - 顶层（[`ItemSource::View`]）：按源组件 id 从 `update_map` 取预取的视图 `Vec` 数据。
    /// - 内层（[`ItemSource::Outer`]）：读 `model` 字段名后调外层当前项的 `get_field_items` 就地取子列表。
    fn resolve_items(
        node: &Component,
        source: &ItemSource,
    ) -> Option<Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>> {
        use crate::component::widget::repeater as repeater_mod;
        match source {
            ItemSource::View(map) => map.get(&node.id).map(|slice| slice.to_vec()),
            ItemSource::Outer(outer) => {
                let field = repeater_mod::repeater_model_field(node)?;
                let boxes = outer.get_field_items(&field)?;
                Some(boxes.into_iter().map(std::sync::Arc::from).collect())
            }
        }
    }

    /// 在 `children` 这一层递归查找 Repeater 节点并就地展开（支持任意深度嵌套）：
    /// - 命中的 Repeater：解析本轮数据（`resolve_items`）后，按项克隆/烘值注入、登记 `index_map`，
    ///   并**逐槽以 [`ItemSource::Outer`]、`depth + 1` 递归下探其注入节点的子树**展开内层 Repeater。
    /// - 其余子节点：以**同一 `source`** 下探其子树（同一数据作用域内找更内层 Repeater）。
    ///
    /// `parent_tag` 供非布局父容器告警。`depth` 为当前 Repeater 嵌套深度（顶层为 0）。
    /// `enclosing` 为本层直接外层 Repeater 的 (rid, item_index)（顶层为 `None`），用于记录
    /// 本层命中的 Repeater → 外层归属（写入 `enclosing_map`）。
    ///
    /// 增量策略：顶层保留既有 `repeater_state` 记账与按 index 的骨架复用；**无嵌套**时启用
    /// `already_built` 快路径。含内层 Repeater 时顶层强制重建（仅复用外层骨架保号），内层则每次
    /// 全新换发 id、不做 state 记账（v1）。静态模板深度有限，`depth` 上限仅作异常兜底。
    fn expand_repeaters_in(args: ExpandRepeatersInArgs<'_>) {
    let ExpandRepeatersInArgs { children, source, repeater_state, parent_tag, depth, enclosing, changed, index_map, enclosing_map, items_log } = args;
        use crate::component::widget::repeater as repeater_mod;

        // 深度上限保护：静态模板深度有限、正常必然终止；异常自引用模板据此兜底。
        const MAX_DEPTH: usize = 32;
        if depth > MAX_DEPTH {
            tracing::error!("Repeater 嵌套深度超过上限 {}，停止下探（疑似模板自引用）", MAX_DEPTH);
            return;
        }

        let mut idx = 0usize;
        while idx < children.len() {
            if children[idx].tag == "Repeater" {
                let rid = children[idx].id;
                // 记录本 Repeater 的直接外层归属（顶层 enclosing=None）。
                if let Some(enc) = enclosing {
                    enclosing_map.insert(rid, enc);
                }
                let is_top = depth == 0;

                if let Some(items) = Self::resolve_items(&children[idx], source) {
                    // 本轮已解析出数据项：无论顶层/内层、重建或快路径，均记录数据快照供就近反查。
                    items_log.insert(rid, items.clone());
                    // `Empty { ... }` 子标签是空列表占位模板（advice §18）：
                    // 数据为空时注入一次，非空时不参与行模板展开。
                    let (templates, empty_templates): (Vec<Component>, Vec<Component>) =
                        children[idx].children.iter().cloned()
                            .partition(|c| c.tag != "Empty");
                    let new_count = items.len();
                    let expected_slots = if new_count == 0 && !empty_templates.is_empty() {
                        1
                    } else {
                        new_count
                    };

                    // 模板静态分析（引用字段表 / 是否含内层 Repeater）在视图生命周期内不变：
                    // 顶层首次展开时算一次后记进 state，后续每轮直接复用，不再逐轮重走模板。
                    let (fields, nested) = match repeater_state.get(&rid).filter(|st| st.template_scanned) {
                        Some(st) => (st.fields.clone(), st.nested),
                        None => (
                            repeater_mod::collect_template_fields(&templates),
                            repeater_mod::has_nested_repeater(&templates),
                        ),
                    };

                    let sig = Self::repeater_signature(new_count, &fields, &items);

                    let already_built = is_top
                        && !nested
                        && repeater_state
                            .get(&rid)
                            .is_some_and(|st| st.signature == sig && st.slots.len() == expected_slots);

                    if already_built {
                        // 注入兄弟已在树里（上次构建后随 components 持久化），无需重建，仅需登记反查索引。
                        if let Some(st) = repeater_state.get(&rid) {
                            Self::register_slots_index(st, rid, index_map);
                        }
                        let injected_count = repeater_state
                            .get(&rid)
                            .map(|st| st.slots.iter().map(|s| s.len()).sum::<usize>())
                            .unwrap_or(0);
                        idx += 1 + injected_count;
                        continue;
                    }

                    if let Some(pt) = parent_tag
                        && !Self::is_layout_container_tag(pt) {
                            tracing::warn!(
                                "Repeater(id={}) 位于非布局容器 '{}' 内，展开项可能无法正确排布（应置于 VLayout/HLayout/Box 等布局容器中）",
                                rid, pt
                            );
                        }

                    // 1. 旧记账**整体移动**出来（而非 clone）：重建时只需 id 集合与按 index 复用旧骨架，
                    //    深拷贝一遍全部骨架纯属白付——代价随「行数 × 模板规模」线性上涨。
                    let mut old_slots: Vec<Vec<Component>> = if is_top {
                        repeater_state
                            .remove(&rid)
                            .map(|mut st| std::mem::take(&mut st.slots))
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                    let old_top_ids: std::collections::HashSet<u64> = old_slots
                        .iter()
                        .flat_map(|slot| slot.iter().map(|n| n.id))
                        .collect();

                    // 2. 构造新骨架：顶层按 index **移动**复用旧骨架（保号），尾部换发新 id；内层全部换发新 id。
                    //    空数据且有 `Empty` 占位模板时，构造一份占位骨架（不烘行数据）。
                    let mut new_slots: Vec<Vec<Component>> = Vec::with_capacity(expected_slots);
                    if new_count == 0 {
                        if !empty_templates.is_empty() {
                            // advice #41：`Empty { ... }` 是空列表占位模板的语义包裹，不是内置组件。
                            // 注入骨架时归一化为透明 VLayout，让布局/绑定/建件走同一条标准路径；
                            // 否则主递归会对 `Empty` 调 create_widget 报「未知组件标签」，其空态文案也不显示。
                            new_slots.push(empty_templates.iter().map(|t| {
                                let mut c = t.clone();
                                if c.tag == "Empty" {
                                    c.tag = "VLayout".to_string();
                                }
                                c.assign_new_ids();
                                c
                            }).collect());
                        }
                    }
                    for i in 0..new_count {
                        if is_top && i < old_slots.len() {
                            new_slots.push(std::mem::take(&mut old_slots[i]));
                        } else {
                            let mut skeleton: Vec<Component> = Vec::with_capacity(templates.len());
                            for t in &templates {
                                let mut c = t.clone();
                                c.assign_new_ids();
                                skeleton.push(c);
                            }
                            new_slots.push(skeleton);
                        }
                    }

                    // 3. 从骨架 clone + 烘当前项值（遇内层 Repeater 自动止步）→ 注入节点。
                    //    `Case/When/Else` 折叠（或用户显式 `hidden`）落在 Repeater 锚点上时，
                    //    注入项是锚点的**兄弟**而不是子节点，不会继承锚点显隐；故先把锚点
                    //    `hidden` 同口径叠加到每条注入顶层节点，再走 `bake_component`——
                    //    行作用域字段就地烘成字面值，视图作用域表达式保留交布局绑定重放。
                    let anchor_hidden = Self::repeater_anchor_hidden(&children[idx]);
                    // 内层 Repeater 的锚点 hidden 来自**外层行作用域**（如外层模板的 Case/When 折叠），
                    // 必须按外层当前项求值；若误用内层 item 烘，外层字段解不出会留下未解析表达式，
                    // 交视图绑定后必然求值失败⇒内层展开项该隐不隐。
                    let anchor_hidden = if matches!(source, ItemSource::Outer(_))
                        && let Some((outer_rid, outer_idx)) = enclosing
                        && let Some(h) = anchor_hidden.as_deref()
                        && h != "true" && h != "false"
                    {
                        items_log
                            .get(&outer_rid)
                            .and_then(|v| v.get(outer_idx))
                            .and_then(|outer| repeater_mod::bake_hidden_expression(h, outer.as_ref(), outer_idx))
                            .or(anchor_hidden)
                    } else {
                        anchor_hidden
                    };
                    let mut injected: Vec<Component> = Vec::new();
                    // advice #57：攒齐本轮合成节点的 inline 基线后再统一落盘（读锁/写锁分离）。
                    let mut synthetic_inline = huiyu_gui_ui::tree::style::InlineStyleSnapshot::new();
                    for (i, slot) in new_slots.iter().enumerate() {
                        let item = items.get(i);
                        let template = templates.get(i);
                        for node in slot {
                            let mut baked = node.clone();
                            if let Some(h) = &anchor_hidden {
                                Self::combine_hidden_text(&mut baked, h);
                            }
                            if let Some(item) = item {
                                repeater_mod::bake_component(&mut baked, item.as_ref(), i);
                            }
                            crate::ui::style_sheet::capture_synthetic_inline_into(
                                template, node, &baked, &mut synthetic_inline,
                            );
                            injected.push(baked);
                        }
                    }
                    let injected_count = new_slots.iter().map(|s| s.len()).sum::<usize>();

                    // 4. 移除旧注入兄弟，重新定位 Repeater 下标，紧随其后**一次性 splice** 注入节点。
                    //    逐条 `Vec::insert` 是 O(行数²) 的连续搬移（每插一条都把其后所有节点后挪，
                    //    每个 `Component` 还带 5 张属性表），128 卡即上万次 memmove。
                    if !old_top_ids.is_empty() {
                        children.retain(|c| !old_top_ids.contains(&c.id));
                    }
                    let rp = children
                        .iter()
                        .position(|c| c.id == rid && c.tag == "Repeater")
                        .unwrap_or(idx);
                    // 锚点理论上必在（retain 只删它后面的注入兄弟）；万一树被外部改坏，
                    // 也夹到末尾而不是让 splice 越界 panic 掉整个 UI 线程。
                    let rp = (rp + 1).min(children.len());
                    // advice #54/#57：Repeater 合成节点换发新 id、不在解析期 INLINE_STYLES 快照里；
                    // 只把「母版原始 inline + 骨架 `{{}}` 样式绑定烘值」登记为基线，换肤重放守住
                    // 「inline 恒胜」而不把解析期 Style 烘出的默认色固化成 inline（否则 #57 选择器失效）。
                    crate::ui::style_sheet::commit_synthetic_inline(&synthetic_inline);
                    children.splice(rp..rp, injected);

                    // 5. 逐注入顶层节点：先登记本层注入子树 id → (rid, i)（在内层展开注入新节点
                    //    之前，避免其被内层新 id 的宽登记覆盖），含嵌套时再以 [`ItemSource::Outer`]、
                    //    enclosing=(rid, i)、depth+1 下探其子树展开内层 Repeater（其产物随后登记为 (innerRid, j)）。
                    {
                        let mut pos = rp;
                        for (i, slot) in new_slots.iter().enumerate() {
                            for _node in slot {
                                if pos >= children.len() {
                                    break;
                                }
                                Self::collect_ids_into(&children[pos], rid, i, index_map);
                                if nested {
                                    let child_tag = children[pos].tag.clone();
                                    Self::expand_repeaters_in(ExpandRepeatersInArgs { children: &mut children[pos].children, source: &ItemSource::Outer(&items[i]), repeater_state, parent_tag: Some(&child_tag), depth: depth + 1, enclosing: Some((rid, i)), changed, index_map, enclosing_map, items_log });
                                }
                                pos += 1;
                            }
                        }
                    }

                    // 6. 顶层写回记账（内层不进 state）：骨架**移动**进 state，不再整批 clone。
                    if is_top {
                        let st = RepeaterRenderState {
                            slots: new_slots,
                            signature: sig,
                            items: items.clone(),
                            fields,
                            nested,
                            template_scanned: true,
                        };
                        repeater_state.insert(rid, st);
                    }
                    *changed = true;

                    idx += 1 + injected_count;
                    continue;
                }
                // Repeater 但本轮无数据：顶层登记已有反查索引，不下探模板。
                if is_top
                    && let Some(st) = repeater_state.get(&rid) {
                        Self::register_slots_index(st, rid, index_map);
                    }
                idx += 1;
                continue;
            }
            // 普通子节点：以同一 source 下探其子树找更内层的 Repeater。
            let child_tag = children[idx].tag.clone();
            Self::expand_repeaters_in(ExpandRepeatersInArgs { children: &mut children[idx].children, source, repeater_state, parent_tag: Some(&child_tag), depth, enclosing, changed, index_map, enclosing_map, items_log });
            idx += 1;
        }
    }

    /// 读 Repeater 锚点的 `hidden` 并归一成可叠加的表达式文本（恒隐为 `"true"`，不隐为 `None`）。
    /// 锚点自身不参与布局、仅作为模板持有者，但 `Case/When/Else` 折叠或用户显式 `hidden`
    /// 会落在这里；注入项是它的兄弟，必须显式继承这份显隐约束。
    fn repeater_anchor_hidden(anchor: &Component) -> Option<String> {
        match anchor.attributes.get("hidden") {
            Some(AttrValue::Bool(true)) => Some("true".to_string()),
            Some(AttrValue::Bool(false)) => None,
            Some(AttrValue::String(s)) if s == "true" => Some("true".to_string()),
            Some(AttrValue::String(s)) if s == "false" => None,
            Some(AttrValue::Expression(e)) => Some(e.clone()),
            Some(AttrValue::Interpolation(f)) => Some(f.clone()),
            _ => None,
        }
    }

    /// 把锚点 `hidden` 表达式叠加到注入顶层节点：与 `case_when::apply_hidden` 同口径，
    /// 节点自身已有 `hidden` 时按「原条件 || 锚点条件」合并，不覆盖业务自己的显隐约束。
    fn combine_hidden_text(node: &mut Component, hidden_src: &str) {
        if hidden_src == "true" {
            node.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
            return;
        }
        if hidden_src == "false" {
            return;
        }
        // 与 `case_when::apply_hidden` 共用唯一合并口径：既有 `Interpolation` / `Template` /
        // 字面 `hidden` 均不得被锚点条件覆盖。
        huiyu_gui_ui::tree::case_when::combine_hidden_attr(node, hidden_src);
    }

    /// 把某 Repeater 的注入骨架全部节点（含后代）id 登记到 `index_map`：`id → (repeater_id, item_index)`。
    fn register_slots_index(
        state: &RepeaterRenderState,
        repeater_id: u64,
        index_map: &mut HashMap<u64, (u64, usize)>,
    ) {
        for (i, slot) in state.slots.iter().enumerate() {
            for node in slot {
                Self::collect_ids_into(node, repeater_id, i, index_map);
            }
        }
    }

    fn collect_ids_into(
        node: &Component,
        repeater_id: u64,
        item_index: usize,
        index_map: &mut HashMap<u64, (u64, usize)>,
    ) {
        index_map.insert(node.id, (repeater_id, item_index));
        for child in &node.children {
            Self::collect_ids_into(child, repeater_id, item_index, index_map);
        }
    }

    /// 把 `index_map` 里属于 `rid` 的 id 按**槽位**聚成 `Vec<Vec<u64>>`（下标即 `item_index`），
    /// 供 [`WidgetFactory::diff_repeater_slots`] 取数。三点口径：
    ///
    /// - 只认 `rid` 自己登记的槽；同一棵树里的**内层** Repeater 注入项登记的是 `(inner_rid, j)`，
    ///   一概不进本表（后果见 [`WidgetFactory::diff_repeater_slots`] 事实 4）。
    /// - 槽数取出现过的最大槽位 + 1，中途没登记的槽留空 `Vec`——留着而不是压缩，差分才能对齐
    ///   「第 3 行被删、第 4 行仍在」这类真实形态（压缩后槽位含义就丢了）。
    /// - `index_map` 是 `HashMap`，迭代序随机 ⇒ **槽内按 id 定序**。不排序的话 `created/survivor`
    ///   的元素顺序随哈希种子漂移，单测无法逐位断言，C 侧的建件顺序也会跟着抖。
    ///
    /// `None` = 该视图还没展开过（首轮）⇒ 空表，差分自然得到「全部 created」。
    fn repeater_slot_groups(
        index_map: Option<&HashMap<u64, (u64, usize)>>,
        rid: u64,
    ) -> Vec<Vec<u64>> {
        let Some(index_map) = index_map else { return Vec::new() };
        // 两趟遍历：先探槽数上界，再按槽装填。折成一趟 `Vec<(u64, usize)>` 收集再多排一次反而多一次分配。
        let mut last: Option<usize> = None;
        for (r, slot) in index_map.values() {
            if *r == rid {
                last = Some(last.map_or(*slot, |m| m.max(*slot)));
            }
        }
        let mut groups = vec![Vec::new(); last.map_or(0, |m| m + 1)];
        for (id, (r, slot)) in index_map {
            if *r == rid {
                groups[*slot].push(*id);
            }
        }
        for g in &mut groups {
            g.sort_unstable();
        }
        groups
    }

    /// 左右两份 [`WidgetFactory::repeater_slot_groups`] 的集合差分（M106·B 的产物，接线前的纯函数）。
    ///
    /// 立项取证核出的四处事实，是 C 接线与 D 分流的直接依据：
    ///
    /// 1. **左集不能取 `RepeaterRenderState`**：立项条目点名的 `ViewInfo.repeater_expansions` 并不存在
    ///    （实际字段是 `repeater_state`），而它存的又是**未烘值骨架**而非已建件 id，不能当集合用。
    ///    故左右两集一律取 `repeater_item_index`——它登记的正是注入子树的全部后代，与建件粒度一致。
    /// 2. **不在此判「这个组件会不会建件」**：那等于抄第二份 `build_widgets_recursive` 的跳过名单
    ///    （`hidden` 截断 + `TabPage`/`ListItemLayout` 那类模板 tag），两份名单迟早分叉。代价是把
    ///    「判不准」推给调用方：C 拿 `survivor` 前必须过 `registry.get(id)` 复核，查无此件即转建件
    ///    （未知即全量），本函数因此保持与建件规则零耦合。
    /// 3. **`survivor` 只代表 id 层面可复用，不代表件表真有实例**：[`WidgetFactory::collect_ids_into`]
    ///    是**无条件递归**的（既不看 `hidden`、也不跳委托模板），所以静态隐藏子树、模板 tag 下的节点、
    ///    内层 Repeater 的委托母版都会进账却一个件都不建（端到端用例
    ///    `nested_template_blinds_outer_delta_to_inner_churn` 钉住「每槽 4 个 id 里恰有 1 个不建件」）。
    /// 4. **内层 Repeater 的翻动对外层 delta 完全失明**：外层三列全空、`index_aligned` 照旧为真，
    ///    而内层注入项每轮整批改号（`is_top == false` ⇒ 不复用骨架）。故 D 的闸门条件「`!st.nested`」
    ///    是**正确性**所需而非保守，同一用例钉住。
    ///
    /// 另注（不属于上面四条，但同样决定 C 的写法）：`survivor` 也**不代表内容没变**——行值翻动时
    /// id 与槽位都不动，三列可以全空而每行烘出来的文本已经换了 ⇒ 增量路径仍须跑 A 的
    /// `apply_baked_attrs_if_changed` 逐行重烘，不能拿「diff 为空」当「本轮无事」。
    fn diff_repeater_slots(left: &[Vec<u64>], right: &[Vec<u64>]) -> RepeaterDelta {
        let mut seen_left: HashSet<u64> = HashSet::new();
        let mut slot_left: HashMap<u64, usize> = HashMap::new();
        for (slot, group) in left.iter().enumerate() {
            for &id in group {
                seen_left.insert(id);
                slot_left.insert(id, slot);
            }
        }

        let mut out = RepeaterDelta { index_aligned: true, ..Default::default() };
        let mut seen_right: HashSet<u64> = HashSet::new();
        for (slot, group) in right.iter().enumerate() {
            for &id in group {
                // 同一个 id 出现在两处（同槽重复或跨槽）= 右集自身不自洽，无从判定它到底在第几行。
                if !seen_right.insert(id) {
                    out.index_aligned = false;
                    continue;
                }
                out.slot_of.insert(id, slot);
                if seen_left.contains(&id) {
                    out.survivor.push(id);
                    // 保号但换槽 ⇒ 复用的不再是原来那一行的骨架，直接判失配。
                    if slot_left.get(&id) != Some(&slot) {
                        out.index_aligned = false;
                    }
                } else {
                    out.created.push(id);
                }
            }
        }
        for group in left {
            for &id in group {
                if !seen_right.contains(&id) {
                    out.removed.push(id);
                }
            }
        }
        out
    }

    /// 快路径判据：本轮是否**确实**有 Repeater 需要重建（项数变化、模板引用字段值变化，或含内层 Repeater）。
    ///
    /// 只读遍历、不改树。判出「无需重建」时，[`Self::expand_repeater_content`] 可整段跳过——
    /// 省下「深拷贝整棵组件树（含上一轮注入的全部展开项）→ 在拷贝上发现无变化 → 丢弃」这条冤枉路。
    fn repeater_expansion_needed(
        view_id: ViewId,
        updates: &[(u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>)],
    ) -> bool {
        let registry = VIEW_REGISTRY.read().unwrap();
        let Some(vi) = registry.get(view_id) else { return false };
        let update_map: HashMap<u64, &[std::sync::Arc<dyn crate::component::widget::list::ListItemData>]> =
            updates.iter().map(|(id, items)| (*id, items.as_slice())).collect();
        let mut seen = std::collections::HashSet::new();
        let need = Self::scan_repeaters_need_rebuild(&vi.components, &update_map, &vi.repeater_state, &mut seen);
        // 有更新却一个都没在树里找到（例如挂在 Loader 子树内）：保守走完整展开，交原逻辑处置。
        need || seen.len() < update_map.len()
    }

    /// [`Self::repeater_expansion_needed`] 的递归体：命中更新名单的 Repeater 逐个比签名。
    fn scan_repeaters_need_rebuild(
        nodes: &[Component],
        update_map: &HashMap<u64, &[std::sync::Arc<dyn crate::component::widget::list::ListItemData>]>,
        state: &HashMap<u64, RepeaterRenderState>,
        seen: &mut std::collections::HashSet<u64>,
    ) -> bool {
        use crate::component::widget::repeater as repeater_mod;
        for node in nodes {
            if node.tag == "Repeater"
                && let Some(items) = update_map.get(&node.id) {
                    seen.insert(node.id);
                    // 首次展开（无记账）必须走完整展开。
                    let Some(st) = state.get(&node.id) else { return true };
                    // 含内层 Repeater：外层签名覆盖不到内层数据 ⇒ 保守重建（与原逻辑口径一致）。
                    if st.nested || st.slots.len() != items.len() {
                        return true;
                    }
                    let computed;
                    let fields: &[String] = if st.template_scanned {
                        &st.fields
                    } else {
                        computed = repeater_mod::collect_template_fields(&node.children);
                        &computed
                    };
                    if st.signature != Self::repeater_signature(items.len(), fields, items) {
                        return true;
                    }
                }
            if Self::scan_repeaters_need_rebuild(&node.children, update_map, state, seen) {
                return true;
            }
        }
        false
    }

    /// 无重建时只刷新反查快照：展开结构可留用，但快照要换成最新 `Arc`。
    ///
    /// 业务可能反查模板**没引用到**的字段（例如点击回调取 `id`），这些字段不进签名；
    /// 若留着上一轮快照，点到的是旧值。只覆盖顶层 Repeater（内层 id 不在 `repeater_state` 里）。
    fn refresh_repeater_items(
        view_id: ViewId,
        updates: &[(u64, Vec<std::sync::Arc<dyn crate::component::widget::list::ListItemData>>)],
    ) {
        let mut registry = VIEW_REGISTRY.write().unwrap();
        let Some(vi) = registry.get_mut(view_id) else { return };
        for (rid, items) in updates {
            if !vi.repeater_state.contains_key(rid) {
                continue;
            }
            vi.repeater_items.insert(*rid, items.clone());
            if let Some(st) = vi.repeater_state.get_mut(rid) {
                st.items = items.clone();
            }
        }
    }

    /// 变更签名：项数 + 模板引用字段名 + 各项这些字段的值。全等则重烘产物必与上次一致，可跳过重建。
    fn repeater_signature(
        count: usize,
        fields: &[String],
        items: &[std::sync::Arc<dyn crate::component::widget::list::ListItemData>],
    ) -> String {
        let mut s = String::new();
        s.push_str(&count.to_string());
        for f in fields {
            s.push('\u{1}');
            s.push_str(f);
        }
        for it in items {
            s.push('\u{2}');
            for f in fields {
                s.push('\u{3}');
                s.push_str(&it.get_value(f).unwrap_or_default());
            }
        }
        s
    }

    /// 是否为「按 children 顺序排布子件」的布局容器。仅用于 Repeater 注入前的告警判断，
    /// 不在名单内仍照常注入（best-effort），只是提示可能排布不符预期。
    fn is_layout_container_tag(tag: &str) -> bool {
        matches!(
            tag,
            "Box"
                | "Layout"
                | "VLayout"
                | "HLayout"
                | "BoxLayout"
                | "GridLayout"
                | "FrameLayout"
                | "Form"
                | "PathLayout"
                | "ScrollView"
                | "Window"
                | "Splitter"
                | "Tab"
                | "TabPage"
                | "TabItem"
                | "Drawer"
                | "FloatLayout"
                | "Stack"
                | "StackLayout"
        )
    }

    /// 反查注入子件所属 Repeater 上下文：`widget_id → (repeater_id, item_index)`。
    ///
    /// 供事件回调 handler 回答「点的是第几项」。传注入项本身或其任意后代 id 均可命中。
    pub fn repeater_context(view_id: ViewId, widget_id: u64) -> Option<(u64, usize)> {
        let registry = VIEW_REGISTRY.read().unwrap();
        registry.get(view_id).and_then(|vi| {
            // Repeater 与 GridView 真实件档共用这同一个反查出口（网格查不到时回落 `grid_item_index`）：
            // 业务侧 `global_api::repeater_item_field(widget_id, "key")` 因此对两种写法零改动——
            // 卡片模板里的 `@click` 回调拿到的都是自己那一行的数据，不必知道自己是 Repeater 还是网格。
            vi.repeater_item_index
                .get(&widget_id)
                .copied()
                .or_else(|| vi.grid_item_index.get(&widget_id).copied())
        })
    }

    /// 反查注入子件**就近**（最内层）Repeater 当前项的指定字段值。
    ///
    /// 优先读 `repeater_items`（含嵌套内层的本轮快照），回退 `repeater_state.items`（顶层）。
    /// 读数据快照而非 widget 实例内部数据：整树重建会清空 Repeater widget 的 items，
    /// 而本快照随展开记账存续，保证回调反查在重建后仍可用。
    pub fn repeater_item_field(view_id: ViewId, widget_id: u64, field: &str) -> Option<String> {
        let (repeater_id, index) = Self::repeater_context(view_id, widget_id)?;
        let registry = VIEW_REGISTRY.read().unwrap();
        let vi = registry.get(view_id)?;
        let item = vi
            .repeater_items
            .get(&repeater_id)
            .and_then(|its| its.get(index))
            .or_else(|| vi.repeater_state.get(&repeater_id).and_then(|st| st.items.get(index)))
            // 网格档回落：`repeater_context` 可能给出的是 grid_id，其项数据在 `list_data_cache` 里
            //（`set_list_data_any` 命中 List/GridView 时同步写入，跨重建存活）。
            .or_else(|| vi.list_data_cache.get(&repeater_id).and_then(|its| its.get(index)))?
            .clone();
        item.get_value(field)
    }

    /// 反查注入子件所属 Repeater 当前行的完整快照 `(key, index, data)`（advice §20）。
    /// 事件派发入口据此直接给 `Event` 补 `repeater_item_*` 字段，业务回调无需再按
    /// `event.widget_id` 调 `global_api::repeater_item_field` 反查。
    pub fn repeater_item_snapshot(
        view_id: ViewId,
        widget_id: u64,
    ) -> Option<(Option<String>, usize, Box<dyn std::any::Any + Send + Sync>)> {
        let (repeater_id, index) = Self::repeater_context(view_id, widget_id)?;
        let registry = VIEW_REGISTRY.read().unwrap();
        let vi = registry.get(view_id)?;
        let item = vi
            .repeater_items
            .get(&repeater_id)
            .and_then(|its| its.get(index))
            .or_else(|| vi.repeater_state.get(&repeater_id).and_then(|st| st.items.get(index)))
            .or_else(|| vi.list_data_cache.get(&repeater_id).and_then(|its| its.get(index)))?
            .clone();
        let key = item.get_value("key").or_else(|| item.get_value("id"));
        Some((key, index, item.clone_any()))
    }

    /// 反查注入子件所属 Repeater 的**完整嵌套链**（outer → inner）：
    /// `[(最外层 rid, index), …, (就近 rid, index)]`。
    ///
    /// 从就近 rid（`repeater_context`）出发，沿 `repeater_enclosing` 逐层上溯至顶层，再反转。
    /// 单层 Repeater 时返回单元素；非注入子件返回 `None`。
    pub fn repeater_context_path(view_id: ViewId, widget_id: u64) -> Option<Vec<(u64, usize)>> {
        let nearest = Self::repeater_context(view_id, widget_id)?;
        let registry = VIEW_REGISTRY.read().unwrap();
        let vi = registry.get(view_id)?;
        // 内→外收集（nearest 先入），带上限保护避免环上引用无限。
        let mut inner_to_outer = vec![nearest];
        let mut cur = nearest.0;
        let mut guard = 0usize;
        while let Some(&(parent_rid, parent_idx)) = vi.repeater_enclosing.get(&cur) {
            guard += 1;
            if guard > 64 {
                break;
            }
            inner_to_outer.push((parent_rid, parent_idx));
            cur = parent_rid;
        }
        inner_to_outer.reverse();
        Some(inner_to_outer)
    }

    /// 沿嵌套链反查字段值：**就近项优先**命中，未命中则逐层向外层项查找。
    ///
    /// 适用于内层委托引用了只在某外层项上才有的字段（如 `{{../x}}` 类需求的运行时替代）。
    /// 逐级读 `repeater_items`（回退 `repeater_state.items`）对应项的 [`ListItemData::get_value`]。
    ///
    /// [`ListItemData::get_value`]: crate::component::widget::list::ListItemData::get_value
    pub fn repeater_item_field_path(view_id: ViewId, widget_id: u64, field: &str) -> Option<String> {
        let path = Self::repeater_context_path(view_id, widget_id)?;
        let registry = VIEW_REGISTRY.read().unwrap();
        let vi = registry.get(view_id)?;
        // 就近优先：从链尾（最内层）向外逐层试取。
        for (rid, index) in path.iter().rev() {
            let value = vi
                .repeater_items
                .get(rid)
                .and_then(|its| its.get(*index))
                .or_else(|| vi.repeater_state.get(rid).and_then(|st| st.items.get(*index)))
                .or_else(|| vi.list_data_cache.get(rid).and_then(|its| its.get(*index)))
                .and_then(|item| item.get_value(field));
            if value.is_some() {
                return value;
            }
        }
        None
    }

    pub async fn on_view_leave(view_id: ViewId) {

        let view_ref = {
            let view_registry = VIEW_REGISTRY.read().unwrap();
            view_registry.get(view_id).and_then(|v| v.get_view_ref())
        };
        
        if let Some(view_ref) = view_ref {
            // 归类：生命周期路径（`on_leave` 一次性事件投递）→ 继续 `lock().await`。
            // 导航必须等旧视图的离开回调跑完，否则其清理逻辑会在页面已切走之后才落地；
            // 「等」的代价由 Phase 3 的重入降级兜底（回调内不再持锁等框架服务）。
            let mut v = view_ref.lock().await;
            v.on_leave().await;
        }
    }

    pub async fn unregister_view(view_id: ViewId) {
        // 常驻层（Rail）跨导航/关窗均不销毁：任何注销调用命中常驻层 id 时静默跳过，
        // 使桌面/iOS/Web 各 backend 的 CloseWindow 路径无需逐处加守卫即天然保护常驻层。
        if crate::ui::persistent_layer::is_persistent(view_id) {
            return;
        }
        // 视图移除前先关掉其内全部 Html/Video 叠加层（必须在 unregister 抹掉 ViewInfo 之前收集 handle）。
        Self::close_html_for_view(view_id);
        Self::close_video_for_view(view_id);
        // advice 10.6：窗口归属必须在摘除 ViewInfo **之前**捕获——注销后「视图 → 窗口」的反查即刻失效，
        //  而本视图的 `Surface` 宿主名也要等 ViewInfo 真被抹掉后才从名单上消失，故归还放到下面注销之后。
        let stream_window = crate::app::app::Application::try_window_id_of_view(view_id);
        let view_info = {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            registry.unregister(view_id)
        };
        // Phase 2（D4）：注销即清空该视图的回调 FIFO 与在途标记。否则排队中的事件会在任务里
        // 继续跑一个已从注册表抹掉的视图（模型 Arc 仍被 PendingCallback 保活，回调看似「复活」
        // 了一个已关闭的页面）。在途任务无需打断：它已取走自己的 view_ref，跑完发现队列空即退出。
        crate::app::callback_pump::CallbackScheduler::forget(view_id);

        if let Some(view_info) = view_info
            && let Some(view_ref) = view_info.get_view_ref() {
                // 归类：生命周期路径（`on_destroy` 一次性投递，跳过即漏清理）→ 继续 `lock().await`。
                // 上面的 `CallbackScheduler::forget` 已清空排队事件，故此处最多等「正在跑的那一条」
                // 收尾，不会等一整串队列。
                let mut v = view_ref.lock().await;
                v.on_destroy().await;
            }
        // advice 10.6：关窗/导航注销是孤儿层最典型的来源（页面整体走了，没人再调 `Surface::detach_stream`）。
        //  放在 `on_destroy` 之后：业务在销毁钩子里可能还要交最后一帧 / 主动解挂，抢在前面归还层会把那帧抹掉。
        Self::release_orphan_stream_layers(stream_window);
    }

    /// 仅从全局注册表移除某视图的 Widget 树，**不触发其模型的 `on_destroy`**。
    ///
    /// 专用于清理「启动路径孤儿视图」：`load_ui` 的 `register_view_from_box` 会先建一棵完整
    /// Widget 树以运行 `on_create`、初始化模型字段，但窗口实际渲染的是 `resumed` 中另建的视图
    /// （共享同一 `view_ref` 模型、独立成树）。这棵首轮树并非任何窗口绑定的视图，若滞留注册表，
    /// 会污染 `update_all_canvases` / `read_canvas_by_id` 等**按 id 遍历全部视图**的画布查找 API——
    /// HashMap 随机迭代序下，resize 重绘契约可能读到孤儿那棵从未随窗口 resize 的旧尺寸画布而漏判
    /// 重绘，导致窗口最大化后其 Canvas 被 `build_widgets_for_view_sync` 清空 shapes 后无人补画、持续空白。
    ///
    /// 与 `unregister_view` 的区别：本方法**绝不调用 `on_destroy`**。因孤儿视图与窗口视图共享同一个
    /// 模型 `Arc`，若走 `unregister_view` 会在仍存活的窗口模型上误触发销毁钩子。此处只丢弃孤儿的组件树
    /// （其 `ViewInfo` 随 `unregister` 返回后 drop，模型 `Arc` 仍由窗口视图持有而不被释放）。
    pub fn remove_orphan_view(view_id: ViewId) {
        // 孤儿视图通常未绑窗（close 内部取不到 window_id 自然 no-op），此处仅为防漏兜底。
        Self::close_html_for_view(view_id);
        Self::close_video_for_view(view_id);
        // advice 10.6：同 `unregister_view`，窗口归属须在摘除前捕获（孤儿通常无窗，拿到 `None` 后本函数自行回落）。
        let stream_window = crate::app::app::Application::try_window_id_of_view(view_id);
        {
            let mut registry = VIEW_REGISTRY.write().unwrap();
            registry.unregister(view_id);
        }
        // 同 `unregister_view`：孤儿视图也不得在回调 FIFO 里留队列（其 view_ref 与窗口视图
        // 共享同一模型 Arc，残留事件会在任务里改到活视图的模型）。
        crate::app::callback_pump::CallbackScheduler::forget(view_id);
        // advice #31：此处**不清** `PENDING_STARTUP_ON_CREATE`——四端 `resumed` 都是先
        // `remove_orphan_view` 再用同一 `view_ref` 登记窗口视图，待投递项须活到后者认领。
        // advice 10.6：孤儿视图的组件树随 `unregister` 一起被扔，它声明的 `Surface` 宿主名从此消失 ⇒ 在此归还。
        Self::release_orphan_stream_layers(stream_window);
    }

    pub(crate) fn check_ui_is_window_root(ui_name: &str) -> bool {
        if let Some(view) = Self::create_view(ui_name) {
            let ui_content = view.get_ui_content();
            let (components, _) = crate::ui::parse_cache::parse_layout_cached(ui_name, ui_content);
            !components.is_empty() && components[0].tag == "Window"
        } else {
            false
        }
    }

    /// 按 `ui_name` 读 DSL 根 `Window` 的跨窗模态声明。
    ///
    /// 与 [`Self::view_window_modal_decl`] 的差别只在取树方式：本函数用于**视图尚未诞生**的
    /// 站点（Web 把新窗接管成新标签页，新视图根本不在本进程注册），故走与
    /// [`Self::check_ui_is_window_root`] 同一条「工厂建视图 + 缓存解析」路径。未注册的名字返 `(false, None)`。
    pub(crate) fn ui_window_modal_decl(ui_name: &str) -> (bool, Option<String>) {
        let Some(view) = Self::create_view(ui_name) else {
            return (false, None);
        };
        let (components, _) = crate::ui::parse_cache::parse_layout_cached(ui_name, view.get_ui_content());
        crate::window::window::window_modal_decl(&components)
    }

    /// 导航到指定视图（`new_window` 由调用方给出，与目标根类型取交集后定下路径）。
    ///
    /// - `new_window == true` 且目标视图根为 `Window`：按窗口配置**新建一个顶层窗口**（多窗口导航）。
    ///   `Application::navigate_to_view` 正是把 `new_window` 置为「根是否 `Window` 且平台支持
    ///   多窗口」，因此对外语义即「跳转的界面是 `Window` 根 → 新开窗口」（Android 单窗口
    ///   恒为原地替换，见 `platform::supports_multi_window`）。
    /// - 其余情况（包括 `new_window == false` 指向 `Window` 根视图）：在**当前窗口内原地替换内容**。
    ///   `Window` 节点在 `locate*`/`build_widgets_recursive`/`render_widgets_recursive` 中本就被当作
    ///   透明容器（跳过自身、仅递归其子节点），因此原地替换 `Window` 根视图也能正确按其内部主体布局渲染。
    pub async fn navigate_to_view(current_view_id: ViewId, ui_name: &str, new_window: bool) -> Option<(ViewId, bool)> {
        // 目标名在两张登记表里都查不到 ⇒ 点名后再早退。
        //
        // 改造前下面两条分支各自 `if let Some(view) = Self::create_view(ui_name)`，都不中便一路走到
        // 函数尾的 `None`：调用方（`app.rs` 的 NavigateToView）拿到 `None` 也只是静默返回，于是
        // 「视图漏登记 `#[view_impl]`」与「用户根本没点」在现象与日志上完全无法区分——点下拉菜单里
        // 的「退出」不弹确认窗、不报错、不留一行日志，就是这么一个哑点击。
        //
        // 这里只做**前置判定 + 去重告警**：`create_view` 为 `None` 时原本同样返回 `None`，
        // 返回值与控制流一处未改（零行为变化），差别仅在把静默换成点名。
        if !Self::is_view_registered(ui_name) {
            warn_unregistered_view_once(ui_name);
            return None;
        }

        let is_window_root = Self::check_ui_is_window_root(ui_name);
        
        if new_window && is_window_root {
            if let Some(view) = Self::create_view(ui_name) {
                let new_view_id = Self::register_view_from_box(view).await;
                // 为新窗口视图注册热重载监控。改造前只有启动页首个窗口视图被 watch，
                // `navigate_to_view` 新建的视图（含对话框窗）全程不入监控表 ⇒ 改这些页的 .ui 不重建。
                // 该 view_id 即 about_to_wait 动态建窗实际绑定并渲染的那个（CreateWindowForView 原样透传）。
                crate::ui::hot_reload::register_view_for_hot_reload(new_view_id).await;
                return Some((new_view_id, true));
            }
        } else {
            Self::on_view_leave(current_view_id).await;
            
            // [未使用] let window_view_id = {
            //     let registry = VIEW_REGISTRY.read().unwrap();
            //     registry.get(current_view_id).map(|v| v.id)
            // };
            
            if let Some(view) = Self::create_view(ui_name) {
                let ui_content = view.get_ui_content();
                let (mut components, _) = crate::ui::parse_cache::parse_layout_cached(ui_name, ui_content);
                // 有常驻层则内容按合成可用区（多带叠加）定位再平移让位；否则按全窗尺寸定位。
                // 尺寸取当前视图 ViewInfo（读不到退回 800×600，与现状一致），真实尺寸随后由
                // app.rs NavigateToView 的 locate_with_size 以窗口实际大小校正。
                let mut layout_results = {
                    let (win_w, win_h) = {
                        let registry = VIEW_REGISTRY.read().unwrap();
                        registry.get(current_view_id).map(|v| (v.window_width, v.window_height)).unwrap_or((800, 600))
                    };
                    // 目标新视图尚未注册，按其 ui_name 直接门控：不保留则空锚→内容铺满整窗不让位。
                    // 窗口身份用非阻塞反查（本函数无 window 入参，且不得在导航链上阻塞等窗口锁），
                    // 反查不到则为 `None`⇒回落进程级策略（与改造前同口径）。
                    let window = Self::owner_window_of_view(current_view_id).or_else(|| crate::app::app::Application::try_window_id_of_view(current_view_id));
                    let anchors = if crate::ui::persistent_layer::is_retained_for(window, ui_name) {
                        Self::persistent_anchors_in(window)
                    } else {
                        Vec::new()
                    };
                    if anchors.is_empty() {
                        huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h)
                    } else {
                        // 内容原点 = (ΣLeft, ΣTop)、可用区 = 扣除四边条带后的矩形。
                        let (dx, dy, aw, ah) =
                            crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
                        let mut lay = huiyu_gui_ui::tree::locate::locate_with_size(&components, aw.max(1.0) as u32, ah.max(1.0) as u32);
                        crate::ui::persistent_layer::inset_layouts_multi(&mut lay, (dx, dy));
                        lay
                    }
                };
                // 构建期结构性 pass 的唯一序列（条件分支 / 叠放 / Action / 状态机）——本站点是
                // **原地导航**（点卡片切页、Android 单窗换页）自建 `ViewInfo` 的路径，与前两个注册
                // 入口同源同责：它不经过 `register_view_with_box`，而是自己 parse + locate + 建件，
                // 此前独漏这一段 ⇒ 原地导航进来的页面拿到的是**未折叠**的缓存树（`parse_layout_cached`
                // 缓存的始终是折叠前的原始解析结果），`Case`/`When`/`Else` 不折叠成 `hidden` ⇒ 不入
                // `layout_bindings` ⇒ 互斥分支全显。 桌面腿首两轮读数（五分区全显、埋点一次未打）
                // 正是此路径，详见 [`Self::run_build_time_passes`] 头注。
                let collected_states = Self::run_build_time_passes(ui_name, &mut components, &mut layout_results);
                let widget_registry = Arc::new(Mutex::new(WidgetRegistry::new()));
                let mut callback_handlers = HashMap::new();
                let mut bindings = HashMap::new();
                let mut reverse_bindings = HashMap::new();
                let mut options_bindings = Vec::new();
                let mut attr_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
                let mut layout_bindings: HashMap<u64, Vec<(String, String)>> = HashMap::new();
                
                {
                    let mut reg = widget_registry.lock().unwrap();
                    let mut bg_map = HashMap::new();
            crate::component::widget::widget_trait::compute_inherited_bg_map(&components, None, &mut bg_map);
            Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &components, layout_results: &layout_results, registry: &mut reg, callback_handlers: &mut callback_handlers, bindings: &mut bindings, reverse_bindings: &mut reverse_bindings, options_bindings: &mut options_bindings, attr_bindings: &mut attr_bindings, layout_bindings: &mut layout_bindings, dpi: 96.0, bg_map: &bg_map, parent_id: None });
                    reg.set_reverse_bindings(reverse_bindings);
                    // 新视图建表后写入焦点链源树快照。
                    reg.set_focus_source(&components);
                    // 登记状态机/隐式动画声明（同两个注册入口）——原地导航建的这份 ViewInfo
                    // 同样要持有，否则切页后的页面里 VisualState/ImplicitAnimation 全不生效。
                    reg.set_state_declarations(collected_states);
                }
                
                let view_ref = Arc::new(AsyncMutex::new(view));
                let new_view_id = VIEW_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                let view_name = ui_name.to_string();
                
                let view_info = ViewInfo::new(
                    new_view_id,
                    view_name.clone(),
                    ui_name.to_string(),
                    components,
                    layout_results,
                    widget_registry
                ).with_view_data(
                    Some(view_ref.clone()),
                    callback_handlers,
                    bindings,
                    options_bindings,
                    attr_bindings
                ).with_layout_bindings(layout_bindings);
                
                {
                    let mut registry = VIEW_REGISTRY.write().unwrap();
                    registry.register(view_info);
                }
                
                tracing::debug!("Calling on_create for view '{}' (id={})", view_name, new_view_id);
                {
                    // 归类：生命周期路径（新视图 `on_create`）→ 继续 `lock().await`：视图刚登记，
                    // 其回调队列此刻必然是空的，等锁不会 park 泵（见 `register_view_with_box` 同款说明）。
                    let mut v = view_ref.lock().await;
                    v.on_create().await;
                    
                    // Sync options fields to Select widgets
                    let (options_bindings, widget_registry) = {
                        let registry = VIEW_REGISTRY.read().unwrap();
                        if let Some(view_info) = registry.get(new_view_id) {
                            (view_info.options_bindings.clone(), view_info.widget_registry.clone())
                        } else {
                            (Vec::new(), Arc::new(Mutex::new(WidgetRegistry::new())))
                        }
                    };
                    
                    for (field_name, widget_id) in &options_bindings {
                        if let Some(options) = v.get_select_options(field_name) {
                            let mut reg = widget_registry.lock().unwrap();
                            reg.set_select_options(*widget_id, options);
                            tracing::debug!("Synced options for field '{}' to widget id={}", field_name, widget_id);
                        }
                    }
                }
                tracing::debug!("on_create completed for view '{}' (id={})", view_name, new_view_id);
                
                // 注销旧内容视图；若旧视图恰为常驻层（正常导航不会，防御性守卫），则跳过不销毁。
                if !crate::ui::persistent_layer::is_persistent(current_view_id) {
                    Self::unregister_view(current_view_id).await;
                }

                // 为原地导航后的新视图注册热重载（覆盖 Android 单窗 / navigate_to_view_in_place /
                // 桌面原地切页）。旧视图已注销，同 ui_name 再进来会以新 view_id 覆盖监控表条目，
                // reload 始终重建当前实际存活的那棵组件树。
                crate::ui::hot_reload::register_view_for_hot_reload(new_view_id).await;

                return Some((new_view_id, false));
            }
        }
        
        None
    }

    /// 局部区域更新：在当前视图的组件树中找到 `id == slot` 的节点，
    /// 用 `content_ui` 解析出的组件替换其子节点，仅重建该子树对应的 widget，
    /// 并把该区域标脏触发局部重绘——其余区域（header、左侧栏等）的 widget
    /// 实例保持不变、不重建、不重绘。
    ///
    /// 约定：`slot` 目标节点应是一个能自绘背景+内容的 widget（推荐 ScrollView），
    /// 其视口矩形由父布局固定（weight/match_parent），因此新内容无论高矮都在
    /// 同一矩形内重绘，可干净覆盖旧内容，无需整屏刷新。
    pub fn update_region(view_id: ViewId, slot: &str, content_ui: &str) -> bool {
        // 1. 解析片段为顶层组件列表（片段即插槽的新子节点集合）。
        //    DSL 词法/语法器是 panic 式实现（expect_ident / expect 遇非法 token 直接 panic!），而本函数
        //    跑在 huiyu-ui-loop 线程上：一次 panic 就静默打死事件与渲染循环——窗口还在但彻底不响应
        //    （用户观感即「卡住」，且现场无任何提示）。片段文本由应用侧运行时拼接，写错一个花括号
        //    （如把 `}` 误写成 `}}` → InterpolationEnd）即可命中，故在此兜住：记 error、原树不动、返回 false。
        //    安全性：parse_layout 只读入参 &str 并产出 owned Vec（组件 id 走原子计数器），无跨线程可变
        //    状态会被中途 panic 污染；且此处尚未取得任何锁，不会遗留写锁。
        let mut new_children: Vec<Component> = if let Ok(children) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut children = huiyu_gui_ui::tree::tokenizer::parse_layout(content_ui);
            // 片段内可能自带 `Component{}` 定义（提取注册）与自定义 tag 使用（展开）。
            // 与主链路同口径：先提取再展开。expand/instantiate 只读全局注册表 + owned 数据，
            // 不取任何锁、不 panic（原子计数器分配 id），故安全地纳入同一 catch_unwind。
            crate::ui::component_registry::extract_dsl_component_defs(&mut children);
            crate::ui::component_registry::expand_custom_components(&mut children);
            // 动态装载的片段是一棵全新的原始树，主视图注册期 `run_build_time_passes` 覆盖不到它：
            // 不折叠则 `StackLayout current` 落不成 `hidden` ⇒ 各页全建全叠、末页盖顶且切页无反应；
            // `if/else` 条件链同理不折叠。与注册入口同口径——二者皆为纯属性变换、不摘节点，
            // 故不涉及 layout_results 锁步，可安全放进本 catch_unwind 闭包。
            WidgetFactory::fold_stack_layouts(&mut children);
            // 动态片段同样要抓 inline 快照 + 应用全局 Style / 展开 `var(--token)`：
            // 此前直接把 parse_layout 的原始树塞进插槽，导致片段里的 inline token
            // （如 path_animation.ui 移动块的 `var(--primary)`）与 class 语义样式全部不生效，
            // 且换肤重放也缺 inline 基线。与主链路 parse_layout_cached 同口径。
            crate::ui::style_sheet::capture_inline(&children);
            crate::ui::style_sheet::apply_to_tree(&mut children);
            children
        })) { children } else {
            let head: String = content_ui.chars().take(160).collect();
            tracing::error!(
                "update_region: slot '{}' 片段 DSL 解析失败（非法词法/语法），已保留原区域不变。片段开头: {}",
                slot, head
            );
            return false;
        };

        // 动态片段同样可能声明 VisualState/VisualStateTransition/ImplicitAnimation：
        // 与主视图注册期同口径，先按片段单独 locate 再锁步摘除三类结构标签，避免它们作为
        // 「未知组件标签」建件，并让声明能并入本视图的 WidgetRegistry 驱动状态跃变/隐式补间。
        let mut fragment_layouts = huiyu_gui_ui::tree::locate::locate(&new_children);
        let collected_states = WidgetFactory::collect_state_declarations(&mut new_children, &mut fragment_layouts);

        let mut view_registry = VIEW_REGISTRY.write().unwrap();
        let view_info = match view_registry.get_mut(view_id) {
            Some(v) => v,
            None => return false,
        };

        let (win_w, win_h, dpi) =
            (view_info.window_width, view_info.window_height, view_info.dpi);

        // 2. 定位插槽节点，记录其子树旧组件 id（含自身），替换其 children。
        let removed_ids: Vec<u64>;
        let slot_id: u64;
        {
            let node = if let Some(n) = Self::find_component_mut_by_id(&mut view_info.components, slot) { n } else {
                tracing::debug!("update_region: slot '{}' not found in view {}", slot, view_id);
                return false;
            };
            slot_id = node.id;
            // 拆子树前先检测旧子树是否含 Scene3D（须在 children 被替换前读）：若含，须失效
            // present 侧 3D 视口缓存——旧子树的 widget 已随替换 drop，但缓存里的旧 id 视口
            // 无人剔除，增量帧会沿用缓存继续合成（切页后 3D 残影「去不掉」根因）。与 Html/
            // Video 同理，3D 合成状态脱离 widget 树存活，须显式清理。查不到本视图归属窗口
            // （异常时序）则退化为全窗失效——宁多刷不可留残影。置位后由稍后的 present 消费。
            #[cfg(feature = "3d")]
            {
                if node.children.iter().any(Self::subtree_has_scene3d) {
                    let targets = match crate::app::app::Application::get_window_id_by_view_id(view_id) {
                        Some(w) => vec![w],
                        None => crate::app::app::Application::get_all_window_ids(),
                    };
                    for w in targets {
                        crate::render3d::collector::invalidate_3d_viewports(w);
                    }
                }
            }
            let mut ids = Vec::new();
            Self::collect_subtree_ids(node, &mut ids);
            ids.push(slot_id);
            removed_ids = ids;
            node.children = new_children;
        }

        // 3. 以真实窗口尺寸重算整树布局（header/左侧坐标不变；仅插槽内部变化）。
        //    须与 navigate/resize/初次建窗同口径应用常驻层内缩：win_w/win_h 为整窗尺寸，
        //    若直接按整窗定位插槽，重建后的内容（如设计器预览白布 preview_slot）会忽略常驻条
        //    让位、按 x=0 铺满，从而覆盖停靠侧常驻层。无常驻锚点时退化为普通整窗定位。
        //    ⚠ 本函数持 VIEW_REGISTRY 写锁直到末尾 `drop(view_registry)`，故不能走读 VIEW_REGISTRY 的
        //    `persistent_anchors_for`（会自死锁）——直接用已在手的 `view_info.get_ui_name()` 门控。
        //    窗口反查只用全程 `try_*` 的 [`Application::try_window_id_of_view`](crate::app::app::Application::try_window_id_of_view)：
        //    它不碰 VIEW_REGISTRY、拿不到锁就当作未知窗口（降级走全局策略），不会因持写锁而自死锁。
        let window = view_info.owner_window.or_else(|| crate::app::app::Application::try_window_id_of_view(view_id));
        let anchors = if crate::ui::persistent_layer::is_retained_for(window, view_info.get_ui_name()) {
            crate::ui::persistent_layer::anchors_for(window)
        } else {
            Vec::new()
        };
        let new_layouts = if anchors.is_empty() {
            huiyu_gui_ui::tree::locate::locate_with_size(&view_info.components, win_w, win_h)
        } else {
            let (dx, dy, aw, ah) =
                crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
            let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&view_info.components, aw.max(1.0) as u32, ah.max(1.0) as u32);
            crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
            l
        };
        view_info.layout_results = new_layouts;

        // 4. 清理旧子树在映射表中的残留项。
        let removed = |id: u64| removed_ids.contains(&id);
        view_info.callback_handlers.retain(|(wid, _), _| !removed(*wid));
        view_info.attr_bindings.retain(|wid, _| !removed(*wid));
        view_info.layout_bindings.retain(|wid, _| !removed(*wid));
        view_info.options_bindings.retain(|entry| !removed(entry.1));
        view_info.bindings.retain(|_, wid| !removed(*wid));
        // 失效点：绑定表按被销毁 id 摘除后派生索引即陈旧（下一步可能提前 return，
        // 故在此处就翻失效位）⇒ 陈旧索引把属性推给已销毁 widget 的静默 bug 被堵住。
        // 本函数持有 VIEW_REGISTRY 写锁直到末尾 `drop(view_registry)`，其间不会有最小重放
        // 回表，故下面第 5 步的局部重登记由本次失效一并覆盖。
        view_info.invalidate_attr_index();
        // Web 端 Html/Video 是浏览器原生叠加层（iframe / `<video>`），生命周期不随 widget 树：
        // 旧片段里的组件被 drop（连同插槽 ScrollView 一起替换）后，元素仍挂在 DOM 上（视频还会
        // 继续出声）。故在拆旧子树前快照本视图全部叠加句柄，重建后与现存句柄求差关闭。
        // 无 webview/VideoOps 注入（桌面默认）时本段零开销。
        let overlays_before: (Vec<String>, Vec<String>);
        {
            let mut reg = view_info.widget_registry.lock().unwrap();
            overlays_before = Self::collect_overlay_handles(&reg);
            reg.drop_widgets(&removed_ids);
        }

        // 5. 取出插槽节点及其布局，仅重建该子树 widget。
        let slot_comp = Self::find_component_ref(&view_info.components, slot_id);
        let slot_layout = Self::find_layout_ref(&view_info.layout_results, slot_id);
        let (comp, lay) = match (slot_comp, slot_layout) {
            (Some(c), Some(l)) => (c.clone(), l.clone()),
            _ => return false,
        };

        let overlays_after: (Vec<String>, Vec<String>);
        {
            let widget_registry = view_info.widget_registry.clone();
            let mut reg = widget_registry.lock().unwrap();
            // 回灌本次片段摘出的状态机/隐式动画声明，并剪掉旧子树宿主的声明（主视图声明保留）。
            reg.merge_state_declarations(&removed_ids, collected_states);
            let mut reverse = HashMap::new();
            // 局部重建同样为插槽子树算出继承底色：以插槽节点自身底色为种子（parent_ctx=None，
            // 插槽通常是自带底色的独立区域，如 ScrollView），使片段内无显式底色的 Label 不再铺白。
            let mut bg_map = HashMap::new();
            crate::component::widget::widget_trait::compute_inherited_bg_map(std::slice::from_ref(&comp), None, &mut bg_map);
            Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: std::slice::from_ref(&comp), layout_results: std::slice::from_ref(&lay), registry: &mut reg, callback_handlers: &mut view_info.callback_handlers, bindings: &mut view_info.bindings, reverse_bindings: &mut reverse, options_bindings: &mut view_info.options_bindings, attr_bindings: &mut view_info.attr_bindings, layout_bindings: &mut view_info.layout_bindings, dpi, bg_map: &bg_map, parent_id: None });
            reg.extend_reverse_bindings(reverse);
            // 仅把插槽区域标脏：增量重绘会由该 widget 铺满自身矩形，覆盖旧内容。
            reg.mark_dirty(slot_id);
            overlays_after = Self::collect_overlay_handles(&reg);
            // 局部重建改变了插槽子树的组件集合 → 用权威 view_info.components 刷新焦点链快照。
            reg.set_focus_source(&view_info.components);
        }

        tracing::debug!("update_region: view {} slot '{}' rebuilt ({} old ids removed)", view_id, slot, removed_ids.len());
        // 释放 VIEW_REGISTRY 写锁后同步 Html：局部刷新可能增删/移动插槽内的 Html 组件。
        drop(view_registry);
        Self::sync_html_for_view(view_id);
        Self::sync_video_for_view(view_id);
        // 关闭已随旧片段移除的叠加层：句柄仍存在于新片段者保留（元素不重建、播放不中断，
        // 如媒体页内局部刷新）；已消失者必须显式 close，否则 iframe/`<video>` 脱离页面继续存活。
        Self::close_stale_overlays(
            view_id,
            &overlays_before.0,
            &overlays_after.0,
            &overlays_before.1,
            &overlays_after.1,
        );
        // advice 10.6：插槽片段整体换掉后，旧片段里的 `Surface` 若已不在树上，其层在此归还（与整树重建同口径）。
        Self::release_orphan_stream_layers(crate::app::app::Application::try_window_id_of_view(view_id));
        true
    }

    /// 递归查找 `id` 属性等于 `slot` 的组件节点（可变）。
    fn find_component_mut_by_id<'a>(components: &'a mut [Component], slot: &str) -> Option<&'a mut Component> {
        for component in components.iter_mut() {
            let matches = match component.attributes.get("id") {
                Some(AttrValue::String(s)) => s == slot,
                _ => false,
            };
            if matches {
                return Some(component);
            }
            if !component.children.is_empty()
                && let Some(found) = Self::find_component_mut_by_id(&mut component.children, slot) {
                    return Some(found);
                }
        }
        None
    }

    /// 收集节点所有后代组件 id（不含自身）。
    fn collect_subtree_ids(component: &Component, out: &mut Vec<u64>) {
        for child in &component.children {
            out.push(child.id);
            Self::collect_subtree_ids(child, out);
        }
    }

    /// 判断组件子树中是否含有 Scene3D 节点（按 DSL tag 判定，不依赖 widget 注册表覆盖面：
    /// 内层 ScrollView 等容器中的 Scene3D 不一定进主注册表）。供 `update_region` 拆除
    /// 插槽子树前检测，命中则失效 present 侧 3D 视口缓存。
    #[cfg(feature = "3d")]
    fn subtree_has_scene3d(component: &Component) -> bool {
        if component.tag == "Scene3D" {
            return true;
        }
        component.children.iter().any(Self::subtree_has_scene3d)
    }

    /// 按组件 id 查找组件引用。
    fn find_component_ref(components: &[Component], id: u64) -> Option<&Component> {
        for component in components {
            if component.id == id {
                return Some(component);
            }
            if let Some(found) = Self::find_component_ref(&component.children, id) {
                return Some(found);
            }
        }
        None
    }

    /// 按布局 id 查找 LayoutResult 引用。
    fn find_layout_ref(layouts: &[LayoutResult], id: u64) -> Option<&LayoutResult> {
        for layout in layouts {
            if layout.id == id {
                return Some(layout);
            }
            if let Some(found) = Self::find_layout_ref(&layout.children, id) {
                return Some(found);
            }
        }
        None
    }

    // [未使用] 整个工作区中无调用者
    // pub fn update_window_view_id(window_id: u64, old_view_id: ViewId, new_view_id: ViewId) -> bool {
    //     let registry = VIEW_REGISTRY.read().unwrap();
    //     if let Some(_view_info) = registry.get(new_view_id) {
    //         true
    //     } else {
    //         false
    //     }
    // }

    fn build_widgets_recursive(args: BuildWidgetsRecursiveArgs<'_>) {
    let BuildWidgetsRecursiveArgs { components, layout_results, registry, callback_handlers, bindings, reverse_bindings, options_bindings, attr_bindings, layout_bindings, dpi, bg_map, parent_id } = args;
        for (component, layout) in components.iter().zip(layout_results.iter()) {
            if component.tag == "Window" {
                if !component.children.is_empty() && !layout.children.is_empty() {
                    // Window 非 widget，不作为父节点：子件沿用当前 parent_id（顶层为 None）。
                    Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &component.children, layout_results: &layout.children, registry, callback_handlers, bindings, reverse_bindings, options_bindings, attr_bindings, layout_bindings, dpi, bg_map, parent_id });
                }
                continue;
            }
            
            // `GridItemLayout` 是 GridView 的单元委托模板（与 `ListItemLayout` 同规矩）——
            // 它在 `create_widget("GridView")` 里被取走当模板反复实例化，自身不是 widget。
            // 漏入本跳过列表的后果与下面 TabTemplate 那次真机修复完全一样：主递归会对它调
            // create_widget 落未知分支，并继续递归把模板里的 Label/Image 当真实件建进主注册表
            // （拿不到数据上下文，只会画出 `$name` 字面量），渲染侧再落 registry.get 空 → 幽灵块。
            // 宿主自渲染的结构子标签（CarouselItem/CollapseItem/BreadcrumbItem/Step/MaskCutout/
            // Entity3D/Light）由各自父件在 create_widget 内就地解析消费，不是独立 widget；
            // 主递归到此止步，避免对它们调 create_widget 落未知标签告警。
            if component.tag == "CarouselItem" || component.tag == "CollapseItem" || component.tag == "BreadcrumbItem" || component.tag == "Step" || component.tag == "MaskCutout" || component.tag == "Entity3D" || component.tag == "Light" {
                continue;
            }

            if component.tag == "Option" || component.tag == "Radio" || component.tag == "GridItemLayout" || component.tag == "ListItemLayout" || component.tag == "TreeItemLayout" || component.tag == "TableRowLayout" || component.tag == "TableColumnLayout" || component.tag == "Column" || component.tag == "TabPage" || component.tag == "TabItem" || component.tag == "TabTemplate" || component.tag == "PageTemplate" || component.tag == "TabContentTemplate" || component.tag == "TabItemLayout" || component.tag == "TabLabelTemplate" || component.tag == "TabLeading" || component.tag == "TabTrailing" || component.tag == "DropdownItem" {
                // TabPage/TabItem 的子组件绑定需要递归注册
                // 改用全表版收集（同 Dialog/Splitter）——页内件的 @event 回调与
                // {{}} 属性绑定（attr_bindings）也须登记，否则绑定重放推不进页内 Code、
                // @input 查不到 handler；旧三表版 register_tab_inner_bindings 只收 data/options。
                // （真机修复）：命名内容模板池节点 TabTemplate/PageTemplate/TabContentTemplate
                // 与 TabPage/TabItem 同列——它们不创建独立 widget（内容经 register_template 收进
                // Tab 的模板池），若漏入本跳过列表则主递归会对它调 create_widget 落未知分支、
                // 并继续递归其内 Code 把模板件建进主注册表（覆盖标签条致其不可见）。
                if (component.tag == "TabPage" || component.tag == "TabItem" || component.tag == "TabTemplate" || component.tag == "PageTemplate" || component.tag == "TabContentTemplate") && !component.children.is_empty() {
                    // Tab 页也改传 include_click=true，与 Dialog/Drawer/FloatLayout/Splitter
                    // 同一口径。此前 Tab 页页内件的 @click 只靠 value 冒泡，而 `handle_content_press` 的
                    // 通用按下兜底臂是「以子件 id 冒泡 Click、value 留空」——B 通道自定义组件
                    // 写在 Tab 页里时 id 直查与 value 兜底两条路都取不到 handler，静默失效。跳过臂一并扫全。
                    Self::register_dialog_inner_bindings(RegisterDialogInnerBindingsArgs { components: &component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings, include_click: true });
                    Self::register_dnd_caps_tree(&component.children, registry);
                }
                if component.tag == "TabPage" || component.tag == "TabItem" {
                    Self::collect_tab_page_hidden_binding(component, layout_bindings);
                }
                continue;
            }

            // hidden 组件：不创建控件、不派发事件（display:none 全链路截断，布局层已推
            // 零尺寸空占位保证与 components 逐位 zip 对齐），但**仍须登记它的 {{}} 绑定**：
            // 如 `hidden: {{meta_text == ""}}` 的状态徽标初始隐藏，若跳过登记，转为可见后
            // `text: {{status_label}}` / `data-status: {{data_status}}` 永远推不到该控件（advice #56）。
            if huiyu_gui_ui::tree::locate::is_hidden_component(component) {
                Self::register_hidden_subtree_bindings(
                    std::slice::from_ref(component), registry, callback_handlers, bindings,
                    reverse_bindings, options_bindings, attr_bindings, layout_bindings,
                );
                continue;
            }
            
            if let Some(widget) = create_widget(component, layout, dpi) {
                // 无显式 background-color 的 Label 注入「最近纯色祖先」底色，替代旧「恒铺主题 surface(白)」
                // 语义，避免在非白底容器上出现白框/白字吞没。详见 widget_trait::apply_inherited_bg。
                crate::component::widget::widget_trait::apply_inherited_bg(&widget, component, bg_map);
                registry.insert(layout.id, widget.clone());
                // 声明式 `focused: true`（如内联重命名 Input）：建件后即置为当前焦点，
                // 双击进入编辑态后可直接打字，无需再点一次输入框。
                if component.tag != "FloatLayout"
                    && crate::component::widget::widget_trait::get_attr_bool(component, "focused").unwrap_or(false) {
                    registry.focus_by_id_on_build(layout.id);
                }
                // FloatLayout 声明 `focused: true` 时，焦点指针指向其内部已聚焦的内容子件：
                // `focused_host_id` 据此进入宿主作用域，使内联编辑框在双击后可直接打字。
                if component.tag == "FloatLayout"
                    && crate::component::widget::widget_trait::get_attr_bool(component, "focused").unwrap_or(false)
                    && let Ok(w) = widget.lock()
                    && let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>()
                    && let Some(cid) = fl.focused_inner_id() {
                        registry.focus_inner_id_on_build(cid);
                    }
                tracing::debug!("Inserted widget id={} for tag={}", layout.id, component.tag);
                // 主递归落入注册表 → 据入参 parent_id 登记父链，供冒泡检测自内向外走链。
                if let Some(pid) = parent_id {
                    registry.set_parent(layout.id, pid);
                }

                // （通道①·DSL 声明式）：解析组件块里的 `stop-propagation` 属性，按声明把该件
                // 登记进注册表的冒泡阻断配置——与 E3 global_api 折叠到同一 `stop_propagation_config`，
                // 判据唯一、不分叉。取值 `true`/`all`/`*` = 阻断全部可冒泡事件；`"click"`/`"click,change"`
                // = 仅阻断列出的事件族；不写该属性 = 零登记、照旧上抛（向后兼容）。
                if let Some(v) = component.attributes.get("stop-propagation") {
                    if let Some(events) = parse_stop_propagation(v) { registry.mark_widget_stop(layout.id, events) } else { tracing::debug!(
                        "widget id={} 的 stop-propagation 取值 {:?} 无法识别，忽略（不改冒泡语义）",
                        layout.id, v
                    ) }
                }

                // 方案 C：把 DSL `id:` 登记为 dsl_id → widget_id 索引，使「能否按 id 寻址」与
                // 组件类型解耦——任何 tag 只要写了 `id:` 就可被 `global_api::with_widget_by_id`
                // 命中，无需自带 `id` 字段或覆写 `Widget::dsl_id`。只登记进主表的件；宿主内部件
                // （ScrollView/Tab 页/Splitter 面板等）仍走下钻路径。
                if let Some(huiyu_gui_ui::tree::tokenizer::AttrValue::String(dsl_id)) = component.attributes.get("id") {
                    registry.register_dsl_id(dsl_id, layout.id);
                }

                // ScrollView：写入自身 registry id，供其 set_scroll_offset 在滚动时
                // 冒泡 @scroll 事件（事件源 id 与 @scroll 回调注册的 layout.id 一致）。
                if component.tag == "ScrollView"
                    && let Some(widget_ptr) = registry.get(layout.id)
                        && let Ok(mut w) = widget_ptr.lock()
                            && let Some(scroll) = w.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                                scroll.self_id = layout.id;
                                // 同步把 DSL 里 `ScrollView { id: "..." }` 的字符串 id 写入控件字段，
                                // 供 WidgetRegistry::with_scrollview_by_id 按 DSL id 命中本容器
                                // （分屏对比双 ScrollView 滚动同步等程序化操作）。未指定时留空串。
                                if let Some(AttrValue::String(s)) = component.attributes.get("id") {
                                    scroll.id = s.clone();
                                }
                            }

                // 自动注册可见的浮动组件到 Overlay 层
                // SpeedDial 纳入其中：整树重建（切页/缩放）后按新坐标重注册，消除旧 Overlay
                // 闭包捕获的过期坐标导致的位置错位/闪烁。
                if (component.tag == "Popup" || component.tag == "Dialog" || component.tag == "Drawer" || component.tag == "FloatLayout" || component.tag == "SpeedDial")
                    && let Some(widget_ptr) = registry.get(layout.id)
                        && let Ok(w) = widget_ptr.lock() {
                            let should_register = if let Some(popup) = w.as_any().downcast_ref::<crate::component::widget::popup::Popup>() {
                                popup.is_visible
                            } else if let Some(dialog) = w.as_any().downcast_ref::<crate::component::widget::dialog::Dialog>() {
                                dialog.is_visible
                            } else if let Some(drawer) = w.as_any().downcast_ref::<crate::component::widget::drawer::Drawer>() {
                                drawer.is_visible
                            } else if let Some(fl) = w.as_any().downcast_ref::<crate::component::widget::float_layout::FloatLayout>() {
                                fl.is_visible
                            } else if let Some(sd) = w.as_any().downcast_ref::<crate::component::widget::speed_dial::SpeedDial>() {
                                sd.is_visible
                            } else {
                                false
                            };
                            drop(w);
                            if should_register
                                && let Ok(mut w) = widget_ptr.lock() {
                                    if let Some(popup) = w.as_any_mut().downcast_mut::<crate::component::widget::popup::Popup>() {
                                        let overlay = popup.create_overlay_entry(layout.id, registry.window_width, registry.window_height);
                                        registry.register_overlay(overlay);
                                    } else if let Some(dialog) = w.as_any_mut().downcast_mut::<crate::component::widget::dialog::Dialog>() {
                                        let overlay = dialog.create_overlay_entry(layout.id, registry.window_width, registry.window_height);
                                        registry.register_overlay(overlay);
                                    } else if let Some(drawer) = w.as_any_mut().downcast_mut::<crate::component::widget::drawer::Drawer>() {
                                        let overlay = drawer.create_overlay_entry(layout.id, registry.window_width, registry.window_height);
                                        registry.register_overlay(overlay);
                                    } else if let Some(fl) = w.as_any_mut().downcast_mut::<crate::component::widget::float_layout::FloatLayout>() {
                                        let overlay = fl.create_overlay_entry(layout.id, registry.window_width, registry.window_height);
                                        registry.register_overlay(overlay);
                                    } else if let Some(sd) = w.as_any_mut().downcast_mut::<crate::component::widget::speed_dial::SpeedDial>() {
                                        let overlay = sd.create_overlay_entry(layout.id);
                                        registry.register_overlay(overlay);
                                    }
                                }
                        }
            }
            
            Self::register_attr_bindings_for_component(
                component, layout.id, registry, callback_handlers, bindings,
                reverse_bindings, options_bindings, attr_bindings, layout_bindings,
            );
            
            if component.tag == "ScrollView" {
                // ScrollView 内部自行渲染子组件（content template），不走主递归，避免重复创建导致双重渲染
                if !component.children.is_empty() {
                    Self::register_scrollview_inner_bindings(&component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings);
                    // 内层子件的 DnD 能力位同样要登记（主递归到不了它们）
                    Self::register_dnd_caps_tree(&component.children, registry);
                    // FormItem 在 ScrollView 内容模板里时主递归止步于宿主，走到不到下面的 FormItem 臂 ⇒
                    // 表单字段关联（form_fields/form_initial_values）从未登记，validate/reset 静默 no-op。
                    // 经 update_region 注入 content_slot 的表单页正是此路径，补一条深登记（BUG-001/002）。
                    Self::register_form_items_deep(&component.children, registry);
                }
            } else if component.tag == "Badge" {
                // Badge 内部自行创建并渲染子组件（保证徽标标记覆盖内容之上），不走主递归
                if !component.children.is_empty() {
                    Self::register_badge_inner_bindings(&component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings);
                    Self::register_dnd_caps_tree(&component.children, registry);
                }
            } else if component.tag == "Dialog" || component.tag == "Drawer" || component.tag == "FloatLayout" {
                // Dialog/Drawer/FloatLayout 是浮层组件：内容子组件由宿主内部创建并持有（不进主 registry、不走主递归），
                // 但它们的 @change/@input 回调与 {{}} 数据绑定仍需按子组件 id 注册，
                // 供事件下钻/绑定回推经宿主的 set_inner_widget_attr / find_widget_by_id 命中。
                // follow-up：`@click` 也按子件 id 直查（include_click=true）。按下落在内容子件上时
                // 已被 `handle_mouse_click` 门面换进 HostScope 走通用链，链内 Button 只发
                // `Event::new(Click, 子件 id)`、**value 为空**；宿主 `hit_content_child` 的「value=handler 名」
                // 冒泡现在只对未换表的面板 chrome/✕/遮罩成立。不登记 (子件 id, Click) ⇒ callback_route
                // 两条路（id 直查 / value 兜底）都取不到 handler ⇒ 抽屉·对话框里的按钮 @click 静默失效。
                if !component.children.is_empty() {
                    Self::register_dialog_inner_bindings(RegisterDialogInnerBindingsArgs { components: &component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings, include_click: true });
                    Self::register_dnd_caps_tree(&component.children, registry);
                }
            } else if component.tag == "Splitter" {
                // Splitter 面板子件由 create_widget 内 build_children 创建并内部持有
                // （不进主 registry、不走主递归），但其 {{}} 绑定与 @event 回调仍需按子件 id 注册
                // （同 Dialog 范式，复用同一登记函数；SplitterPanel 纯布局壳属性由 is_layout_attr 过滤）。
                // M 修复：Splitter 子件点击以子件自身 cid 冒泡，故 include_click=true 按 id 直查注册 @click，
                // 使 SplitterPanel 内 Tree/Table 的行级 @click（如项目树 click_tree_item）能被派发，
                // 且事件 value 留空保证回调 `key` 从 item_data 正确取到行数据路径。
                if !component.children.is_empty() {
                    Self::register_dialog_inner_bindings(RegisterDialogInnerBindingsArgs { components: &component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings, include_click: true });
                    Self::register_dnd_caps_tree(&component.children, registry);
                }
            } else if component.tag == "MenuBar" || component.tag == "ToolBar" || component.tag == "SpeedDial" || component.tag == "Dropdown" {
                // 头部/浮层自渲染容器：其子标签（Menu/MenuItem/MenuSeparator、ToolButton、SpeedDialItem、
                // DropdownItem）是宿主 create_widget 阶段就地解析并内部消费的结构子件（含各自 @click handler
                // 名，点击经宿主 registry id + 事件 value 兜底路由派发），不建独立 widget、不进主 registry。
                // 主递归到此必须止步——否则对这些结构子件调 create_widget 会落  A6「未知标签」告警。
                // 宿主自身节点属性的 @event/绑定已在上面一轮循环按 layout.id 登记，无需在此下钻。
            } else if !component.children.is_empty() && !layout.children.is_empty() {
                Self::build_widgets_recursive(BuildWidgetsRecursiveArgs { components: &component.children, layout_results: &layout.children, registry, callback_handlers, bindings, reverse_bindings, options_bindings, attr_bindings, layout_bindings, dpi, bg_map, parent_id: Some(layout.id) });
            }

            // Tab 控件的子组件（TabPage/TabItem/TabTemplate）不走主布局引擎，layout.children 为空，
            // 但仍需注册其内部子组件的绑定与回调（改全表版，并覆盖命名模板池 TabTemplate：
            // 页内 Code 的 @input 与 text:{{...}} 重放都依子件 component.id 登记才能命中）
            if component.tag == "Tab" && !component.children.is_empty() {
                let mut page_idx = 0usize;
                for tab_page in &component.children {
                    if tab_page.tag == "TabPage" || tab_page.tag == "TabItem" {
                        Self::collect_tab_page_hidden_binding(tab_page, layout_bindings);
                        // advice #33：`TabPage { data-count: {{field}} }` 声明式逐页 header_vars，
                        // 以 `page:{idx}:{var}` 伪属性登记到 Tab 自身的 attr_bindings；
                        // 页索引只计 TabPage/TabItem（跳过 TabItemLayout 等模板插槽）。
                        for (attr_name, attr_value) in &tab_page.attributes {
                            if let Some(var_key) = attr_name.strip_prefix("data-")
                                && let AttrValue::Interpolation(field_name) = attr_value {
                                    attr_bindings.entry(component.id).or_default()
                                        .push((format!("page:{page_idx}:{var_key}"), field_name.clone()));
                                }
                        }
                        page_idx += 1;
                    }
                    if (tab_page.tag == "TabPage" || tab_page.tag == "TabItem" || tab_page.tag == "TabTemplate") && !tab_page.children.is_empty() {
                        // 与上面主递归跳过臂同步改为 include_click=true（两处同语义、易漏其一）。
                        Self::register_dialog_inner_bindings(RegisterDialogInnerBindingsArgs { components: &tab_page.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings, include_click: true });
                        // 页面内容子件由 Tab 内部持有，能力位需按 id 另行登记
                        Self::register_dnd_caps_tree(&tab_page.children, registry);
                    }
                }
            }

            // FormItem：将其字段子控件与表单项关联，供失焦/变更自动校验与整体校验/重置使用。
            // 字段控件在注册表中的 id 即其 component.id（布局以其 id 落位）。
            if component.tag == "FormItem"
                && let Some(field) = component.children.iter().find(|c| c.tag != "Popup" && c.tag != "Dialog" && c.tag != "Drawer") {
                    registry.register_form_item(layout.id, field.id);
                }

            // A3 静态双路径：读 `draggable`/`drop-target` 字面量登记 DnD 能力位
            //（运行期 {{}} 绑定经 WidgetRegistry::set_widget_attr 拦截，两处都接）。
            Self::apply_dnd_caps(component, layout.id, registry);
            // M32：读 `gesture-enabled` 字面量登记手势 opt-in（运行期 {{}} 走 set_widget_attr 拦截）。
            Self::apply_gesture_caps(component, layout.id, registry);
        }
    }

    /// M32：读 DSL 声明的 `gesture-enabled` 字面量，登记为手势识别 opt-in。
    /// 字面量真值 `true`/`1`/`on`；`{{field}}` 绑定走 set_widget_attr 运行期腿（双路径铁律）。
    /// `gesture-threshold` 的解析由识别器 `GestureThresholds` 承担，此处只消费开关以免门禁⑭空登记。
    fn apply_gesture_caps(component: &Component, id: u64, registry: &mut WidgetRegistry) {
        let enabled = match component.attributes.get("gesture-enabled") {
            Some(AttrValue::Bool(b)) => *b,
            Some(AttrValue::String(s)) => matches!(s.as_str(), "true" | "1" | "on"),
            _ => false,
        };
        if enabled {
            registry.set_gesture_enabled(id, true);
        }
        // gesture-threshold 是识别器可调阈值（见 event/gesture.rs::GestureThresholds）；
        // 字面量在此读出、交给识别器的入口预留（默认阈值覆盖大多数场景）。
        let _threshold = component.attributes.get("gesture-threshold");
    }

    ///  A3/C0：读一条 DSL 声明的 `draggable`/`drop-target` 字面量并写入能力位集合。
    ///
    /// 能力位只认字面量真值（`true`/`1`/`on`）；`{{field}}` 绑定走 `set_widget_attr` 拦截，
    /// 遵循 ReadMe §11.3「静态 + 运行期两处都接」铁律。
    fn apply_dnd_caps(component: &Component, id: u64, registry: &mut WidgetRegistry) {
        let truthy = |name: &str| -> bool {
            match component.attributes.get(name) {
                Some(AttrValue::Bool(b)) => *b,
                Some(AttrValue::String(s)) => matches!(s.as_str(), "true" | "1" | "on"),
                _ => false,
            }
        };
        let dr = truthy("draggable");
        let dt = truthy("drop-target");
        if dr || dt {
            registry.set_drag_caps(id, dr, dt);
        }
        // 常驻层把手：`layer-dock: "ui/rail"` = 拖它换该层停靠边，
        // `layer-strip: "ui/rail"` = 拖它改该层条带厚度（两者自带 draggable，无需再声明）。
        // 字面量只认字符串 ui_name；`{{field}}` 形式走 set_widget_attr 拦截（同一双路径铁律）。
        for (name, mode) in [
            ("layer-dock", crate::ui::persistent_layer::LayerHandleMode::Move),
            ("layer-strip", crate::ui::persistent_layer::LayerHandleMode::Resize),
        ] {
            if let Some(AttrValue::String(ui_name)) = component.attributes.get(name) {
                registry.set_layer_handle(id, ui_name, mode);
            }
        }
    }

    /// 递归登记**容器内层子件**的 DnD 能力位。
    ///
    /// 容器（ScrollView/Dialog/Drawer/FloatLayout/Badge/Splitter/TabPage）的子件由宿主内部创建并持有，
    /// 不进主注册表、不走主递归——历史上内层声明的 `draggable`/`drop-target` 被静默丢弃：
    /// 示例页内容整体注入 `content_slot` ScrollView，故 B1~B4 与 C2 的拖拽演示既起不来也收不到
    /// `@drop`。能力位本身是按 id 存的集合，配合 `WidgetRegistry::dnd_widget`/`Widget::dnd_inner_find`
    /// 的下钻寻址，内层声明即与顶层组件同等生效。
    ///
    /// 走的是**组件树**而非布局树（内层无 LayoutResult），故独立于主递归；嵌套容器一并覆盖。
    fn register_dnd_caps_tree(components: &[Component], registry: &mut WidgetRegistry) {
        for component in components {
            Self::apply_dnd_caps(component, component.id, registry);
            if !component.children.is_empty() {
                Self::register_dnd_caps_tree(&component.children, registry);
            }
        }
    }

    /// 递归注册 ScrollView 内部子组件的绑定信息
    /// ScrollView 的子组件由其内部模板延迟创建（CachedWidget），不走 WidgetRegistry，
    /// 但它们的 data/options 等绑定仍需注册到 bindings/options_bindings，以便数据同步时能找到目标；
    /// @event 回调（如内部 Slider 的 @input/@change）同样需以 component.id 注册到
    /// callback_handlers，否则 ScrollView 冒泡的事件在 WidgetFactory::dispatch_event 中查不到 handler。
    ///
    /// **布局类属性走 `layout_bindings`（与主递归同口径）**：`width/height/padding/…/hidden` 的
    /// `{{}}` 绑定若混进 `attr_bindings`，`set_widget_attr` 只改控件自身矩形、既不重排父/兄弟、
    /// 也不会被 locate 消费（locate 读的是组件属性树）——尤其条件分支组件脱糖出的 `hidden: {{表达式}}`
    /// 落在 ScrollView 内时，若不入 layout_bindings，`apply_layout_bindings` 永不解析回填，组件树里
    /// 的 `hidden` 恒为 `AttrValue::Expression`，`is_hidden_component` 判不出 ⇒ 互斥分支全显。
    /// 故这里按 `is_layout_attr` 分流到 layout_bindings（该表不随重建清空，是布局绑定唯一真源，
    /// 反应式跨重建保留）。示例中此前无「ScrollView 内动态布局属性」用例，此分流对存量页面零回归。
    /// 递归登记 ScrollView（及嵌套容器）内容子树里的 FormItem↔字段关联。
    ///
    /// 主递归 [`Self::build_widgets_recursive`] 走到 ScrollView 就止步（内容子件由宿主自持、
    /// 不进主注册表），因此其 FormItem 臂（见 build_widgets_recursive 末尾）覆盖不到
    /// "表单页经 update_region 注入 content_slot ScrollView" 这一路径——`form_fields` 恒空，
    /// `validate_form_by_ui_name`/`reset_form_fields_by_ui_name` 静默 no-op（BUG-001/002）。
    /// 本函数只补登记关联（字段 id 用 component.id，与 ScrollView 内件的 template_id 同源），
    /// 不建件、不碰绑定表；运行期读写统一走 WidgetRegistry 的 deep 变体（下钻 inner cache）。
    fn register_form_items_deep(components: &[Component], registry: &mut WidgetRegistry) {
        for component in components {
            if component.tag == "FormItem"
                && let Some(field) = component.children.iter().find(|c| {
                    c.tag != "Popup" && c.tag != "Dialog" && c.tag != "Drawer"
                        && !huiyu_gui_ui::tree::locate::is_hidden_component(c)
                }) {
                    registry.register_form_item(component.id, field.id);
                }
            if !component.children.is_empty() {
                Self::register_form_items_deep(&component.children, registry);
            }
        }
    }

    fn register_scrollview_inner_bindings(
        components: &[Component],
        bindings: &mut HashMap<String, u64>,
        reverse_bindings: &mut HashMap<u64, String>,
        options_bindings: &mut Vec<(String, u64)>,
        callback_handlers: &mut HashMap<(u64, EventType), String>,
        attr_bindings: &mut HashMap<u64, Vec<(String, String)>>,
        layout_bindings: &mut HashMap<u64, Vec<(String, String)>>,
    ) {
        for component in components {
            // 跳过不需要处理的标签
            // `GridItemLayout` 与 `ListItemLayout` 同族模板标签，判据见主递归处的说明。
            if component.tag == "Option" || component.tag == "Radio" || component.tag == "GridItemLayout" || component.tag == "ListItemLayout" || component.tag == "TreeItemLayout" || component.tag == "TableRowLayout" || component.tag == "TableColumnLayout" || component.tag == "Column" || component.tag == "DropdownItem" {
                continue;
            }

            // 注册绑定
            for (attr_name, attr_value) in &component.attributes {
                // @event 回调注册（含 @click）：内容子件点击的事件源 id 就是该子件自己的
                // template_id（SV 通用按下兜底臂、List/Tree/Table 行级提交 push 的事件均
                // 不带 handler 名 value），不登记 (子件 id, Click) 则 callback_route 查不到、
                // 回调永不执行—— A5 自定义组件 @click 断链的根因。内部 Button 的事件
                // value 虽自带 handler 名可走兜底，但登记后命中的 handler 名与其一致，语义不变。
                if let Some(event_name) = attr_name.strip_prefix('@')
                    && let AttrValue::String(handler) = attr_value {
                        if event_name == "filter-method" {
                            callback_handlers.insert((component.id, EventType::Filter), handler.clone());
                        } else if let Some(event_type) = EventType::from_dsl(event_name) {
                            callback_handlers.insert((component.id, event_type), handler.clone());
                        }
                    }
                if let AttrValue::Interpolation(field_name) = attr_value {
                    if attr_name == "options" || attr_name == "data" || attr_name == "model" || attr_name == "pages" {
                        options_bindings.push((field_name.clone(), component.id));
                    } else if Self::is_layout_attr(attr_name) {
                        // 布局类属性（含条件折叠出的 hidden）走 layout_bindings 通道，同主递归。
                        Self::push_layout_binding(layout_bindings, component.id, attr_name, field_name);
                    } else {
                        bindings.insert(field_name.clone(), component.id);
                        reverse_bindings.insert(component.id, field_name.clone());
                        // 内部组件的 {{}} 属性绑定同样登记 attr_bindings，
                        // 供 apply_attr_bindings 初始/回调后推送（经 set_widget_attr 兜底穿透）
                        attr_bindings.entry(component.id).or_default().push((attr_name.clone(), field_name.clone()));
                        // 内层同语义，绑定文本×wrap_content×Label/Button 额外进布局通道。
                        // ecg-mis 业务树写在 content_slot ScrollView 内 ⇒ 本臂是关键落点。
                        if Self::is_wrap_bound_text_candidate(attr_name, component) {
                            Self::push_layout_binding(layout_bindings, component.id, attr_name, field_name);
                        }
                    }
                }
                // 表达式绑定（同主路径，不入 bindings/reverse_bindings）；布局类分流到 layout_bindings。
                if let AttrValue::Expression(expr) = attr_value
                    && let Some(wrapped) = Self::wrap_expr_binding(attr_name, expr) {
                        if Self::is_layout_attr(attr_name) {
                            Self::push_layout_binding(layout_bindings, component.id, attr_name, &wrapped);
                            // 与主递归同口径的登记埋点：内层分流此前无任何日志，真机一旦出现
                            // 「互斥分支全显」，无法区分「折叠/分流没跑到」与「跑到了但运行期未重放」。
                            tracing::debug!(
                                "Registered layout expression binding (inner): {expr} -> widget id={} (attr={})",
                                component.id, attr_name
                            );
                        } else {
                            attr_bindings.entry(component.id).or_default().push((attr_name.clone(), wrapped.clone()));
                            // 内层表达式文本同主递归——wrap_content 候选额外进布局通道。
                            if Self::is_wrap_bound_text_candidate(attr_name, component) {
                                Self::push_layout_binding(layout_bindings, component.id, attr_name, &wrapped);
                            }
                        }
                    }
                // 反引号模板：内含 {{field}} 时登记单向绑定（同主路径）；布局类分流到 layout_bindings。
                if let AttrValue::Template(tmpl) = attr_value
                    && tmpl.contains("{{") && attr_name != "options" && attr_name != "data" && attr_name != "model" {
                        if Self::is_layout_attr(attr_name) {
                            Self::push_layout_binding(layout_bindings, component.id, attr_name, tmpl);
                        } else {
                            attr_bindings.entry(component.id).or_default().push((attr_name.clone(), tmpl.clone()));
                            // 内层模板同主递归。
                            if Self::is_wrap_bound_text_candidate(attr_name, component) {
                                Self::push_layout_binding(layout_bindings, component.id, attr_name, tmpl);
                            }
                        }
                    }
                if let Some(tmpl) = Self::quoted_interpolation_expr(attr_name, attr_value) {
                    attr_bindings.entry(component.id).or_default().push((attr_name.clone(), tmpl));
                }
            }

            // Badge 子组件由 Badge 内部持有并经 id 转发 Click 事件，
            // 其内部（含 @click）需按子组件 id 注册到 callback_handlers
            if component.tag == "Badge" && !component.children.is_empty() {
                Self::register_badge_inner_bindings(&component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings);
            }

            // 递归处理子组件（Repeater 的委托子节点是克隆母版，不建 widget、不登记其 {{字段}}，
            // 否则模板字段会被视图级绑定在烤入期消费成空；展开项作为兄弟节点在别处正常登记）。
            if component.tag != "Repeater" && !component.children.is_empty() {
                Self::register_scrollview_inner_bindings(&component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings);
            }
        }
    }

    /// 布局类绑定入表的唯一写法（去重 + 保序）：主递归、ScrollView 内层与各浮层/页内登记器共用。
    ///
    /// 口径与 [`Self::is_layout_attr`] 配对：`width/height/margin/weight/hidden…` 的 `{{}}` 绑定
    /// **只能**进这张表——`attr_bindings` 那条通道经 `set_widget_attr` 只改控件自身矩形，既不重排
    /// 父/兄弟、也不被 locate 消费；而本表由 [`Self::apply_layout_bindings`] 解析后烘回组件树再整树重排，
    /// 才是布局属性的唯一真源（此前各内层登记器缺这条通道，页内/浮层内的尺寸与显隐绑定被静默丢弃）。
    fn push_layout_binding(
        layout_bindings: &mut HashMap<u64, Vec<(String, String)>>,
        id: u64,
        attr_name: &str,
        expr: &str,
    ) {
        let list = layout_bindings.entry(id).or_default();
        let pair = (attr_name.to_string(), expr.to_string());
        if !list.contains(&pair) {
            list.push(pair);
        }
    }

    /// advice #56：双引号字符串里写 `color: "{{status_fg}}"` / `background-color: "{{status_bg}}"`
    /// 时，tokenizer 产 `AttrValue::String`（而非 Interpolation/Template），此前从不登记为绑定，
    /// 活件样式属性插值因此全量/最小两条重放路径都不下发。与反引号模板同口径登记单向属性绑定，
    /// 求值经 `eval_binding_expr` → `resolve_expr_style_tokens` 展开 `var(--token)`。
    fn quoted_interpolation_expr(attr_name: &str, attr_value: &AttrValue) -> Option<String> {
        if matches!(attr_name, "options" | "data" | "model" | "pages") || Self::is_layout_attr(attr_name) {
            return None;
        }
        match attr_value {
            AttrValue::String(s) if s.contains("{{") => Some(s.clone()),
            _ => None,
        }
    }

    /// 单个组件的属性/事件绑定登记（主递归与隐藏子树共用唯一出口，避免两处漂移）。
    #[allow(clippy::too_many_arguments)]
    fn register_attr_bindings_for_component(
        component: &Component,
        id: u64,
        registry: &mut WidgetRegistry,
        callback_handlers: &mut HashMap<(u64, EventType), String>,
        bindings: &mut HashMap<String, u64>,
        reverse_bindings: &mut HashMap<u64, String>,
        options_bindings: &mut Vec<(String, u64)>,
        attr_bindings: &mut HashMap<u64, Vec<(String, String)>>,
        layout_bindings: &mut HashMap<u64, Vec<(String, String)>>,
    ) {
        for (attr_name, attr_value) in &component.attributes {
            if let Some(event_name) = attr_name.strip_prefix('@') {
                if event_name == "filter-method" {
                    if let AttrValue::String(handler) = attr_value {
                        callback_handlers.insert((id, EventType::Filter), handler.clone());
                        tracing::debug!("Registered Filter handler for widget id={}: {}", id, handler);
                        if let Some(widget_ptr) = registry.get(id)
                            && let Ok(mut w) = widget_ptr.lock() {
                                w.set_attr("filter-method", handler);
                            }
                    }
                } else if let Some(event_type) = EventType::from_dsl(event_name)
                    && let AttrValue::String(handler) = attr_value {
                        callback_handlers.insert((id, event_type), handler.clone());
                        tracing::debug!("Registered {:?} handler for widget id={}: {}", event_type, id, handler);
                        match event_type {
                            EventType::GlobalKeyDown => registry.mark_global_keydown(id),
                            EventType::GlobalKeyUp => registry.mark_global_keyup(id),
                            _ => {}
                        }
                    }
            }

            if let AttrValue::Interpolation(field_name) = attr_value {
                // advice #33：`Tab { pages: {{field}} }` 走数据通道，不落 attr_bindings。
                if attr_name == "options" || attr_name == "data" || attr_name == "model" || attr_name == "pages" {
                    options_bindings.push((field_name.clone(), id));
                    tracing::debug!("Registered options binding: {} -> widget id={} (attr_name={})", field_name, id, attr_name);
                } else if Self::is_layout_attr(attr_name) {
                    Self::push_layout_binding(layout_bindings, id, attr_name, field_name);
                    tracing::debug!("Registered layout binding: {} -> widget id={} (attr={})", field_name, id, attr_name);
                } else {
                    bindings.insert(field_name.clone(), id);
                    reverse_bindings.insert(id, field_name.clone());
                    attr_bindings.entry(id).or_default().push((attr_name.clone(), field_name.clone()));
                    if Self::is_wrap_bound_text_candidate(attr_name, component) {
                        Self::push_layout_binding(layout_bindings, id, attr_name, field_name);
                    }
                    tracing::debug!("Registered binding: {} -> widget id={} (attr={})", field_name, id, attr_name);
                }
            }
            if let AttrValue::Expression(expr) = attr_value
                && let Some(wrapped) = Self::wrap_expr_binding(attr_name, expr) {
                    if Self::is_layout_attr(attr_name) {
                        Self::push_layout_binding(layout_bindings, id, attr_name, &wrapped);
                        tracing::debug!("Registered layout expression binding: {expr} -> widget id={} (attr={})", id, attr_name);
                    } else {
                        attr_bindings.entry(id).or_default().push((attr_name.clone(), wrapped.clone()));
                        if Self::is_wrap_bound_text_candidate(attr_name, component) {
                            Self::push_layout_binding(layout_bindings, id, attr_name, &wrapped);
                        }
                        tracing::debug!("Registered expression binding: {expr} -> widget id={} (attr={})", id, attr_name);
                    }
                }
            if let AttrValue::Template(tmpl) = attr_value
                && tmpl.contains("{{") && attr_name != "options" && attr_name != "data" && attr_name != "model" {
                    if Self::is_layout_attr(attr_name) {
                        Self::push_layout_binding(layout_bindings, id, attr_name, tmpl);
                        tracing::debug!("Registered layout template binding: {:?} -> widget id={} (attr={})", tmpl, id, attr_name);
                    } else {
                        attr_bindings.entry(id).or_default().push((attr_name.clone(), tmpl.clone()));
                        if Self::is_wrap_bound_text_candidate(attr_name, component) {
                            Self::push_layout_binding(layout_bindings, id, attr_name, tmpl);
                        }
                        tracing::debug!("Registered template binding: {:?} -> widget id={} (attr={})", tmpl, id, attr_name);
                    }
                }
            // advice #56：`color: "{{field}}"` 这类双引号样式插值也须纳入绑定表。
            if let Some(tmpl) = Self::quoted_interpolation_expr(attr_name, attr_value) {
                attr_bindings.entry(id).or_default().push((attr_name.clone(), tmpl));
            }
        }
    }

    /// 初始隐藏子树的绑定登记（advice #56）：不建控件、不注册事件回调，只把 `{{}}` 属性 /
    /// 布局绑定按相同 id 登记进表，使 `hidden` 由假变真（显示）时重放能立刻送达。
    #[allow(clippy::too_many_arguments)]
    fn register_hidden_subtree_bindings(
        components: &[Component],
        registry: &mut WidgetRegistry,
        callback_handlers: &mut HashMap<(u64, EventType), String>,
        bindings: &mut HashMap<String, u64>,
        reverse_bindings: &mut HashMap<u64, String>,
        options_bindings: &mut Vec<(String, u64)>,
        attr_bindings: &mut HashMap<u64, Vec<(String, String)>>,
        layout_bindings: &mut HashMap<u64, Vec<(String, String)>>,
    ) {
        for component in components {
            let id = component.id;
            Self::register_attr_bindings_for_component(
                component, id, registry, callback_handlers, bindings,
                reverse_bindings, options_bindings, attr_bindings, layout_bindings,
            );
            if component.children.is_empty() {
                continue;
            }
            match component.tag.as_str() {
                "ScrollView" => Self::register_scrollview_inner_bindings(
                    &component.children, bindings, reverse_bindings, options_bindings,
                    callback_handlers, attr_bindings, layout_bindings,
                ),
                "Badge" => Self::register_badge_inner_bindings(
                    &component.children, bindings, reverse_bindings, options_bindings,
                    callback_handlers, attr_bindings,
                ),
                "Dialog" | "Drawer" | "FloatLayout" | "Splitter" | "Tab" => Self::register_dialog_inner_bindings(
                    RegisterDialogInnerBindingsArgs {
                        components: &component.children, bindings, reverse_bindings,
                        options_bindings, callback_handlers, attr_bindings, layout_bindings,
                        include_click: true,
                    },
                ),
                _ => Self::register_hidden_subtree_bindings(
                    &component.children, registry, callback_handlers, bindings,
                    reverse_bindings, options_bindings, attr_bindings, layout_bindings,
                ),
            }
        }
    }

    /// 首帧/新视图的「就地收集」：`vi.layout_bindings` 表要等 [`Self::build_widgets_recursive`]
    /// 建件时才逐条登记（`Registered binding` 日志），而建窗 / 导航路径的
    /// [`Self::resolve_layout_bindings_for_rebuild`] 在 locate **前**就要拿它烘
    /// `hidden: {{表达式}}`。本函数按建件登记**同一判据**（数据源三属性排除 / [`Self::is_layout_attr`]
    /// 分流 / 三种绑定形态 / wrap 文本通道 / 自渲染结构容器与 Badge 不下钻 / Repeater 委托不下探）
    /// 从组件树就地收集，由调用方**写回 `vi.layout_bindings`**：解析烘写会让这些属性的绑定形态
    /// 消失、建件递归不会再登记它们——表若只活在临时变量里，[`Self::apply_layout_bindings`]
    /// 这条布局重放通道对这批绑定就此失联；而建件递归对「本次求值失败、保持绑定形态」的条目
    /// 还会补登记一次，[`Self::push_layout_binding`] 的去重保证不会出现重复条目。
    ///
    /// 与建件登记的唯一已知差异：`hidden: {{表达式}}` 尚未解析时无法判定隐藏子树
    /// （[`huiyu_gui_ui::tree::locate::is_hidden_component`] 只看具体值），故首帧隐藏的子树的
    /// 布局绑定也会被收集——它们不参与建件，值不随模型变化时签名保持稳定，稳态零额外重建。
    /// 收集 `TabPage`/`TabItem` 自身的 `hidden` 绑定（不建件的结构子标签）。
    /// 布局重放将表达式烘成 `AttrValue::String("true"/"false")` 后，Tab 建件臂读到它并
    /// 调用 `set_page_hidden`，使页签显隐、命中跳过与选中钳制随模型变化。
    fn collect_tab_page_hidden_binding(
        component: &Component,
        out: &mut HashMap<u64, Vec<(String, String)>>,
    ) {
        if let Some(attr_value) = component.attributes.get("hidden") {
            match attr_value {
                AttrValue::Interpolation(field) => {
                    Self::push_layout_binding(out, component.id, "hidden", field);
                }
                AttrValue::Expression(expr) => {
                    if let Some(wrapped) = Self::wrap_expr_binding("hidden", expr) {
                        Self::push_layout_binding(out, component.id, "hidden", &wrapped);
                    }
                }
                AttrValue::Template(tmpl) if tmpl.contains("{{") => {
                    Self::push_layout_binding(out, component.id, "hidden", tmpl);
                }
                _ => {}
            }
        }
    }

    fn collect_layout_bindings_from_tree(
        components: &[Component],
        out: &mut HashMap<u64, Vec<(String, String)>>,
    ) {
        for component in components {
            // 与主递归（build_widgets_recursive）同口径的「自身登记 / 子件下钻」矩阵。
            let (collect_self, drill) = match component.tag.as_str() {
                // Window 非 widget：自身属性从不登记，子件照常参与主递归。
                "Window" => (false, true),
                // 宿主自渲染的结构子标签（主递归跳过列表）：不是独立 widget，不登记、不下钻。
                "CarouselItem" | "CollapseItem" | "BreadcrumbItem" | "Step" | "MaskCutout"
                | "Entity3D" | "Light" => (false, false),
                // 纯数据模板标签（主递归跳过列表）：不建件、不登记。
                "Option" | "Radio" | "GridItemLayout" | "ListItemLayout" | "TreeItemLayout"
                | "TableRowLayout" | "TableColumnLayout" | "Column" | "DropdownItem" => (false, false),
                // Tab 页容器：自身不建件，但页内子件经 register_dialog_inner_bindings 同口径登记。
                "TabPage" | "TabItem" | "TabTemplate" | "PageTemplate" | "TabContentTemplate" => (false, true),
                // advice #33：TabItemLayout / TabLabelTemplate / TabLeading / TabTrailing 是
                // TabControl 按逐页 header_vars 自行实例化的模板子树，绝不下钻进视图级布局/属性
                // 绑定通道——否则模板内的 `hidden: {{dirty == 0}}` 等逐页条件会被视图级
                // apply_layout_bindings 拿视图模型求值（报「未知字段 dirty」且烘成错误值）。
                "TabItemLayout" | "TabLabelTemplate" | "TabLeading" | "TabTrailing" => (false, false),
                // 自渲染结构容器：子件由宿主 create_widget 就地消费，不进布局通道（主递归同款）。
                "MenuBar" | "ToolBar" | "SpeedDial" | "Dropdown" => (true, false),
                // Badge 内层只进 attr_bindings（register_badge_inner_bindings 无 layout 参数）。
                "Badge" => (true, false),
                // Repeater 委托子节点不下探（行数据由 expand_repeater_content 克隆后另行重排）。
                "Repeater" => (true, false),
                _ => (true, true),
            };
            // TabPage/TabItem 自身不建件，但其 `hidden: {{field}}` 必须进布局绑定表
            // （与 `build_widgets_recursive` 的跳过臂共用同一收集器，两条建表路径同口径）。
            if matches!(component.tag.as_str(), "TabPage" | "TabItem") {
                Self::collect_tab_page_hidden_binding(component, out);
            }
            if collect_self {
                for (attr_name, attr_value) in &component.attributes {
                    let is_data_slot = matches!(attr_name.as_str(), "options" | "data" | "model");
                    match attr_value {
                        AttrValue::Interpolation(field) => {
                            if is_data_slot {
                                // 与建件登记同口径：options/data/model 走 options_bindings，不进布局通道。
                            } else if Self::is_layout_attr(attr_name)
                                || Self::is_wrap_bound_text_candidate(attr_name, component)
                            {
                                Self::push_layout_binding(out, component.id, attr_name, field);
                            }
                        }
                        AttrValue::Expression(expr) => {
                            if let Some(wrapped) = Self::wrap_expr_binding(attr_name, expr)
                                && (Self::is_layout_attr(attr_name)
                                    || Self::is_wrap_bound_text_candidate(attr_name, component))
                                {
                                    Self::push_layout_binding(out, component.id, attr_name, &wrapped);
                                }
                        }
                        AttrValue::Template(tmpl)
                            if tmpl.contains("{{")
                                && !is_data_slot
                                && (Self::is_layout_attr(attr_name)
                                    || Self::is_wrap_bound_text_candidate(attr_name, component)) =>
                        {
                            Self::push_layout_binding(out, component.id, attr_name, tmpl);
                        }
                        _ => {}
                    }
                }
            }
            if drill && !component.children.is_empty() {
                Self::collect_layout_bindings_from_tree(&component.children, out);
            }
        }
    }

    /// 递归注册 Dialog 内部内容子组件的绑定信息。
    /// Dialog 是浮层组件，其内容子组件由 `create_widget("Dialog")` 内部经 `build_content_children`
    /// 创建并由 Dialog 自身持有（不进主 WidgetRegistry、不参与主布局/递归）。它们的
    /// `@change`/`@input`/`@select` 等回调按子组件 component.id 注册到 callback_handlers，
    /// `{{}}`/反引号数据绑定登记到 bindings/attr_bindings/options_bindings（以 component.id 为目标），
    /// 供事件下钻（Dialog.handle_* 冒泡的 pending_events）与绑定回推（经 set_widget_attr 兜底
    /// 穿透到 Dialog.set_inner_widget_attr）命中。
    ///
    /// **布局类属性走 layout_bindings**：`width/height/margin/weight/hidden…`
    /// 在旧口径里被本函数**直接放过**（注释写的「由宿主模板自行消费」其实不成立——宿主只读字面量），
    /// 于是写在 Tab 页 / 抽屉 / 对话框里的尺寸与显隐绑定既不进布局表、也不进属性表，改了模型毫无反应。
    /// 现与 register_scrollview_inner_bindings / 主递归共用同一张表、同一判据：解析后烘回组件树再整树重排。
    ///
    /// `include_click=true` 时把 `@click` 也按子件 `component.id` 直查注册——起
    /// **全部调用点均为 true**：Dialog/Drawer/FloatLayout、Splitter（follow-up）、
    /// ScrollView 内层（本就直接登记，不经本参数）、Tab 页（TabPage/TabItem/TabTemplate 两处）。
    /// 保留该形参只为让「新增宿主」显式表态；判据的唯一入口是下面两段派发口径。
    ///
    /// **为何  之后 Dialog 类必须为 true**：按下落在宿主内容子件上时，
    /// `WidgetRegistry::handle_mouse_click` 门面已把该宿主的内容子件临时主表化并走那条件了 35+ 组件的
    /// 通用链，链内 Button 只发 `Event::new(Click, 子件 id)`、**value 为空**；而宿主 `hit_content_child`
    /// 里「value=handler 名冒泡 → `dispatch_event` value 兜底」这条旧口径，如今只对**未换表**的
    /// 面板 chrome / 标题栏 / ✕ / 遮罩点击才成立。故不登记 (子件 id, Click) 时
    /// [`Self::callback_route`] 的 id 直查与 value 兜底两条路都取不到 handler ⇒ 子件 @click 静默失效。
    ///
    /// **不会双触发**：`callback_route` 先按 `(id, event_type)` 直查，命中即返回、**不再看** `event.value`；
    /// 未换表的旧冒泡链里 value 携带的 handler 名与直查结果是同一字符串，两条路径只会执行一次。
    ///
    /// Splitter 侧另有一层理由：其面板子件点击以子件自身 cid 为 `event.widget_id` 冒泡（见 splitter.rs
    /// `hit_content_child`），且 Tree/Table/List 这类「行级 @click」回调的 `key: Value` 参数
    /// 由宏优先读 `event.value`——若走 value 兜底把 handler 名塞进 event.value，`key` 会被
    /// 误读成 handler 名而非行数据路径。故这类子件必须以 id 直查注册、事件 value 留空，
    /// `key` 方能从 `item_data` 正确回落。
    ///
    /// **Tab 页同理**：`handle_content_press` 里内置 Button 走 `find_click_handler_for_button`
    /// 的 value 冒泡，而  的通用按下兜底臂是「`w.on_mouse_press` 自述已消费 → 以子件 id
    /// 冒泡 `Event::Click`、value 留空」——B 通道自定义组件写在 Tab 页里时，不登记 (子件 id, Click)
    /// 同样静默失效，故两处调用都已改为 true。判据不变：直查命中即返回、不看 value，双路径不会双触发。
    fn register_dialog_inner_bindings(args: RegisterDialogInnerBindingsArgs<'_>) {
    let RegisterDialogInnerBindingsArgs { components, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings, include_click } = args;
        for component in components {
            // 跳过纯数据模板标签（其本身不是可交互/可绑定控件）
            // 补 `GridItemLayout`（与 ListItemLayout 同族，判据见主递归处的说明）——
            // 浮层里写网格时，模板内的 `$字段` 若被当真实绑定登记，会在烤入期被视图级绑定
            // 消费成空（同 Repeater 委托母版那次踩坑）。
            // advice #33：Tab 的 header 模板与插槽由 TabControl 按逐页 header_vars 自行实例化，
            // 不进视图级绑定表（与 Repeater 委托母版同口径）。
            if component.tag == "Option" || component.tag == "GridItemLayout" || component.tag == "ListItemLayout" || component.tag == "TreeItemLayout" || component.tag == "TableRowLayout" || component.tag == "TableColumnLayout" || component.tag == "Column" || component.tag == "TabItemLayout" || component.tag == "TabLabelTemplate" || component.tag == "TabLeading" || component.tag == "TabTrailing" {
                continue;
            }

            // advice #38：Splitter / Dialog 等宿主内的 Tab，其 `TabPage { data-*={{field}} }`
            // 也须登记进 Tab 自身的 attr_bindings（走与 11293 主路径同一伪属性协议）。
            if component.tag == "Tab" {
                let mut page_idx = 0usize;
                for page in &component.children {
                    if matches!(page.tag.as_str(), "TabPage" | "TabItem") {
                        for (attr_name, attr_value) in &page.attributes {
                            if let Some(var_key) = attr_name.strip_prefix("data-")
                                && let AttrValue::Interpolation(field_name) = attr_value {
                                    attr_bindings.entry(component.id).or_default()
                                        .push((format!("page:{page_idx}:{var_key}"), field_name.clone()));
                                }
                        }
                        page_idx += 1;
                    }
                }
            }

            for (attr_name, attr_value) in &component.attributes {
                // @event 回调（include_click=true 时含 @click，一律按子件 id 直查；false 时跳过 @click，
                // 留给调用方自管的 value=handler 名冒泡路由——现仅剩 Tab 页，判据见本函数头注）
                if let Some(event_name) = attr_name.strip_prefix('@')
                    && (include_click || event_name != "click")
                        && let AttrValue::String(handler) = attr_value {
                            if event_name == "filter-method" {
                                callback_handlers.insert((component.id, EventType::Filter), handler.clone());
                            } else if let Some(event_type) = EventType::from_dsl(event_name) {
                                    callback_handlers.insert((component.id, event_type), handler.clone());
                        }
                        }
                if let AttrValue::Interpolation(field_name) = attr_value {
                    if attr_name == "options" || attr_name == "data" || attr_name == "model" || attr_name == "pages" {
                        options_bindings.push((field_name.clone(), component.id));
                    } else if Self::is_layout_attr(attr_name) {
                        // 布局类（含条件分支折叠出的 `hidden`）走 layout_bindings，
                        // 由 apply_layout_bindings 烘回组件树后整树重排——宿主自持的子件同样吃得到。
                        Self::push_layout_binding(layout_bindings, component.id, attr_name, field_name);
                    } else {
                        bindings.insert(field_name.clone(), component.id);
                        reverse_bindings.insert(component.id, field_name.clone());
                        attr_bindings.entry(component.id).or_default().push((attr_name.clone(), field_name.clone()));
                        // 浮层内层同主递归——绑定文本×wrap_content×Label/Button 额外进布局通道。
                        if Self::is_wrap_bound_text_candidate(attr_name, component) {
                            Self::push_layout_binding(layout_bindings, component.id, attr_name, field_name);
                        }
                    }
                }
                // 表达式绑定（不入 bindings/reverse_bindings）； 起布局类分流到
                // layout_bindings，与主递归 / ScrollView 内层同一张表、同一判据。
                if let AttrValue::Expression(expr) = attr_value
                    && let Some(wrapped) = Self::wrap_expr_binding(attr_name, expr) {
                        if Self::is_layout_attr(attr_name) {
                            Self::push_layout_binding(layout_bindings, component.id, attr_name, &wrapped);
                        } else {
                            attr_bindings.entry(component.id).or_default().push((attr_name.clone(), wrapped.clone()));
                            // 浮层内表达式同主递归。
                            if Self::is_wrap_bound_text_candidate(attr_name, component) {
                                Self::push_layout_binding(layout_bindings, component.id, attr_name, &wrapped);
                            }
                        }
                    }
                if let AttrValue::Template(tmpl) = attr_value
                    && tmpl.contains("{{") && attr_name != "options" && attr_name != "data" && attr_name != "model" {
                        if Self::is_layout_attr(attr_name) {
                            Self::push_layout_binding(layout_bindings, component.id, attr_name, tmpl);
                        } else {
                            attr_bindings.entry(component.id).or_default().push((attr_name.clone(), tmpl.clone()));
                            // 浮层内模板同主递归。
                            if Self::is_wrap_bound_text_candidate(attr_name, component) {
                                Self::push_layout_binding(layout_bindings, component.id, attr_name, tmpl);
                            }
                        }
                    }
                if let Some(tmpl) = Self::quoted_interpolation_expr(attr_name, attr_value) {
                    attr_bindings.entry(component.id).or_default().push((attr_name.clone(), tmpl));
                }
            }

            // 递归容器子件（VLayout/HLayout/Box 等），叶子按 id 登记；Repeater 委托子节点不下探（同上）。
            if component.tag != "Repeater" && !component.children.is_empty() {
                Self::register_dialog_inner_bindings(RegisterDialogInnerBindingsArgs { components: &component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings, layout_bindings, include_click });
            }
        }
    }

    /// 递归注册 Badge 内部子组件的绑定信息
    /// Badge 的子组件由工厂创建时内部持有（不进 WidgetRegistry，保证徽标 z-order），
    /// 其数据绑定注册到 bindings/options_bindings（以 component.id 为目标），
    /// @event 回调（含 @click——Badge 的事件转发以子组件 id 派发 Click 事件）
    /// 注册到 callback_handlers，供 WidgetFactory::dispatch_event 查找 handler。
    fn register_badge_inner_bindings(
        components: &[Component],
        bindings: &mut HashMap<String, u64>,
        reverse_bindings: &mut HashMap<u64, String>,
        options_bindings: &mut Vec<(String, u64)>,
        callback_handlers: &mut HashMap<(u64, EventType), String>,
        attr_bindings: &mut HashMap<u64, Vec<(String, String)>>,
    ) {
        for component in components {
            // 跳过不需要处理的标签
            // `GridItemLayout`（同族模板标签，判据见主递归处的说明）。
            if component.tag == "Option" || component.tag == "Radio" || component.tag == "GridItemLayout" || component.tag == "ListItemLayout" || component.tag == "TreeItemLayout" || component.tag == "TableRowLayout" || component.tag == "TableColumnLayout" || component.tag == "Column" {
                continue;
            }

            // 注册绑定
            for (attr_name, attr_value) in &component.attributes {
                // @event 回调注册（包括 @click：Badge 转发的内部 Button 点击以子组件 id 派发事件）
                if let Some(event_name) = attr_name.strip_prefix('@')
                    && let AttrValue::String(handler) = attr_value {
                        if event_name == "filter-method" {
                            callback_handlers.insert((component.id, EventType::Filter), handler.clone());
                        } else if let Some(event_type) = EventType::from_dsl(event_name) {
                            callback_handlers.insert((component.id, event_type), handler.clone());
                        }
                    }
                if let AttrValue::Interpolation(field_name) = attr_value {
                    if attr_name == "options" || attr_name == "data" || attr_name == "model" || attr_name == "pages" {
                        options_bindings.push((field_name.clone(), component.id));
                    } else {
                        bindings.insert(field_name.clone(), component.id);
                        reverse_bindings.insert(component.id, field_name.clone());
                        attr_bindings.entry(component.id).or_default().push((attr_name.clone(), field_name.clone()));
                    }
                }
                // 表达式绑定（同主路径，不入 bindings/reverse_bindings）
                if let AttrValue::Expression(expr) = attr_value
                    && let Some(wrapped) = Self::wrap_expr_binding(attr_name, expr) {
                        attr_bindings.entry(component.id).or_default().push((attr_name.clone(), wrapped));
                    }
                // 反引号模板：内含 {{field}} 时登记单向绑定（同主路径）
                if let AttrValue::Template(tmpl) = attr_value
                    && tmpl.contains("{{") && attr_name != "options" && attr_name != "data" && attr_name != "model" {
                    attr_bindings.entry(component.id).or_default().push((attr_name.clone(), tmpl.clone()));
                }
                if let Some(tmpl) = Self::quoted_interpolation_expr(attr_name, attr_value) {
                    attr_bindings.entry(component.id).or_default().push((attr_name.clone(), tmpl));
                }
            }

            // 递归处理子组件（Repeater 委托子节点不下探，同其余内层登记器）
            if component.tag != "Repeater" && !component.children.is_empty() {
                Self::register_badge_inner_bindings(&component.children, bindings, reverse_bindings, options_bindings, callback_handlers, attr_bindings);
            }
        }
    }

    fn render_widgets_recursive(
        render: &mut dyn Render,
        components: &[Component],
        layout_results: &[LayoutResult],
        registry: &WidgetRegistry
    ) {
        // 渲染所有普通组件（Select 不再需要特殊处理，下拉内容由 Overlay 层渲染）
        for (component, layout) in components.iter().zip(layout_results.iter()) {
            if component.tag == "Window" {
                // 整窗透明度同样走 `opacity` 作用域（窗口自绘在子递归内，故只需包住递归）
                render.push_alpha(huiyu_gui_ui::tree::locate::component_alpha(component));
                if !component.children.is_empty() && !layout.children.is_empty() {
                    Self::render_widgets_recursive(render, &component.children, &layout.children, registry);
                }
                render.pop_alpha();
                continue;
            }

            if component.tag == "Option" || component.tag == "Radio" || component.tag == "GridItemLayout" || component.tag == "ListItemLayout" || component.tag == "TreeItemLayout" || component.tag == "TableRowLayout" || component.tag == "TableColumnLayout" || component.tag == "Column" || component.tag == "TabPage" || component.tag == "TabItem" || component.tag == "TabTemplate" || component.tag == "PageTemplate" || component.tag == "TabContentTemplate" || component.tag == "TabItemLayout" || component.tag == "TabLabelTemplate" || component.tag == "TabLeading" || component.tag == "TabTrailing" {
                // TabPage/TabItem 由宿主 Tab 自渲染，不进主渲染递归。
                // （真机修复）：命名内容模板池节点 TabTemplate/PageTemplate/TabContentTemplate 同列——
                // 它们无主注册表 widget（内容经 register_template 收进 Tab 模板池），若漏入本跳过列表，
                // 主渲染递归会对它落 registry.get 空 → render_default 画出含标签名文字的深灰占位块
                //（真机上表现为编辑区标签条位置浮现 "TabTemplate"/"Code" 幽灵块）。
                continue;
            }

            // hidden 组件：跳过渲染。若不跳过，因其控件未创建会落入下面 else 分支的
            // render_layout_component→render_default，把零尺寸块连同 tag 文字画在左上角。
            if huiyu_gui_ui::tree::locate::is_hidden_component(component) {
                continue;
            }
            // P1-4：单节点 patch 置隐藏的件整棵子树跳过渲染（与 hidden 语义同口径）。
            if registry.is_widget_hidden(layout.id) {
                continue;
            }

            // （`opacity` 级联）：本件声明值压栈后，其**自绘 + 整棵子树**都落在该作用域内
            // （宿主类组件的内层子件在 `widget.render` 里自行绘制，同样命中）。压入的是自身声明值，
            // 与父链生效值的相乘在 `AlphaStack::push` 内完成 ⇒ 此处无需判等、无需回读栈顶；
            // 未声明时值为 255 = 恒等 ⇒ 存量页面逐位照旧（零语义变化）。
            // 取值一律走全局唯一真源 `widget_alpha_own`（键 = `Component.id` = `LayoutResult.id`）。
            // **这里绝不可再按 `component_alpha(component)` 每帧重灌**：那会把动画 / VisualState
            // / 绑定在运行期写入的生效值抹回 DSL 声明值，表现为「加了 transition 反而不生效、
            // 掉帧后透明度回跳」。seed 的唯一落点在 `create_widget`（所有件的唯一创建口，含宿主内层件）。
            // 唯一例外是 `registry.get` 落空的兜底节点（模板池 / 未建控件的容器）——它们没有 widget
            // 可写、也就没经过 create_widget seed ⇒ 就地按声明值补灌，保证仍能隐。
            // 配对位置：本迭代体内已无 `continue`/`return`，末尾统一 pop（见下方 `render.pop_alpha()`）。
            let widget_ptr = registry.get(layout.id);
            if widget_ptr.is_none() {
                crate::component::widget::widget_trait::set_widget_alpha_own(
                    layout.id,
                    huiyu_gui_ui::tree::locate::component_alpha(component),
                );
            }
            render.push_alpha(crate::component::widget::widget_trait::widget_alpha_own(layout.id));

            // 真实件档 GridView 的两条专用渲染判据（见下面注入子树的裁剪分支）。默认 `false` ⇒
            // 自绘档与所有存量页面逐位照旧。在这里判定而不是在下面 `else if` 里再锁一次 widget：
            // 本迭代已经持着这把锁，多取一次锁等于给每个网格多开一个竞争窗口。
            let mut grid_injected = false;
            if let Some(widget_ptr) = widget_ptr {
                if let Ok(mut widget) = widget_ptr.lock() {
                    // 滚动条"外挂"窗口最右边缘：主渲染循环渲染前把视口宽度告知 ScrollView
                    if let Some(scroll) = widget.as_any_mut().downcast_mut::<crate::component::widget::scrollview::ScrollView>() {
                        scroll.viewport_width = registry.window_width;
                    }
                    // `injected_window.is_some()` 与 `GridView::render` 的早退条件逐字相同：两侧一旦
                    // 分叉，就会出现「本件铺了底却没人画卡片」或「自绘格与真实卡片叠成双层」。
                    if widget
                        .as_any()
                        .downcast_ref::<crate::component::widget::grid_view::GridView>()
                        .is_some_and(|g| g.is_widget_delegate() && g.injected_window().is_some())
                    {
                        grid_injected = true;
                    }
                    // 全量/整树渲染必须清掉 Table/Tree 上一次性 hover 行裁剪，不能继承
                    // 上一次增量帧的局部绘制意图（否则只画一行，其余画面保留旧像素）。
                    widget.set_render_incremental(false);
                    widget.render(render);
                    // 主树徽标登记：供整页末尾统一合成重放标记（见 WidgetRegistry::render_badge_marks）。
                    // 仅主递归命中的 Badge 入表；ScrollView/Splitter/Tab/Dialog 自渲染子树内的徽标
                    // 不经此递归（其子件不进主注册表、由宿主内联渲染），天然排除，保留其视口裁剪内联标记。
                    if widget.as_any().downcast_ref::<crate::component::widget::badge::Badge>().is_some() {
                        registry.push_badge_mark(layout.id);
                    }
                }
            } else {
                Self::render_layout_component(render, component, layout);
            }

            if component.tag == "ScrollView" {
                // ScrollView 内部自行渲染其 content template 子组件，避免双重渲染
                // （不在此处递归渲染子组件）
            } else if component.tag == "Badge" {
                // Badge renders its own content children (content_widgets, see badge.rs::render); the
                // build side already excludes them from the main registry (bindings only, no widget).
                // Recursing here would miss registry.get and fall through render_default, drawing a dark
                // placeholder block with the tag name (ghost "Image"/"Label"). Mirror ScrollView/Splitter.
            } else if component.tag == "MenuBar" || component.tag == "ToolBar" {
                // MenuBar/ToolBar 自渲染其菜单条与下拉 Overlay；其 Menu/MenuItem 子节点
                // 不进主 registry。若在此递归主渲染，子节点会因 registry.get 落空而走
                // render_default 被画成深灰占位块（含 "MenuItem" 标签名文字）覆盖在头部之上。
            } else if component.tag == "SpeedDial" || component.tag == "Dropdown" {
                // SpeedDial / Dropdown 自渲染触发钮与子菜单 Overlay；其数据子项（SpeedDialItem /
                // DropdownItem）不进主 registry，递归主渲染会被画成深灰占位块。
            } else if component.tag == "Splitter" {
                // Splitter 自渲染其面板内容与分隔条；面板子件由 create_widget 内 build_children
                // 创建并内部持有（同 Dialog/ScrollView，见 build_widgets_recursive 的 Splitter 分支），
                // 不进主 registry。若在此递归主渲染，子件会因 registry.get 落空而走 render_default
                // 被画成含标签名文字的深灰占位块，覆盖在 Splitter 自绘的真实内容之上。
            } else if grid_injected {
                // 真实件档 GridView：单元是主注册表里的注入件，画在这里而不是 `GridView::render` 里。
                // 两条理由决定它不能直接落到下面的通用递归臂：
                // ① **必须裁剪**。主渲染递归全程不做 clip（`render_widgets_recursive` 头注），而注入
                //    窗口带一行 overscan、末行还常被视口切一半——不裁就画到网格矩形外面，压住下方
                //    兄弟组件；自绘档是靠自己的 `push_clip` 兜住的，这条链上没人兜。
                // ② **外框与滚动条必须压在卡片之上**。`GridView::render` 已在真实件档里只铺底，
                //    滚动条若跟着底一起画就会被卡片盖住（拖动时看不见滑块）。故子递归之后补一次
                //    `draw_top_chrome`，顺序与自绘档（铺底 → 画格 → 描边 → 滑块）等价。
                render.push_clip(
                    layout.x as i32,
                    layout.y as i32,
                    layout.width.max(0.0) as u32,
                    layout.height.max(0.0) as u32,
                );
                Self::render_widgets_recursive(render, &component.children, &layout.children, registry);
                render.pop_clip();
                if let Some(ptr) = registry.get(layout.id)
                    && let Ok(w) = ptr.lock()
                        && let Some(grid) = w
                            .as_any()
                            .downcast_ref::<crate::component::widget::grid_view::GridView>()
                        {
                            grid.draw_top_chrome(render);
                        }
            } else if !component.children.is_empty() && !layout.children.is_empty() {
                Self::render_widgets_recursive(render, &component.children, &layout.children, registry);
            }

            // 与上面 `push_alpha` 配对
            render.pop_alpha();
        }
        // Overlay 层由 render_dirty_window 负责渲染，不在这里渲染
    }

    fn render_layout_component(render: &mut dyn Render, component: &Component, layout: &LayoutResult) {
        let tag = component.tag.as_str();
        tracing::debug!("render_layout_component called for tag={}", tag);
        
        match tag {
            "Layout" | "VLayout" | "HLayout" | "LinearLayout" | "BoxLayout" | "GridLayout" | "FrameLayout" => {
                Self::render_layout(render, component, layout);
            }
            _ => {
                Self::render_default(render, component, layout);
            }
        }
    }

    fn render_layout(render: &mut dyn Render, component: &Component, layout: &LayoutResult) {
        tracing::debug!("render_layout called for tag={}", component.tag);
        let bg_color = Self::get_attr_color(component, "background")
            .unwrap_or(Color::rgba(30, 30, 35, 255));

        let rect = Rectangle::new(layout.x as i32, layout.y as i32, layout.width as i32, layout.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        if let Some((border_width, border_color)) = Self::parse_border(component) {
            tracing::debug!("Drawing border for tag={}", component.tag);
            Self::draw_border(render, layout.x, layout.y, layout.width, layout.height, border_width, border_color);
        }
    }

    fn render_default(render: &mut dyn Render, component: &Component, layout: &LayoutResult) {
        let bg_color = Color::rgba(40, 40, 45, 200);

        let rect = Rectangle::new(layout.x as i32, layout.y as i32, layout.width as i32, layout.height as i32);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        Self::draw_border(render, layout.x, layout.y, layout.width, layout.height, 1.0, Color::rgb(80, 80, 90));

        let text = component.tag.clone();
        let text_shape = Text::new((layout.x + 5.0) as i32, (layout.y + 15.0) as i32, text)
            .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(180, 180, 180))));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape, draw_attr)));
    }

    fn draw_border(render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, border_width: f32, color: Color) {
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));

        let top = Rectangle::new(x as i32, y as i32, width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));

        let bottom = Rectangle::new(x as i32, (y + height - border_width) as i32, width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));

        let left = Rectangle::new(x as i32, y as i32, border_width as i32, height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));

        let right = Rectangle::new((x + width - border_width) as i32, y as i32, border_width as i32, height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
    }

    /// 解析 `border` 简写（`1px solid #xxx`，也兼容 `AttrValue::Border` 与
    /// `border-color` + `border-width` 分写）。GridView 自绘档单元描边共用同一解析口径。
    pub(crate) fn parse_border(component: &Component) -> Option<(f32, Color)> {
        match component.attributes.get("border") {
            Some(AttrValue::Border(width_val, _style_val, color_val)) => {
                let width = match width_val.as_ref() {
                    AttrValue::Number(v, _) => *v,
                    _ => 1.0,
                };
                let color = match color_val.as_ref() {
                    AttrValue::Color(c) => crate::ui::builder::parse_color(c).unwrap_or(Color::rgb(255, 0, 0)),
                    AttrValue::String(s) => crate::ui::builder::parse_color(s).unwrap_or(Color::rgb(255, 0, 0)),
                    _ => Color::rgb(255, 0, 0),
                };
                tracing::debug!("Parsed border from AttrValue::Border: width={}, color=({},{},{})", width, color.red, color.green, color.blue);
                return Some((width, color));
            }
            Some(AttrValue::String(border)) => {
                tracing::debug!("Found border attribute: {}", border);
                let parts: Vec<&str> = border.split_whitespace().collect();
                let mut width = 1.0;
                let mut color = Color::rgb(255, 0, 0);
                
                for part in parts {
                    if part.ends_with("px") {
                        width = part.trim_end_matches("px").parse().unwrap_or(1.0);
                    } else if part == "solid" || part == "dashed" || part == "dotted" {
                    } else {
                        if let Some(c) = crate::ui::builder::parse_color(part) {
                            color = c;
                        }
                    }
                }
                
                tracing::debug!("Parsed border: width={}, color=({},{},{})", width, color.red, color.green, color.blue);
                return Some((width, color));
            }
            _ => {}
        }
        
        if let Some(border_color) = Self::get_attr_color(component, "border-color") {
            let border_width = Self::get_attr_float(component, "border-width").unwrap_or(1.0);
            return Some((border_width, border_color));
        }
        
        None
    }

    // [未使用] 无调用者（builder.rs / widget_trait.rs 中已有同名独立函数）
    // fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    //     match component.attributes.get(key) {
    //         Some(AttrValue::String(s)) => Some(s.clone()),
    //         Some(AttrValue::Color(c)) => Some(c.clone()),
    //         Some(AttrValue::Url(u)) => Some(u.clone()),
    //         _ => None,
    //     }
    // }

    fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
        match component.attributes.get(key) {
            Some(AttrValue::Number(v, _)) => Some(*v),
            _ => None,
        }
    }

    fn get_attr_color(component: &Component, key: &str) -> Option<Color> {
        match component.attributes.get(key) {
            Some(AttrValue::Color(c)) => crate::ui::builder::parse_color(c),
            Some(AttrValue::String(s)) => crate::ui::builder::parse_color(s),
            _ => None,
        }
    }
}














/// （通道①·DSL）：把组件块里的 `stop-propagation` 属性值解析为冒泡阻断范围。
///
/// 返回值三层语义，供 `build_widgets_recursive` 折叠到注册表的 `mark_widget_stop`：
/// - `Some(None)` = 阻断**全部**可冒泡事件（对应 `true` / `all` / `*`）；
/// - `Some(Some(list))` = 仅阻断 `list` 里的事件类型（对应 `"click"` / `"click,change"`）；
/// - `None` = 取值无法识别（`false`、空串、含非法事件名），调用方**忽略**、不改冒泡语义。
///
/// 事件名一律走 `EventType::from_str` 这一唯一权威源，不在本处另立名单（避免与 DSL `@event` 口径漂移）。
/// 只要有一项无法识别即整体判无效：绝不「部分生效」，防止用户少写/写错一个事件名就静默失去另一段阻断。
/// `stop-propagation` 取值解析的**单一事实源**（字符串侧）。构建期 DSL 字面量
/// （`"click,change"` / `"all"` / `true`）与运行期 `{{block}}` 绑定回灌（经
/// [`WidgetRegistry::set_widget_attr`] 传入的 `"true"` / `"click"` 等）两处都走它，杜绝两套口径漂移。
///
/// 返回：`Some(None)`=阻断全部可冒泡事件；`Some(Some(list))`=仅阻断列出的事件；
/// `None`=取值无法识别（`false`/空串/含非法事件名）。调用方据此决定「忽略」（构建期）
/// 或「撤销阻断」（运行期）。事件名一律走 [`EventType::from_str`] 这一唯一权威源。
pub(crate) fn parse_stop_propagation_str(t: &str) -> Option<Option<Vec<EventType>>> {
    let t = t.trim();
    if t.eq_ignore_ascii_case("all") || t == "*" || t.eq_ignore_ascii_case("true") {
        return Some(None);
    }
    if t.is_empty() {
        return None;
    }
    let mut list = Vec::new();
    for part in t.split(',') {
        let name = part.trim();
        if name.is_empty() {
            continue;
        }
        {
            let et = EventType::from_dsl(name)?;
            list.push(et)
        }
    }
    if list.is_empty() {
        None
    } else {
        Some(Some(list))
    }
}

fn parse_stop_propagation(value: &AttrValue) -> Option<Option<Vec<EventType>>> {
    match value {
        // `stop-propagation: true`（布尔）与裸 `true` 字符串都视为「阻断全部」。
        AttrValue::Bool(true) => Some(None),
        // 字符串 / 反引号模板：与运行期绑定回灌共用同一解析器（单一事实源）。
        AttrValue::String(s) | AttrValue::Template(s) => parse_stop_propagation_str(s),
        // 数字 / 颜色 / 插值绑定等静态不支持的形态：忽略（动态版走 set_widget_attr 运行期双路径 / E3 global_api）。
        _ => None,
    }
}







// update_region 拆除含 Scene3D 的插槽子树时，须失效 present 侧 3D 视口缓存（切页残影修复）。
// 检测函数按 DSL tag 判定，不依赖 widget 注册表覆盖面（内层容器里的 Scene3D 不一定进主表）。
#[cfg(all(test, feature = "3d"))]
mod scene3d_detection_tests {
    use super::*;

    fn tree(tag: &str, children: Vec<Component>) -> Component {
        let mut c = Component::new(tag.to_string());
        c.children = children;
        c
    }

    #[test]
    fn scene3d_direct_child_is_detected() {
        let root = tree("VLayout", vec![tree("Scene3D", vec![])]);
        assert!(WidgetFactory::subtree_has_scene3d(&root));
    }

    #[test]
    fn scene3d_in_nested_containers_is_detected() {
        let root = tree("VLayout", vec![tree("ScrollView", vec![tree("HLayout", vec![
            tree("Label", vec![]),
            tree("Scene3D", vec![]),
        ])])]);
        assert!(WidgetFactory::subtree_has_scene3d(&root), "深层容器内的 Scene3D 须被检出");
    }

    #[test]
    fn scene3d_as_root_is_detected() {
        let root = tree("Scene3D", vec![]);
        assert!(WidgetFactory::subtree_has_scene3d(&root));
    }

    #[test]
    fn subtree_without_scene3d_is_not_flagged() {
        let root = tree("VLayout", vec![
            tree("ScrollView", vec![tree("Button", vec![]), tree("Label", vec![])]),
            tree("Scene3DX", vec![]), // 近似 tag 不得误报
        ]);
        assert!(!WidgetFactory::subtree_has_scene3d(&root));
    }
}









// ====================  Loader 动态装载 · 判据 1-5 无头断言 ====================








// ==================== 常驻单测：advice §7.1 / §7.2 ====================











// ==================== 0.1.12 真机回归：标量诊断不得拦截单根 Tree 首次同步 ====================


// ==================== advice #31：启动孤儿视图的 on_create 延后至最终窗口 ====================


// ==================== advice #33：Tab 声明式 pages 与逐页 header_vars ====================


// ==================== advice #53：连续换肤重放须保留原始 var(--token) 引用 ====================

#[cfg(test)]
include!("../../core_tests/ui/widget_factory.rs");
