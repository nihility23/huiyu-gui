//! 事件类型定义模块
//! 定义了 GUI 系统中使用的核心事件数据结构，包括：
//! - 基础位置和尺寸类型（Pos, Size）
//! - 触摸点和拖拽数据结构
//! - 事件类型枚举
//! - 事件对象和内部事件枚举
//! - UI 消息类型和窗口句柄

use winit::keyboard::Key;
use crate::common::global::Mouse;
use huiyu_gui_common::Value;

/// 窗口标识符类型
pub type WindowId = u64;

/// 二维坐标点结构体
#[derive(Clone, Debug)]
pub struct Pos {
    /// X 轴坐标
    pub x: f32,
    /// Y 轴坐标
    pub y: f32,
}

/// 二维尺寸结构体
#[derive(Clone, Debug)]
pub struct Size {
    /// 宽度
    pub width: u32,
    /// 高度
    pub height: u32,
}

/// 触摸点结构体，用于表示触摸屏上的单个触摸点
#[derive(Clone, Debug)]
pub struct TouchPoint {
    /// 触摸点唯一标识符
    pub id: u64,
    /// 触摸点位置坐标
    pub pos: Pos,
    /// 触摸压力值（0.0 - 1.0）
    pub pressure: f32,
}

/// 拖拽数据结构体，用于存储拖拽操作时的数据信息
#[derive(Clone, Debug)]
pub struct DragData {
    /// 拖拽当前位置
    pub pos: Pos,
    /// 拖拽携带的数据字符串
    pub data: String,
}

impl Pos {
    /// 创建新的坐标点
    pub fn new(x: f32, y: f32) -> Self {
        Pos { x, y }
    }
}

impl Size {
    /// 创建新的尺寸对象
    pub fn new(width: u32, height: u32) -> Self {
        Size { width, height }
    }
}

impl TouchPoint {
    /// 创建新的触摸点
    /// 
    /// # 参数
    /// - `id`: 触摸点标识符
    /// - `x`: X 坐标
    /// - `y`: Y 坐标
    /// - `pressure`: 压力值
    pub fn new(id: u64, x: f32, y: f32, pressure: f32) -> Self {
        TouchPoint {
            id,
            pos: Pos::new(x, y),
            pressure,
        }
    }
}

impl DragData {
    /// 创建新的拖拽数据
    /// 
    /// # 参数
    /// - `x`: X 坐标
    /// - `y`: Y 坐标
    /// - `data`: 拖拽数据字符串
    pub fn new(x: f32, y: f32, data: String) -> Self {
        DragData {
            pos: Pos::new(x, y),
            data,
        }
    }
}

/// P1-6 `@drop` 落点语义快照：由框架按源组件树（布局树）与落点坐标计算，随 Drop 事件非破坏式携带。
///
/// 全部字段在无命中/无法定位时保持 `None`（旧消费方读旧字段的行为逐字不变）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropSemantics {
    /// 落点所在容器组件 id（通常即落点组件自身）。
    pub container_id: Option<u64>,
    /// 源树中从根到落点容器的 id 路径（`"a/b/c"`；非主树件退化为 `widget_parents` 父链）。
    pub container_path: Option<String>,
    /// 落点容器的标签/布局类型（如 `"VLayout"`/`"List"`/`"FloatLayout"`）。
    pub layout: Option<String>,
    /// 落点坐标命中的容器直接子件下标（按源树 `children` 顺序，面积最小者优先）。
    pub child_index: Option<usize>,
    /// 最近插入候选矩形（窗口逻辑像素）：
    /// 行级插入位（`resolve_drop_hint`）优先，其次命中子件矩形，再次容器自身矩形。
    pub candidate_rect: Option<(f32, f32, f32, f32)>,
}

/// 事件类型枚举
/// 定义了 GUI 系统中支持的所有事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType {
    /// 点击事件
    Click,
    /// 右键菜单事件（任意 widget 右键按下即派发，value="x,y" 窗口坐标，供 View 弹菜单定位）
    ContextMenu,
    /// 鼠标按下事件（Canvas 通用鼠标交互：携带画布局部坐标 "x,y"）
    MouseDown,
    /// 鼠标拖拽事件（Canvas 按下后移动，携带画布局部坐标 "x,y"）
    MouseDrag,
    /// 鼠标抬起事件（Canvas 拖拽结束，携带画布局部坐标 "x,y"）
    MouseUp,
    /// 鼠标悬停移动事件（未经按下拖拽、光标划过 Canvas 时触发，携带画布局部坐标 "x,y"）
    MouseMove,
    /// 鼠标进入事件（MouseArea：光标进入区域时触发，QML onEntered）
    MouseEnter,
    /// 鼠标离开事件（MouseArea：光标离开区域时触发，QML onExited）
    MouseLeave,
    /// 鼠标双击事件（MouseArea onDoubleClicked / Table 双击编辑等，携带局部坐标 "x,y"）
    DoubleClick,
    /// 鼠标滚轮事件（MouseArea onWheel，携带 "x,y,delta" 局部坐标与滚动增量）
    Wheel,
    // ===== 拖拽（DnD）事件族（基座）=====
    // 注册与派发全部复用既有 `callback_handlers`（DSL `@dragstart/@dragover/@drop/@dragend`
    // 经 `EventType::from_str` 映射），无需新登记点；坐标一律窗口逻辑像素绝对坐标。
    /// 拖拽起始事件：按下后移动越过起拖阈值时派发（value="x,y" 当前坐标）。
    DragStart,
    /// 拖拽经过事件：拖拽进行中光标每次移动派发（value="x,y" 当前坐标）。
    DragOver,
    /// 放置事件：拖拽在合法落点上方抬起提交时派发（value="x,y" 落点坐标）。
    Drop,
    /// 拖拽结束事件：拖拽收尾——未命中落点、Escape 取消或移出窗口时派发（value="x,y" 收尾坐标）。
    DragEnd,
    /// 获得焦点事件
    Focus,
    /// 失去焦点事件
    Blur,
    /// 值改变事件
    Change,
    /// 每页条数改变事件（Pagination size-changer 触发，value=新的 page_size）
    SizeChange,
    /// 输入事件
    Input,
    ///  光标位置回报事件（`@cursorchange`，value = `"line:col"`，均 0 基）。
    /// Code 在光标移动/编辑后随文本之外单独回报光标落点，供宿主状态栏实时刷新行列，
    /// 与 `@input`（携全文、驱动文本回写/撤销）解耦——纯移动不改文本、不入撤销栈。
    CursorChange,
    /// 断点切换事件（Code 行号槽点击，`@breakpoint`，value = 1 基行号）。
    BreakpointToggle,
    /// 清除事件
    Clear,
    /// 选择事件
    Select,
    /// 帧同步触发事件（FrameAnimation onTriggered）
    Triggered,
    /// 过滤事件（Select filterable 模式，filter_text 变化时触发）
    Filter,
    /// 确认事件（Dialog 确认按钮）
    Confirm,
    /// 取消事件（Dialog 取消按钮）
    Cancel,
    /// 关闭事件（Dialog 关闭按钮 / 点击蒙版 / Tab 标签页关闭 ×）
    Close,
    /// 新增事件（Tab addable 点击 + 追加标签页）
    Add,
    /// 表单字段校验事件（FormItem 校验完成时触发）
    Validate,
    /// 播放进度事件（Audio/Video 播放中周期性触发，携带当前位置秒数）
    Time,
    /// 播放结束事件（Audio/Video 播放到末尾时触发）
    Ended,
    /// 滚动事件（ScrollView 滚动偏移变化时触发，携带新的 scroll_offset）
    Scroll,
    /// 图片选择事件（RichEditor 图片按钮触发，交由 View 调用原生文件选择器）
    Image,
    /// 链接事件（RichEditor 链接按钮触发）
    Link,
    /// 键盘按下事件（聚焦的文本输入组件任意按键触发，value=按键名，如 "Enter"/"a"/"ArrowUp"）
    KeyDown,
    /// 键盘释放事件（聚焦的文本输入组件松键触发，value=按键名）
    KeyUp,
    /// 应用内全局键盘按下事件（value=组合编码，如 "Ctrl+s"/"Ctrl+Shift+d"/"Alt+F4"）。
    /// 需要强类型判定时用 `event.text().parse::<crate::event::Shortcut>()`；框架内部注册表与
    /// 命中判定已一律使用 `crate::event::Shortcut` 枚举，不再比较字符串。
    /// 与 `KeyDown` 的区别：**不要求任何组件聚焦**——只要窗口在前台即派发，
    /// 供声明 `@globalkeydown` 的组件（通常是 shell/根容器）或经
    /// `WidgetFactory::register_global_shortcut` 注册的快捷键触发。
    GlobalKeyDown,
    /// 应用内全局键盘释放事件（与 `GlobalKeyDown` 对称，value=组合编码）
    GlobalKeyUp,
    /// Html 网页加载状态事件（`@load`，value/item_data = "started" | "finished"）。
    /// 由各 backend 的 wry `on_page_load_handler` 经事件回投主线程后按句柄命中 Html 组件回调。
    HtmlLoad,
    /// Html 网页 → Rust 消息事件（`@message`，value/item_data = JS `window.ipc.postMessage` 的字符串载荷）。
    HtmlMessage,
    /// Html 导航事件（`@navigate`，value/item_data = 即将导航到的 URL）。
    HtmlNavigate,
    /// Html 文档标题变化事件（`@titlechange`，value/item_data = 新标题文本）。
    HtmlTitleChange,
    /// Html JS 求值结果事件（`@evalresult`，value/item_data = `evaluate_script_with_callback` 回传的 JSON 字符串）。
    HtmlEvalResult,
    /// Html 导航历史状态查询结果事件（`@historystate`，value/item_data = "can_back=true,can_forward=false"）。
    HtmlHistoryState,
    ///  Dropdown 菜单项命令事件（value = 被点击项的 command 字符串）。
    Command,
    ///  Dropdown 面板显隐变化事件（value = "true"/"false"）。
    VisibleChange,
    /// -B 后台任务结果回投事件（**不注册 DSL 名**，见 `EventType::from_str` 的说明）。
    ///
    /// 由 `app::background_task` 在后台段算完后经 [`UiMessage::TaskDone`] 投回 UI 泵、再按 token
    /// 派发给出 done handler：`value = Some(U64(token))`，载荷本体在进程侧表里，由
    /// `Task::take` 取回。之所以不给 `.ui` 写 `@taskdone`：本事件永远由框架自己发起，
    /// 暴露进 DSL 只会牵动 catalog / 设计器面板 / 文档四处同步而无实际收益。
    ///
    /// 与高频档表（`callback_pump::is_high_frequency`）**不相交**：本事件是离散回投，一次结果
    /// 一条派发，按表判据天然落低频档 ⇒ 收尾默认做一次数据回灌（「结果写回模型后画面自动跟上」）。
    /// 发起方可用 `SyncMode::Never` 显式关掉回灌；`SyncMode::Auto`（默认）则回看**来源事件**的
    /// 档位（来源是滚动/指针这类每帧事件时不回灌）。判据与代价见
    /// [`crate::app::background_task::SyncMode`]。
    TaskDone,
    // ===== 通用手势事件族（M32，识别器 event/gesture.rs）=====
    // 注册与派发复用既有 `callback_handlers` + `EventType::from_str`（DSL `@tap` 等）。
    // 识别器只认坐标/时间戳/调用方给的 widget_id，不持视图锁；仅 opt-in 组件喂入。
    /// 轻点：value = "count@t_ms"（count=1 单 Tap，2 见 DoubleTap）。
    Tap,
    /// 双击：value = "count@t_ms"（count=2）。
    DoubleTap,
    /// 长按：value = 触发时长毫秒。长按触发后不再发 Tap（仲裁表）。
    LongPress,
    /// 平移：value = "axis,dx,dy"（axis=x/y）。越过阈值即取消 LongPress。
    Pan,
    /// 滑动：value = 方向（left/right/up/down），抬起时按主轴与速度判定。
    Swipe,
    /// 双指缩放：value = scale（相对初始指间距，单调、抬起复位）。
    Pinch,
    /// 双指旋转：value = 累计弧度（预留；当前识别器经 Pinch 的 value 第二分量携带）。
    Rotate,
    ///  后台任务取消回投事件（**不注册 DSL 名**，同 [`EventType::TaskDone`]）。
    ///
    /// `Task::cancel(token)` 受理后置位取消，并立刻回投本事件（而不是等后台段跑完）：
    /// done handler 仍然被调一次，但 `Task::take` 只返回 `TaskOutcome::Cancelled`，
    /// 没有任何载荷——结果已在取消时被丢弃。这样「取消」也有一条确定的回调时机，
    /// 业务可在同一处统一切回载入态，不必靠猜。
    ///
    /// `value = Some(U64(token))`；`skip_data_sync` 沿用发起时的口径（不另造一套）。
    TaskCancelled,
}

impl EventType {
    /// 从字符串解析事件类型
    /// 
    /// # 参数
    /// - `s`: 事件类型字符串（如 "click", "focus" 等）
    /// 
    /// # 返回值
    /// 返回对应的 EventType 枚举值，如果字符串不匹配则返回 None
    pub fn from_dsl(s: &str) -> Option<Self> {
        match s {
            "click" => Some(EventType::Click),
            "contextmenu" => Some(EventType::ContextMenu),
            "mousedown" => Some(EventType::MouseDown),
            "mousedrag" => Some(EventType::MouseDrag),
            "mouseup" => Some(EventType::MouseUp),
            "mousemove" => Some(EventType::MouseMove),
            "mouseenter" | "entered" => Some(EventType::MouseEnter),
            "mouseleave" | "exited" => Some(EventType::MouseLeave),
            "doubleclick" | "dblclick" => Some(EventType::DoubleClick),
            "wheel" => Some(EventType::Wheel),
            "dragstart" => Some(EventType::DragStart),
            "dragover" => Some(EventType::DragOver),
            "drop" => Some(EventType::Drop),
            "dragend" => Some(EventType::DragEnd),
            "focus" => Some(EventType::Focus),
            "blur" => Some(EventType::Blur),
            "change" => Some(EventType::Change),
            "sizechange" => Some(EventType::SizeChange),
            "input" => Some(EventType::Input),
            "cursorchange" => Some(EventType::CursorChange),
            "breakpoint" | "breakpointtoggle" => Some(EventType::BreakpointToggle),
            "clear" => Some(EventType::Clear),
            "select" => Some(EventType::Select),
            "triggered" => Some(EventType::Triggered),
            "filter" => Some(EventType::Filter),
            "confirm" => Some(EventType::Confirm),
            "cancel" => Some(EventType::Cancel),
            "close" => Some(EventType::Close),
            "add" => Some(EventType::Add),
            "validate" => Some(EventType::Validate),
            "time" => Some(EventType::Time),
            "ended" => Some(EventType::Ended),
            "scroll" => Some(EventType::Scroll),
            "image" => Some(EventType::Image),
            "link" => Some(EventType::Link),
            "keydown" => Some(EventType::KeyDown),
            "keyup" => Some(EventType::KeyUp),
            "globalkeydown" => Some(EventType::GlobalKeyDown),
            "globalkeyup" => Some(EventType::GlobalKeyUp),
            "load" => Some(EventType::HtmlLoad),
            "message" => Some(EventType::HtmlMessage),
            "navigate" => Some(EventType::HtmlNavigate),
            "titlechange" => Some(EventType::HtmlTitleChange),
            "evalresult" => Some(EventType::HtmlEvalResult),
            "historystate" => Some(EventType::HtmlHistoryState),
            // Dropdown 组件事件。
            "command" => Some(EventType::Command),
            "visiblechange" | "visible-change" => Some(EventType::VisibleChange),
            // 通用手势事件族（M32）
            "tap" => Some(EventType::Tap),
            "doubletap" | "double-tap" => Some(EventType::DoubleTap),
            "longpress" | "long-press" => Some(EventType::LongPress),
            "pan" => Some(EventType::Pan),
            "swipe" => Some(EventType::Swipe),
            "pinch" => Some(EventType::Pinch),
            "rotate" => Some(EventType::Rotate),
            _ => None,
        }
    }
}

/// 事件结构体
/// 表示 GUI 组件触发的事件，包含事件类型、组件 ID、值变化等信息
#[derive(Debug)]
pub struct Event {
    /// 事件类型
    pub event_type: EventType,
    /// 触发事件的组件 ID
    pub widget_id: u64,
    /// 事件携带的新值
    pub value: Option<Value>,
    /// 事件前的旧值
    pub old_value: Option<Value>,
    /// List/Radio/Select 等组件点击时的项索引
    pub item_index: Option<usize>,
    /// List 绑定数据时，被点击项的数据值（display_value）
    pub item_data: Option<String>,
    /// List 绑定数据时，被点击项的完整数据（用于回调传参 downcast 为具体结构体）
    pub item_data_any: Option<Box<dyn std::any::Any + Send + Sync>>,
    ///  同源拖拽的**起拖源**行/项索引。
    ///
    /// 拖拽事件里 `item_index` 表示「落点插入位」（由落点组件按坐标算出），本字段表示
    /// 「被拖项原来的索引」，两者配合应用侧/模型侧才能正确回写顺序（重排后索引会位移）。
    /// 非拖拽事件恒为 `None`。
    pub source_index: Option<usize>,
    ///  冒泡阻断标志（默认 `false`）。
    ///
    /// 置为 `true` 表示「本事件在当前处理点后不再继续上抛」，供冒泡/宿主回收循环读到即停。
    /// 语义与既有隐式冒泡**向后兼容**：`false` = 与今日逐字一致。置位入口（谁把它设为 `true`）
    /// 由 E2（DSL `stop-propagation` 属性）与 E3（`global_api::set_widget_stop_propagation` /
    /// `stop_current_propagation`）双通道提供；本字段只是两条通道共同写入的**唯一落点**，
    /// 避免分裂成两套阻断实现。注意 handler 形参为 `&Event`（不可变），回调体内阻断须经
    /// `global_api::stop_current_propagation()` 走门面置位，而非直接改本字段。
    pub stop_propagation: bool,
    /// 行模板子件 `@click` 的 handler 名，与 `value`（可为行数据/其它载荷）**解耦**。
    ///
    /// 仅 Tree/Table 的「子件事件」写入（顶层派发链、ScrollView 内层、Splitter 面板三处），其余事件恒 `None`。
    /// `crate::ui::widget_factory::WidgetFactory::callback_route` 读取优先级为
    /// 「① 本字段 → ② `(widget_id,event_type)` 路由表 → ③ `event.value` 兜底」；有了它，行模板子件点击
    /// 才能命中子件 handler 而非被同 id 的行级 `@click` 路由抢占（点「编辑」只高亮不弹框的根因）。
    /// 行事件不设本字段 ⇒ 仍命中行级 handler ⇒ 子件点击时行级与子件 handler 都触发（冒泡语义）。
    pub child_handler: Option<String>,
    /// **宿主视图 id**（`WidgetFactory::ViewId` 的数值，派发入口统一回填）。
    ///
    /// 回调里拿到它就能把 `global_api::with_*_by_id`（遍历所有视图、首中即返）换成
    /// `with_*_by_id_in_view(view_id, …)` 的精确版：同一 `.ui` 开两扇时，事件不会再被
    /// 注册表里先命中的那份视程抢走。`None` = 非派发链构造（单测/手工构造）。
    pub view_id: Option<u64>,
    /// P1-6 `@drop` 语义：落点所在容器组件 id（无命中为 `None`）。
    pub drop_container_id: Option<u64>,
    /// P1-6 `@drop` 语义：源树中从根到落点容器的 id 路径（`"a/b/c"`）。
    pub drop_container_path: Option<String>,
    /// P1-6 `@drop` 语义：落点容器标签/布局类型（如 `"VLayout"`/`"List"`）。
    pub drop_layout: Option<String>,
    /// P1-6 `@drop` 语义：落点坐标命中的容器直接子件下标。
    pub drop_child_index: Option<usize>,
    /// P1-6 `@drop` 语义：最近插入候选矩形（窗口逻辑像素 `(x, y, w, h)`）。
    pub drop_candidate_rect: Option<(f32, f32, f32, f32)>,
    /// 触发本次鼠标事件的窗口逻辑坐标 `(x, y)`（advice §14）。
    ///
    /// `@click` / `@contextmenu` / `@doubleclick` 回调可直接读取它定位弹出菜单或锚点，
    /// 无需在业务层根据布局常量反推屏幕坐标。非鼠标事件恒为 `None`。
    pub pointer_pos: Option<(f32, f32)>,
    /// 双击命中的可编辑文本精确矩形（窗口逻辑像素 `(x, y, w, h)`），由 Tree 行模板 /
    /// Tab 页签模板中声明 `inline-edit: "true"` 的 Label 几何算出。
    ///
    /// 内联重命名等场景据此把编辑器严丝合缝放在原文字位置，而非按鼠标落点猜偏移；
    /// 非可编辑文本命中恒为 `None`。
    pub inline_edit_rect: Option<(f32, f32, f32, f32)>,
    /// 鼠标落点所属 Tree 节点的 key（advice §15）：`@contextmenu` / `@click` 回调无需再
    /// `peek_widget_by_id::<Tree>(..).get_selected_key()` 兜底。非 Tree 命中恒为 `None`。
    pub target_node_key: Option<String>,
    /// 鼠标落点所属 Tree 节点的行数据快照（advice §15，回调内可 `downcast_ref` 取具体行类型）。
    /// 与 `item_data_any` 同不参与 `Clone`。
    pub target_node_data: Option<Box<dyn std::any::Any + Send + Sync>>,
    /// Repeater 注入子件所属当前行的 key（优先 `key`、回落 `id` 字段，advice §20）。
    /// 回调无需再 `global_api::repeater_item_field(event.widget_id, "key")` 反查。
    pub repeater_item_key: Option<String>,
    /// Repeater 注入子件所属当前行的下标（advice §20）。
    pub repeater_item_index: Option<usize>,
    /// Repeater 注入子件所属当前行的数据快照（advice §20，回调内可 `downcast_ref`）。
    /// 与 `item_data_any` 同不参与 `Clone`。
    pub repeater_item_data: Option<Box<dyn std::any::Any + Send + Sync>>,
}

// 手动实现 Clone：item_data_any 不参与 clone（仅用于事件分发时一次性传递）
impl Clone for Event {
    fn clone(&self) -> Self {
        Self {
            event_type: self.event_type,
            widget_id: self.widget_id,
            value: self.value.clone(),
            old_value: self.old_value.clone(),
            item_index: self.item_index,
            item_data: self.item_data.clone(),
            item_data_any: None,
            source_index: self.source_index,
            stop_propagation: self.stop_propagation,
            child_handler: self.child_handler.clone(),
            view_id: self.view_id,
            drop_container_id: self.drop_container_id,
            drop_container_path: self.drop_container_path.clone(),
            drop_layout: self.drop_layout.clone(),
            drop_child_index: self.drop_child_index,
            drop_candidate_rect: self.drop_candidate_rect,
            pointer_pos: self.pointer_pos,
            inline_edit_rect: self.inline_edit_rect,
            target_node_key: self.target_node_key.clone(),
            target_node_data: None,
            repeater_item_key: self.repeater_item_key.clone(),
            repeater_item_index: self.repeater_item_index,
            repeater_item_data: None,
        }
    }
}

impl Event {
    /// 创建新的事件实例
    /// 
    /// # 参数
    /// - `event_type`: 事件类型
    /// - `widget_id`: 触发事件的组件 ID
    pub fn new(event_type: EventType, widget_id: u64) -> Self {
        Self {
            event_type,
            widget_id,
            value: None,
            old_value: None,
            item_index: None,
            item_data: None,
            item_data_any: None,
            source_index: None,
            stop_propagation: false,
            child_handler: None,
            view_id: None,
            drop_container_id: None,
            drop_container_path: None,
            drop_layout: None,
            drop_child_index: None,
            drop_candidate_rect: None,
            pointer_pos: None,
            inline_edit_rect: None,
            target_node_key: None,
            target_node_data: None,
            repeater_item_key: None,
            repeater_item_index: None,
            repeater_item_data: None,
        }
    }

    /// 写入触发事件的鼠标窗口坐标（链式调用；非鼠标事件不调用）。
    pub fn with_pointer_pos(mut self, x: f32, y: f32) -> Self {
        self.pointer_pos = Some((x, y));
        self
    }

    /// 写入双击命中的可编辑文本原位矩形（窗口逻辑像素 `(x, y, w, h)`）。
    pub fn with_inline_edit_rect(mut self, rect: Option<(f32, f32, f32, f32)>) -> Self {
        self.inline_edit_rect = rect;
        self
    }

    /// 写入鼠标落点所属 Tree 节点 key 与行数据（advice §15）。
    pub fn with_target_node(mut self, key: String, data: Box<dyn std::any::Any + Send + Sync>) -> Self {
        self.target_node_key = Some(key);
        self.target_node_data = Some(data);
        self
    }

    /// 写入 Repeater 行上下文（advice §20）。
    pub fn with_repeater_item(
        mut self,
        key: Option<String>,
        index: usize,
        data: Box<dyn std::any::Any + Send + Sync>,
    ) -> Self {
        self.repeater_item_key = key;
        self.repeater_item_index = Some(index);
        self.repeater_item_data = Some(data);
        self
    }

    /// 设置事件的新值（链式调用）
    pub fn with_value(mut self, value: impl Into<Value>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// 设置事件的旧值（链式调用）
    pub fn with_old_value(mut self, old_value: impl Into<Value>) -> Self {
        self.old_value = Some(old_value.into());
        self
    }

    /// 设置可选的新值（链式调用）
    pub fn with_value_opt(mut self, value: Option<Value>) -> Self {
        self.value = value;
        self
    }

    /// 设置可选的旧值（链式调用）
    pub fn with_old_value_opt(mut self, old_value: Option<Value>) -> Self {
        self.old_value = old_value;
        self
    }

    /// 设置 List/Radio/Select 等组件的项索引和数据值
    pub fn with_item(mut self, index: usize, data: impl Into<String>) -> Self {
        self.item_index = Some(index);
        self.item_data = Some(data.into());
        self
    }

    /// 设置项索引（链式调用）
    pub fn with_item_index(mut self, index: usize) -> Self {
        self.item_index = Some(index);
        self
    }

    /// 设置项数据值（链式调用）
    pub fn with_item_data(mut self, data: impl Into<String>) -> Self {
        self.item_data = Some(data.into());
        self
    }

    /// 设置 List 绑定数据的完整 Any 值（用于回调 downcast 为具体结构体）
    pub fn with_item_any(mut self, data: Box<dyn std::any::Any + Send + Sync>) -> Self {
        self.item_data_any = Some(data);
        self
    }

    /// 设置同源拖拽的起拖源索引（链式调用）：与 `item_index`（落点插入位）成对携带
    pub fn with_source_index(mut self, index: usize) -> Self {
        self.source_index = Some(index);
        self
    }

    ///  设置冒泡阻断标志（链式调用）。默认 `false`；由 E2/E3 置位入口在命中派发时写入。
    pub fn with_stop_propagation(mut self, stop: bool) -> Self {
        self.stop_propagation = stop;
        self
    }

    ///  置位「不再上抛」（供冒泡/宿主回收循环内部按声明置位；回调体经 `&Event` 不可变，
    /// 用户侧阻断请走 `global_api::stop_current_propagation()`）。
    pub fn set_stop_propagation(&mut self) {
        self.stop_propagation = true;
    }

    ///  读取阻断标志：冒泡/宿主回收循环据此决定「读到即停」。
    pub fn is_stopped(&self) -> bool {
        self.stop_propagation
    }

    /// 设置行模板子件的 `@click` handler 名（链式调用）。
    ///
    /// 与 [`Self::with_value`] 正交：value 留给行数据/其它载荷，handler 名单走这一专用字段，
    /// `callback_route` 优先读它 ⇒ 子件点击不再被同 id 的行级路由抢占。
    pub fn with_child_handler(mut self, handler: impl Into<String>) -> Self {
        self.child_handler = Some(handler.into());
        self
    }

    /// 设置宿主视图 id（链式调用）。
    ///
    /// 正常链路由派发入口（[`Event::new`] 之后的 `dispatch_event`）自动回填，业务一般只需读
    /// `event.view_id`；手工构造事件（单测 / 后台任务回投）可用本方法显式指定。
    pub fn with_view_id(mut self, view_id: u64) -> Self {
        self.view_id = Some(view_id);
        self
    }

    /// 写入 P1-6 `@drop` 落点语义快照（链式调用）：按 [`DropSemantics`] 各字段覆盖到事件上。
    pub fn with_drop_semantics(mut self, sem: DropSemantics) -> Self {
        self.drop_container_id = sem.container_id;
        self.drop_container_path = sem.container_path;
        self.drop_layout = sem.layout;
        self.drop_child_index = sem.child_index;
        self.drop_candidate_rect = sem.candidate_rect;
        self
    }

    /// 克隆事件（不包含 item_data_any）
    pub fn with_value_cloned(&self) -> Self {
        Self {
            event_type: self.event_type,
            widget_id: self.widget_id,
            value: self.value.clone(),
            old_value: self.old_value.clone(),
            item_index: self.item_index,
            item_data: self.item_data.clone(),
            item_data_any: None,
            source_index: self.source_index,
            stop_propagation: self.stop_propagation,
            child_handler: self.child_handler.clone(),
            view_id: self.view_id,
            drop_container_id: self.drop_container_id,
            drop_container_path: self.drop_container_path.clone(),
            drop_layout: self.drop_layout.clone(),
            drop_child_index: self.drop_child_index,
            drop_candidate_rect: self.drop_candidate_rect,
            pointer_pos: self.pointer_pos,
            inline_edit_rect: self.inline_edit_rect,
            target_node_key: self.target_node_key.clone(),
            target_node_data: None,
            repeater_item_key: self.repeater_item_key.clone(),
            repeater_item_index: self.repeater_item_index,
            repeater_item_data: None,
        }
    }

    /// 取输入框文本：读 `value` 的字符串内容（`@confirm`/`@change` 等载荷），无值或非字符串返回空串。
    ///
    /// 框架统一提供，免去各宿主视图手写 `event.value.as_ref().and_then(|v| v.as_str())` 提取逻辑。
    pub fn text(&self) -> String {
        self.value
            .as_ref()
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    /// 取布尔值：CheckBox/Switch 的 `@change` 载荷是 JSON bool（`with_value(new_checked)`），
    /// 勾选 = `true`、取消 = `false`；历史路径若发的是字符串 `"true"` 也兼容。无值返回 `false`。
    ///
    /// 与 [`Self::text`] 的区别：bool 载荷经 `as_str()` 取出来是空串，单靠 `text()`
    /// 无法区分「取消勾选」与「没带值」，多选复选框语义必须走这里。
    pub fn bool_value(&self) -> bool {
        self.value
            .as_ref()
            .map(|v| v.as_bool().unwrap_or_else(|| v.as_str() == Some("true")))
            .unwrap_or(false)
    }
}

/// 键盘修饰键状态快照
/// 在 winit 主线程从 `ModifierChanged` 事件维护的快照中读取后，随 `KeyPressEvent` 一起传递到组件层，
/// 供 Ctrl+C/V/X/A、Shift+方向键扩选等快捷键判定。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMods {
    /// Ctrl（Windows/Linux Ctrl 或 macOS Command）
    pub ctrl: bool,
    /// Shift
    pub shift: bool,
    /// Alt
    pub alt: bool,
}

/// 内部事件枚举
/// 定义了系统底层的各种输入和窗口事件
#[derive(Clone, Debug)]
pub enum InnerEvent {
    /// 按键按下事件（窗口ID，按键，修饰键状态）
    KeyPressEvent(WindowId, Key, KeyMods),
    /// 按键释放事件（窗口ID，按键，修饰键状态快照——与 KeyPressEvent 对称，供 @keyup 组合键判定）
    KeyReleaseEvent(WindowId, Key, KeyMods),
    
    /// 鼠标单击事件（窗口ID，鼠标按钮，位置）
    MouseClickEvent(WindowId, Mouse, Pos),
    /// 鼠标双击事件（窗口ID，鼠标按钮，位置）
    MouseDbClickEvent(WindowId, Mouse, Pos),
    /// 鼠标按下事件（窗口ID，鼠标按钮，位置）
    MousePressedEvent(WindowId, Mouse, Pos),
    /// 鼠标释放事件（窗口ID，鼠标按钮，位置）
    MouseReleaseEvent(WindowId, Mouse, Pos),
    /// 鼠标会话取消事件（窗口ID）：窗口失焦/被遮挡/视图切换导致抬起丢失时由平台层或框架投递，
    /// 向仍处于按下/拖拽态的组件补发一次 `@mouseup` 收尾（使用最后一次已知指针位置）。
    MouseCancelEvent(WindowId),
    /// 鼠标移动事件（窗口ID，位置）
    MouseMoveEvent(WindowId, Pos),
    /// 鼠标进入事件（窗口ID，位置）
    MouseEnterEvent(WindowId, Pos),
    /// 鼠标离开事件（窗口ID）
    MouseLeaveEvent(WindowId),
    /// 鼠标滚轮事件（窗口ID，水平滚动量，垂直滚动量，x位置，y位置）
    MouseWheelEvent(WindowId, f32, f32, f32, f32),
    
    /// 触摸开始事件（窗口ID，触摸点列表）
    TouchStartEvent(WindowId, Vec<TouchPoint>),
    /// 触摸移动事件（窗口ID，触摸点列表）
    TouchMoveEvent(WindowId, Vec<TouchPoint>),
    /// 触摸结束事件（窗口ID，触摸点列表）
    TouchEndEvent(WindowId, Vec<TouchPoint>),
    /// 触摸取消事件（窗口ID）
    TouchCancelEvent(WindowId),
    
    /// 窗口大小改变事件（窗口ID，新尺寸）
    WindowResizeEvent(WindowId, Size),
    /// 窗口移动事件（窗口ID，新位置）
    WindowMoveEvent(WindowId, Pos),
    /// 窗口关闭事件（窗口ID）
    WindowCloseEvent(WindowId),
    /// 窗口获得焦点事件（窗口ID）
    WindowFocusEvent(WindowId),
    /// 窗口失去焦点事件（窗口ID）
    WindowBlurEvent(WindowId),
    /// 窗口最小化事件（窗口ID）
    WindowMinimizeEvent(WindowId),
    /// 窗口最大化事件（窗口ID）
    WindowMaximizeEvent(WindowId),
    /// 窗口恢复事件（窗口ID）
    WindowRestoreEvent(WindowId),
    
    /// 拖拽开始事件（窗口ID，起始位置）
    DragStartEvent(WindowId, Pos),
    /// 拖拽移动事件（窗口ID，当前位置）
    DragMoveEvent(WindowId, Pos),
    /// 拖拽结束事件（窗口ID，结束位置）
    DragEndEvent(WindowId, Pos),
    /// 放置事件（窗口ID，位置，拖拽数据）
    DropEvent(WindowId, Pos, DragData),
    ///  OS 跨应用文件拖放（外部应用拖入文件，非应用内 DnD 会话）：平台层收到 OS 一批
    /// `DroppedFile` 后，随其后首个非拖放事件合并派发（窗口ID，落点位置，文件绝对路径列表）。
    FileDropEvent(WindowId, Pos, Vec<String>),
    
    /// 组件获得焦点事件（窗口ID）
    FocusInEvent(WindowId),
    /// 组件失去焦点事件（窗口ID）
    FocusOutEvent(WindowId),
}

/// UI 消息枚举
/// 定义了在 UI 系统中传递的各种消息类型
#[derive(Clone, Debug)]
pub enum UiMessage {
    /// 内部事件消息（窗口ID，内部事件）
    InnerEvent(WindowId, InnerEvent),
    /// 渲染请求（窗口ID）
    RenderRequest(WindowId),
    /// 脏区域渲染请求（窗口ID）
    RenderDirtyRequest(WindowId),
    /// 通知更新定时器信号（驱动自动关闭和淡出动画）
    NotificationTick,
    /// Loading 动画定时器信号（驱动旋转动画）
    LoadingTick,
    /// 显示全局通知
    ShowNotification {
        /// 通知标题
        title: String,
        /// 通知内容
        message: String,
        /// 消息类型
        message_type: crate::component::widget::common::MessageType,
        /// 自动关闭延迟（毫秒），0 表示不自动关闭
        duration_ms: u64,
        /// 通知显示位置（六向，默认右上角）
        position: crate::component::widget::notification::NotificationPosition,
    },
    /// OS 关窗请求（窗口ID）：标题栏 ✕ 与程序化 `Application::close_window` 的**统一入口**。
    ///
    /// 为什么经本消息绕一圈（Phase 1「统一 UI 执行上下文」）：改造前三处 winit backend 在
    /// **winit 主线程** `block_on` 跑完「视图 `on_view_leave`（用户回调）+ 窗口表移除 +
    /// 末窗 `event_loop.exit()`」全链，既停住 OS 事件泵，又让回调跑在非 UI-loop 线程上——
    /// thread_local 契约在这条路径上当场不成立。现在 backend 只投递本消息，泵侧先跑
    /// `on_view_leave`，再把「OS 级销毁」经 [`UserEvent::DestroyWindow`](crate::app::app::UserEvent)
    /// 回投主线程（winit `Window` 的 drop 必须在创建线程、`exit()` 需要 `ActiveEventLoop`）。
    /// 取代原 `CloseWindow` 变体：后者只 `windows.remove()`，既漏 `on_view_leave`、
    /// 又漏 OS 窗口销毁，是个容易被误用的半成品入口。
    CloseRequested(WindowId),
    /// IME 提交串（窗口ID，文本）：桌面/Android/iOS 的 `WindowEvent::Ime(Commit)` 改造前在
    /// winit 主线程 `block_on` 跑完「编辑链 + 绑定同步 + 脏渲染 + 回调派发」全链（停住 OS 泵、
    /// 回调跑错线程），现只投递本消息交 UI 泵处理，见 `Application::ime_event_to_window`。
    ImeCommit(WindowId, String),
    /// IME 合成串（窗口ID，`None`=合成结束）：语义同 [`UiMessage::ImeCommit`]，
    /// 与 [`UiMessage::ImeText`] 的 `kind=1` 分支对齐（Android JNI 拿不到窗口 id 才用 `ImeText`）。
    ImePreedit(WindowId, Option<String>),
    /// Html 组件 webview 的原生侧→DSL 回调事件（`@load`/`@message`/`@navigate`/`@titlechange`/
    /// `@evalresult`/`@historystate`）：由 wry 回调经 `event_loop_proxy` 投到主线程后，主线程
    /// **改投本消息**进 UI 泵（Phase 1），使 Html 事件的 DSL 回调与其它回调同线程执行。
    /// 载荷与 [`UserEvent::HtmlEvent`](crate::app::app::UserEvent::HtmlEvent) 同源。
    HtmlEvent(crate::app::app::HtmlEventMsg),
    /// 用户输入文本
    UserInput(String),
    /// 导航到视图消息
    NavigateToView { 
        /// 目标窗口 ID
        window_id: WindowId, 
        /// UI 名称
        ui_name: String, 
        /// 是否创建新窗口
        new_window: bool 
    },
    /// 局部区域更新消息：在当前窗口视图内，仅重建/刷新指定插槽（slot）子树，
    /// 其余区域（如 header、左侧栏）的 widget 实例保持不变、不重绘。
    /// - `window_id`: 目标窗口，0 表示第一个窗口
    /// - `slot`: 目标插槽名（对应 .ui 中某组件的 `id` 属性，通常是一个 ScrollView）
    /// - `content`: 用于替换插槽内容的新 UI 片段（作为该组件的子节点）
    UpdateRegion {
        window_id: WindowId,
        slot: String,
        content: String,
    },
    /// 为视图创建窗口消息（视图 ID）
    CreateWindowForView { view_id: u64 },
    /// 异步粘贴读取结果回投（Web 剪贴板读取只能经 Promise，发起方为 textarea 的
    /// Ctrl+V；主循环收到后送达处于 `paste_pending` 状态的文本组件）。
    PasteResult(Option<String>),
    /// 异步文件选择结果回投（`token` 对应发起组件记录的 `pick_token`，`paths` 为选中的
    /// 路径表——桌面为真实绝对路径，Web/Android/iOS 为已注册字节的虚拟路径；取消为空表）。
    FilePicked { token: u64, paths: Vec<String> },
    /// Android 软键盘文本回投（壳 Java IME 代理经 JNI 把 InputConnection 回调转成本消息，
    /// 汇入 core 既有 handle_ime_* / handle_key_event 编辑链）。
    /// - `kind=0`：commit 文本插入（`text` 为提交串）
    /// - `kind=1`：preedit 合成串（空串 = 合成结束，与桌面 `Ime::Preedit` 语义对齐）
    /// - `kind=2`：删除光标前 `text.parse::<usize>()` 个字符（deleteSurroundingText 的 before 数）
    /// - `kind=3`：回车 / 键盘动作键（send 等，走 "Enter" 键事件）
    /// - `kind=4`：键盘弹起结果上报（壳 HuiyuIme.show 三重兜底的 ok/fail 结论，仅写日志不进编辑链）
    ImeText { kind: i32, text: String },
    /// 运行期设置某窗口的渲染分辨率缩放比（`0.0 < scale <= 4.0`）。
    ///
    /// 由 `global_api::set_window_render_scale` / `set_current_window_render_scale` 投递，
    /// 在 UI 消息循环（`handle_ui_message`）里写入 `Window::render_scale` 并复用既有
    /// `RenderRequest` 全量重绘路径生效（`resize_surface` 据此封顶缓冲尺寸）。
    /// 走 UiMessage 而非 `UserEvent`：后者在 web/android/ios 三个 backend 各自穷举 match，
    /// 新增变体会牵动四处无实质意义的改动；本消息只影响窗口渲染参数，无需回投 winit 主线程。
    SetRenderScale(WindowId, f32),
    /// 显式请求把某视图的**模型数据**回推给组件并刷新其窗口（视图 ID）。
    ///
    /// 背景：本框架 model→widget 是「显式全量回推」而非响应式脏标记，`data:`/options 绑定
    /// （Select options、List/Tree/Table/Cascader 的行 Vec）只在 `WidgetFactory::sync_view_data`
    /// 里回推，而它只在「视图注册 / 点击派发 / `UpdateRegion` 片段重建」三条路径被调。
    /// **异步回投、定时器 tick 回调、后台线程写完模型都不在其中**，需本消息显式触发。
    ///
    /// 走 UiMessage 而非让调用方直接 `await` sync_view_data：后者要异步锁视图的 `view_ref`，
    /// 而回调执行期间正持着同一把锁（`WidgetFactory::dispatch_event`），直接 await 即自死锁；
    /// 本消息在 UI 消息循环被取出时该锁已释放。入口见 `WidgetFactory::request_data_sync`。
    /// 与 [`UiMessage::SetRenderScale`] 同理不走 `UserEvent`：后者在四个 backend 各自穷举 match，新增变体只会带来无实质意义的改动。
    SyncViewData {
        /// 目标视图 ID
        view_id: u64,
    },
    /// 限定字段集的回灌（高频事件的增量出口）。
    ///
    /// 与 [`SyncViewData`](Self::SyncViewData) 同走 UI 消息循环（同样避开回调持有的视图锁），
    /// 但只回推 `fields` 里点名的绑定字段，走 `sync_view_data_for` 的 `SyncPlan::Only` 口径。
    /// 搜索框逐字符这类高频路径可据此只回灌 `words` 一列，不再被迫整表全量重烘。
    /// 空 `fields` 语义为「没有要回灌的字段」→ 处理臂直接跳过，不退化成全量。
    SyncViewDataFields {
        view_id: u64,
        fields: Vec<String>,
    },
    /// -B 后台任务结果回投（出 UI 线程再回来的**唯一框架通道**）。
    ///
    /// 为什么要绕 UiMessage 而不是后台线程直接 await 视图锁：后台段跑在 `spawn_blocking`
    /// 线程上，既没有 `CALLBACK_VIEW` task-local、也不能持 `view_ref`——`View` 非 `Send`，
    /// `&mut Box<dyn View>` 只能来自 UI 线程的 guard。结果先落进程侧表（见
    /// [`crate::app::background_task`]），本消息只携带定位用的 key + token；侧表不进
    /// `Event` 字段的原因是 `Event::clone` 会抹掉 `item_data_any`、且它要求
    /// `Send + Sync`（装箱结果只 `Send`），而 `UiMessage` 派生 `Clone + Debug`
    /// 也装不下不 `Debug` 的结果本体。先例：[`UiMessage::FilePicked`] 同为 token 侧表。
    ///
    /// - `view_id` / `widget_id`：回投目标（发起时的当前视图 + 携带 handler 的组件）
    /// - `handler`：done 回调的处理器名，与 `.ui` 里 `@taskdone="..."` 之外的手写名同域
    /// - `token`：侧表 key，`Task::take` 据此取结果；`0` 表示已被清理（见 `TaskOutcome::Stale`）
    /// - `skip_data_sync`：发起方声明「结果不进绑定数据」，用于高频来源的任务省掉一次全量回灌
    TaskDone {
        view_id: u64,
        widget_id: u64,
        handler: String,
        token: u64,
        skip_data_sync: bool,
    },
    ///  后台任务被显式取消的回投（与 [`UiMessage::TaskDone`] 同一伞下，只差事件类型）。
    ///
    /// 为什么不在取消时直接丢消息了事：done handler 是业务唯一知道「这条活儿结束了」的地方。
    /// 不回投，业务就只能等超时或自己记；回投一条 `TaskCancelled`，业务用同一个 handler、
    /// 同一张 match 表就能把载入态收干净，且框架不需要新造第二套回调槽位。
    TaskCancelled {
        view_id: u64,
        widget_id: u64,
        handler: String,
        token: u64,
        skip_data_sync: bool,
    },
    ///  动态片段装载结果的回投（`Loader` 专用，与 [`UiMessage::TaskDone`] 同一条铁律）。
    ///
    /// 为什么必须走 UiMessage 而不是在后台段直接改组件树：读片段字节跑在 `spawn_blocking`
    /// 线程上，而「挂载」要动 `ViewInfo.components` + 整树重建 + 重排，其中
    /// `WidgetFactory::build_widgets_for_view_sync` 会 `try_lock` 视图的 `view_ref` 回注
    /// 运行期态——非 UI 线程既拿不到 guard、也不该去碰同步 `RwLock` 之外的一切视图状态。
    /// `View` 非 `Send` 这条老约束同样适用。
    ///
    /// 载荷为什么只带 `Vec<Component>` 而不带任何视图句柄：DSL 树是全仓唯一
    /// `Clone + Debug + Send` 的「界面片段」表示，装箱成 `Box<dyn Any>` 就会失去 Debug
    /// （`perf|pump.lag` 的 `msg=` 维度要靠它）。
    ///
    /// - `view_id` / `loader_id`：回投目标（发起时的视图 + 那个 `Loader` 节点的组件 id）
    /// - `source`：发起时已解析出的片段路径（到达时据此判「换源了没有、还在不在期待」）
    /// - `nodes`：`Some` = 读取并解析成功、可直接挂载的子树；`None` = 失败，保留占位盒
    /// - `error`：失败原因原文（仅 `None` 时有值，进一次去重告警）
    LoaderLoaded {
        view_id: u64,
        loader_id: u64,
        source: String,
        nodes: Option<Vec<huiyu_gui_ui::tree::tokenizer::Component>>,
        error: Option<String>,
    },
}

impl UiMessage {
    /// 变体名（供 `perf|pump.lag` 的 `msg=` 维度，见 `common::perf::pump_round`）。
    ///
    /// 存在理由：性能日志要能回答「是哪类消息把 UI 泵拖住了一帧」，而 `Debug` 派生输出会带上
    /// 整个 `InnerEvent`/字符串内容，既不可 grep 也可能在热路径上做大对象格式化。本方法零分配、
    /// 只回静态名。**新增变体时必须在此补一条**（无通配臂即编译期提醒）。
    pub fn kind_name(&self) -> &'static str {
        match self {
            UiMessage::InnerEvent(..) => "InnerEvent",
            UiMessage::RenderRequest(..) => "RenderRequest",
            UiMessage::RenderDirtyRequest(..) => "RenderDirtyRequest",
            UiMessage::NotificationTick => "NotificationTick",
            UiMessage::LoadingTick => "LoadingTick",
            UiMessage::ShowNotification { .. } => "ShowNotification",
            UiMessage::CloseRequested(..) => "CloseRequested",
            UiMessage::ImeCommit(..) => "ImeCommit",
            UiMessage::ImePreedit(..) => "ImePreedit",
            UiMessage::HtmlEvent(..) => "HtmlEvent",
            UiMessage::UserInput(..) => "UserInput",
            UiMessage::NavigateToView { .. } => "NavigateToView",
            UiMessage::UpdateRegion { .. } => "UpdateRegion",
            UiMessage::CreateWindowForView { .. } => "CreateWindowForView",
            UiMessage::PasteResult(..) => "PasteResult",
            UiMessage::FilePicked { .. } => "FilePicked",
            UiMessage::ImeText { .. } => "ImeText",
            UiMessage::SetRenderScale(..) => "SetRenderScale",
            UiMessage::SyncViewData { .. } => "SyncViewData",
            UiMessage::SyncViewDataFields { .. } => "SyncViewDataFields",
            UiMessage::TaskDone { .. } => "TaskDone",
            UiMessage::TaskCancelled { .. } => "TaskCancelled",
            UiMessage::LoaderLoaded { .. } => "LoaderLoaded",
        }
    }
}

/// 窗口句柄结构体
/// 用于唯一标识一个窗口实例
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowHandle(pub u64);

impl From<u64> for WindowHandle {
    /// 从 u64 创建窗口句柄
    fn from(id: u64) -> Self {
        WindowHandle(id)
    }
}

impl From<WindowHandle> for u64 {
    /// 从窗口句柄获取 u64 标识符
    fn from(handle: WindowHandle) -> Self {
        handle.0
    }
}

#[cfg(test)]
mod stop_propagation_tests {
    use super::{Event, EventType};

    /// `stop_propagation` 默认 `false`——保证「不写阻断 = 与今日逐字一致」的向后兼容底线。
    #[test]
    fn defaults_to_false() {
        let e = Event::new(EventType::Click, 7);
        assert!(!e.is_stopped(), "新建事件默认不得阻断冒泡");
    }

    /// builder 与 setter/getter 往返：`with_stop_propagation` 链式置位、`set_stop_propagation` 就地置位。
    #[test]
    fn builder_and_setter_roundtrip() {
        assert!(Event::new(EventType::Click, 1).with_stop_propagation(true).is_stopped());
        let mut e = Event::new(EventType::Click, 2);
        e.set_stop_propagation();
        assert!(e.is_stopped());
    }

    /// Clone 与 `with_value_cloned` 都必须保留该标志：阻断意图若在手递/派发途中丢失即静默失效。
    #[test]
    fn clone_preserves_stop_propagation() {
        let e = Event::new(EventType::Click, 3).with_stop_propagation(true);
        assert!(e.clone().is_stopped(), "Clone 丢失 stop_propagation");
        assert!(e.with_value_cloned().is_stopped(), "with_value_cloned 丢失 stop_propagation");
    }
}

