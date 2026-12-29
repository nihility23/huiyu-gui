//! 甯冨眬瀹氫綅妯″潡
//! 
/// 瀹炵幇缁勪欢鐨勫竷灞€瀹氫綅绠楁硶锛岃礋璐ｆ牴鎹粍浠跺睘鎬у拰鐖跺鍣ㄧ害鏉燂紝
/// 璁＄畻姣忎釜缁勪欢鐨勪綅缃拰灏哄銆傛敮鎸佸绉嶅竷灞€妯″紡鍜岀獥鍙ｉ厤缃€?
use tracing::{debug, warn};
use std::collections::HashSet;
use std::sync::{LazyLock, RwLock};
use crate::style::gravity::Gravity;
use crate::tree::attr_enum::{parse_enum_opt, Direction};
use crate::tree::tokenizer::{cell_marker_of, AttrValue, Component};

/// 灏嗘暟鍊艰浆鎹负鍍忕礌鍊硷紙鏍规嵁鍗曚綅绫诲瀷锛?
fn convert_to_px(value: f32, unit: Option<&str>) -> f32 {
    match unit {
        Some("hx") => value,
        Some("dp") => value * 96.0 / 160.0,
        Some("pt") => value * 96.0 / 72.0,
        Some("px") => value,
        _ => value,
    }
}

/// 解析尺寸类 Number 值（width / height）为像素：
/// - 单位为 `%`（如 `width: 30%`）→ 按父级可用空间 `available * value / 100` 换算（对齐 CSS 百分比语义，
///   基准为父容器内容区，即已扣除 padding/border/margin 后的 available）；
/// - 其它单位/无单位 → 走 [`convert_to_px`]（px/dp/pt/hx）。
fn resolve_number_px(value: f32, unit: Option<&str>, available: f32) -> f32 {
    if unit == Some("%") {
        available * (value / 100.0)
    } else {
        convert_to_px(value, unit)
    }
}

// ==================== 通用尺寸约束（min/max） ====================
//
// catalog 的 `UNIVERSAL_ATTRS` 泛化声明了 `min-width`/`min-height`/`max-width`/`max-height`，
// 但历史上只有 Splitter/Tooltip 等个别组件自行消费，通用布局器完全不读——写进 `.ui` 既不
// 生效也不告警。本段把「读四个约束 → 夹取尺寸」收敛成唯一实现，主布局各路径（顺序流 /
// 叠放 / 网格 / 浮层 / 非浮层通用）统一在此夹取；core 侧自绘容器（layout_util）经转发同源。

/// 无法解析的尺寸约束值告警去重表（键取 tag + 属性名 + 字面量；同一表述只报一次）。
static CONSTRAINT_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

fn warn_bad_constraint_once(tag: &str, key: &str, raw: &AttrValue) {
    let dedup = format!("{tag}:{key}:{raw:?}");
    let first = CONSTRAINT_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(dedup);
    if first {
        warn!("组件 {tag} 的尺寸约束 {key} 无法解析（值={raw:?}），已忽略该约束");
    }
}

/// 解析尺寸约束四元组 `(min_w, min_h, max_w, max_h)`。
///
/// - `available_width`/`available_height`：百分比约束的参照基准（父内容区尺寸）；基准 ≤ 0 时
///   百分比约束按「无法参照」跳过（不钳成 0，避免未知上下文把控件压没）；
/// - 未声明返回缺省（`min = 0`、`max = INFINITY`）；
/// - 无法解析的值（如字符串乱写 / `match_parent`）告警一次，按未声明处理。
pub fn resolve_size_constraints_in(
    component: &Component,
    available_width: f32,
    available_height: f32,
) -> (f32, f32, f32, f32) {
    let read = |name: &str, base: f32| -> Option<f32> {
        let key_snake = name.replace('-', "_");
        let (key, attr) = match component.attributes.get(name) {
            Some(a) => (name, Some(a)),
            None => (key_snake.as_str(), component.attributes.get(key_snake.as_str())),
        };
        let a = attr?;
        let is_percent = matches!(a, AttrValue::Number(_, Some(u)) if u == "%")
            || matches!(a, AttrValue::String(s) if s.trim().ends_with('%'));
        if is_percent && base <= 0.0 {
            // 无参照基准的百分比约束：跳过（既不算非法也不钳成 0）。
            return None;
        }
        match a.resolve_length_px(base) {
            Some(v) if v.is_finite() => Some(v.max(0.0)),
            _ => {
                warn_bad_constraint_once(&component.tag, key, a);
                None
            }
        }
    };
    let min_w = read("min-width", available_width).unwrap_or(0.0);
    let min_h = read("min-height", available_height).unwrap_or(0.0);
    let max_w = read("max-width", available_width).unwrap_or(f32::INFINITY);
    let max_h = read("max-height", available_height).unwrap_or(f32::INFINITY);
    (min_w, min_h, max_w, max_h)
}

/// 无可用尺寸上下文的约束解析（百分比约束因无参照基准被跳过）。
pub fn resolve_size_constraints(component: &Component) -> (f32, f32, f32, f32) {
    resolve_size_constraints_in(component, 0.0, 0.0)
}

/// 按组件尺寸约束夹取 `(width, height)`。
///
/// 非法组合 `min > max` 按 **max 优先**（有效下限压到 max 之值）；负上限钳 0；非有限值原样
/// 透传（不替坏几何背书）。
pub fn clamp_to_size_constraints(
    component: &Component,
    width: f32,
    height: f32,
    available_width: f32,
    available_height: f32,
) -> (f32, f32) {
    let (min_w, min_h, max_w, max_h) =
        resolve_size_constraints_in(component, available_width, available_height);
    let clamp = |v: f32, lo: f32, hi: f32| -> f32 {
        if !v.is_finite() {
            return v;
        }
        let hi = hi.max(0.0);
        // 非法组合（min > max）按 max 优先：下限压到不超过有效上限。
        let lo = if lo > hi { hi } else { lo.max(0.0) };
        v.max(lo).min(hi)
    };
    (clamp(width, min_w, max_w), clamp(height, min_h, max_h))
}

// ==================== 容器级 transform / scale（P1-5） ====================
//
// 语义（CSS transform 同族）：容器声明 `scale` 后，**其子树**的布局几何（绝对 x/y 与
// width/height）以容器左上角为基准等比缩放；容器自身在父布局中的占位盒不变（transform
// 不回流），嵌套容器的 `scale` 沿树自然连乘叠加。
//
// 口径：
// - 仅容器 tag 消费（[`is_scale_container`]），叶子组件书写 `scale` 不生效；
// - 缺省 `scale: 1`；百分比按 `/100` 解释（`scale: 150%` ≡ `1.5`）；非法值（≤0 / 非数值）
//   告警一次并回退 1.0；
// - 命中索引/绘制坐标均基于同一份 `LayoutResult` 树，缩放后自动同口径（布局结果即
//   缩放后绝对几何，无需再做反算特例）；
// - **不新增溢出裁剪**、**不改变滚动内容尺寸**：滚动内容仍按容器未缩放布局累计；缩放后
//   的子树可超出容器盒并照常绘制；容器内部像素属性（font-size/border-width/padding 等）
//   仍按声明值字面生效，不随 `scale` 缩放。

/// 无法解析的 `scale` 值告警去重表（键取 tag + 字面量；同一表述只报一次）。
static SCALE_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

fn warn_bad_scale_once(tag: &str, raw: &AttrValue) {
    let dedup = format!("{tag}:scale:{raw:?}");
    let first = SCALE_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(dedup);
    if first {
        warn!("容器 {tag} 的 scale 无法解析（值={raw:?}），已回退 1.0");
    }
}

/// 该 tag 是否消费容器级 `scale`（顺序布局 / 叠放 / 网格 / 浮层）。
pub fn is_scale_container(tag: &str) -> bool {
    matches!(
        tag,
        "Layout" | "VLayout" | "HLayout" | "GridLayout" | "BoxLayout" | "Box" | "FrameLayout" | "StackLayout" | "FloatLayout"
    )
}

/// 顺序流容器三兄弟：`Layout`（方向由 `direction` 决定）/ `VLayout`（纵向）/ `HLayout`（横向）。
///
/// 布局引擎里凡是「按主轴累加 / 交叉轴对齐 / 换行 / wrap_content 估算」的判定都必须走这里，
/// 不要再散写 `tag == "VLayout"`——否则新增的 `Layout` 会在某一处漏判，出现「盒尺寸按横向估、
/// 摆位按纵向排」的分叉。
pub fn is_flow_container(tag: &str) -> bool {
    matches!(tag, "Layout" | "VLayout" | "HLayout")
}

/// 顺序流容器的主轴方向——方向判定的**唯一权威**（返回 [`Direction`] 枚举）。
///
/// 优先级：`direction` 属性（经 `attr_enum` 统一解析：`vertical` / `v` ⇒ 纵向，
/// `horizontal` / `h` ⇒ 横向；大小写、`_`↔`-` 归一）> 组件 tag 语义。
///
/// - `Layout` 是方向可切换的通用容器：`direction: horizontal` 退化为 HLayout 语义，
///   `direction: vertical`（或缺省）退化为 VLayout 语义。
/// - `VLayout` / `HLayout` 保留各自语义，`direction` 显式写了也覆盖（向后兼容老页面：未写时逐位不变）。
/// - 其它 tag 传进来一律返回 `Horizontal`（中性值），调用方只应在 [`is_flow_container`] 为真时用它。
///
/// 非法 `direction` 值走统一降级出口告警（去重的 `"tag.direction"`），随后按 tag 兜底——
/// 与收敛前的语义逐字一致，只是把静默失效变成一条可见告警。
///
/// 运行期切向经 `apply_layout_attr` 把 `direction` 写回 Component 树后整树重建，本函数下一帧即读新值。
pub fn flow_direction(component: &Component) -> Direction {
    // 只有顺序流容器（Layout/VLayout/HLayout）的 `direction` 才是布局主轴枚举；
    // Tooltip/Light/Scene3D 等控件的同名属性各有自己的词表（如 top/bottom/left/right），
    // 不可拿布局词表去校验，否则正确写法会被误报「未知枚举值 vertical|horizontal」。
    if is_flow_container(&component.tag)
        && let Some(raw) = component.attributes.get("direction").and_then(|v| v.keyword())
    {
        let subject = format!("{}.direction", component.tag);
        if let Some(d) = parse_enum_opt::<Direction>(&raw, &subject) {
            return d;
        }
        // 非法值：告警已由 parse_enum_opt 发（去重），此处按 tag 兜底（存量行为）。
    }
    // 缺省：VLayout 与 Layout 均纵向（Layout 是「可变 VLayout」的心智模型），HLayout 横向。
    // 非流容器返回 Horizontal（中性值）——调用方只应在 is_flow_container 为真时用它。
    match component.tag.as_str() {
        "Layout" | "VLayout" => Direction::Vertical,
        _ => Direction::Horizontal,
    }
}

/// 顺序流容器的主轴是否纵向——[`flow_direction`] 的 `bool` 便捷包装（历史 API，8 处调用不变）。
pub fn flow_is_vertical(component: &Component) -> bool {
    flow_direction(component).is_vertical()
}

/// 解析容器级 `scale`（缺省 1.0）。
///
/// - `Number(v, None)` → v；`Number(v, Some("%"))` → v / 100；
/// - 字符串形态（`"1.5"` / `"150%"`）同口径；
/// - 其余（≤0、非有限、带长度单位、乱写）告警一次并回退 1.0。
pub fn component_scale(component: &Component) -> f32 {
    let raw = match component.attributes.get("scale") {
        Some(v) => v,
        None => return 1.0,
    };
    let parsed: Option<f32> = match raw {
        AttrValue::Number(n, None) => Some(*n),
        AttrValue::Number(n, Some(u)) if u == "%" => Some(*n / 100.0),
        AttrValue::String(s) => {
            let t = s.trim();
            if let Some(p) = t.strip_suffix('%') {
                p.trim().parse::<f32>().ok().map(|v| v / 100.0)
            } else {
                t.parse::<f32>().ok()
            }
        }
        _ => None,
    };
    match parsed {
        Some(v) if v.is_finite() && v > 0.0 => v,
        _ => {
            warn_bad_scale_once(&component.tag, raw);
            1.0
        }
    }
}

/// 以 `(ox, oy)` 为基准点，对整棵布局子树等比缩放 `scale`（供主布局与 FloatLayout 复用）。
///
/// 递归到所有后代：位置按 `o + (p - o) * scale`、尺寸按 `* scale`（均为绝对坐标口径）。
pub fn scale_result_about(node: &mut LayoutResult, ox: f32, oy: f32, scale: f32) {
    node.x = ox + (node.x - ox) * scale;
    node.y = oy + (node.y - oy) * scale;
    node.width *= scale;
    node.height *= scale;
    for child in &mut node.children {
        scale_result_about(child, ox, oy, scale);
    }
}

/// 兼容解析布尔属性值：支持 Bool、字符串("true"/"1"/"false"/"0")、数字(非 0 视为真)
fn attr_bool(value: &AttrValue) -> Option<bool> {
    match value {
        AttrValue::Bool(b) => Some(*b),
        AttrValue::String(s) => match s.as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        AttrValue::Number(n, _) => Some(*n != 0.0),
        _ => None,
    }
}

/// 按属性名读取布尔属性并做兼容解析
fn get_bool_attr(component: &Component, key: &str) -> Option<bool> {
    component.attributes.get(key).and_then(attr_bool)
}

/// 判断组件是否为浮动组件（不参与布局计算，只在 Overlay 层定位展示）
///
/// **已公开**：core 侧 `StackLayout` 构建期折叠须按同一词表跳过浮层子件（浮层不受
/// `current` 约束、始终作 overlay 呈现）。词表唯一来源仍在本函数，`fold_stack_layouts` 直接复用、
/// 不得另立第二份——「两套浮层词表迟早分叉」正是  要堵的那类洞。
pub fn is_floating_component(tag: &str) -> bool {
    matches!(tag, "Popup" | "ContextMenu" | "Dialog" | "Drawer" | "FloatLayout" | "FileDialog" | "MessageBox" | "ProgressDialog" | "AnimalDialog" | "SpeedDial")
}

/// 判断组件是否声明 `hidden: true`（框架级通用显隐位，所有组件默认可书写、默认 false）。
///
/// 语义类比 CSS `display:none`：命中即「不渲染、不占布局空间、不创建控件、不参与交互」，
/// 且**级联**——其整棵子树一并跳过（`locate_component` 对 hidden 节点直接返回零尺寸空布局，
/// 不再向下递归，宿主/主递归两侧均以「布局树无对应子项」为准自然截断，无需各处重复判定子树）。
///
/// **Badge 例外**：`Badge` 早已用 `hidden` 表达「隐藏徽标标记、内容照常显示」的自有语义
/// （见 `badge.rs::is_mark_visible`），与本通用显隐位完全不同且已有页面/文档依赖，故此处
/// 按 tag 排除 Badge，避免把「整个徽标组件消失」误接到旧写法上造成破坏性变更；其余组件
/// 一律按通用语义生效。
pub fn is_hidden_component(component: &Component) -> bool {
    if component.tag == "Badge" {
        return false;
    }
    get_bool_attr(component, "hidden").unwrap_or(false)
}

/// 判断 tag 是否为**结构 tag**（VisualState / VisualStateTransition / ImplicitAnimation）。
///
/// 结构 tag 是构建期状态机声明，`run_build_time_passes` 的 `collect_state_declarations` 会在
/// 建件前把它们连同子树摘除——它们不建件、不渲染、不占几何。但启动路径会对「passes 摘除前」
/// 的原始树先 locate 一轮（孤儿视图/首轮尺寸回填），此刻它们仍作为父容器的子件存在：若被
/// `flow_child_size` 量出几何（VisualState 常写 `height: 200px` 这类覆盖值、Transition 无尺寸
/// 属性时又吃「剩余空间均分」），就会推进主轴游标、制造「容器溢出」噪声 warn，与最终建件
/// 口径完全不符。故顺序流求解在**所有测量环节**（flow 序列、摆放循环）都要按零尺寸剔除。
fn is_structural_tag(tag: &str) -> bool {
    matches!(tag, "VisualState" | "VisualStateTransition" | "ImplicitAnimation")
}

/// 布局层零占位标签：`BehaviorAnimation` 是非可视驱动件（每帧读源写目标），
/// 建件期仍须进入 WidgetRegistry，故不能并入 `is_structural_tag`（后者会在
/// `collect_state_declarations` 阶段被摘除）；但在布局测量/排布中必须与结构标签
/// 一样不占宽高、不占 `space` 间距，否则会在控件之间留下 50px 空白并造成伪溢出。
fn is_layout_void_tag(tag: &str) -> bool {
    is_structural_tag(tag)
        || tag == "BehaviorAnimation"
        // Tab 自消费的 header / 插槽模板标签：不进主布局流，避免模板子树被当成普通子件排布。
        || matches!(tag, "TabItemLayout" | "TabLabelTemplate" | "TabLeading" | "TabTrailing")
}

/// 判断组件是否为 `Repeater` 的**模板锚点**（与 [`is_hidden_component`] 同为「自身不参与容器排布」的判据）。
///
/// `Repeater` 本来就是 0 尺寸锚点，框架已在两处写明：`calculate_children_layout` 对它直接早退
/// （委托模板母版不布局、不建 widget），`calculate_content_size` 对它恒返 `0.0`。真正可见的展开项由
/// `WidgetFactory::expand_repeaters_in` **克隆成它的兄弟节点**注入同一个 `children` 列表，锚点自身留在原位。
///
/// 于是「按 children **下标**分配槽位」的容器必须把锚点从计数里摘掉，否则它白占一格：整行右移一格、
/// 末项掉入次行，且行数多算还会把等分出来的单元格高度直接腰斩（内容溢出容器、压到兄弟卡片上）。
/// 顺序流容器（VLayout/HLayout）按尺寸累加，只要锚点不贡献尺寸就不占流位（主引擎 `calculate_content_size` 与宿主
/// `compute_natural_height` 均按此口径对锚点返 0），故本判据目前只用于下标制分配槽位的网格。
///
/// **注意**：摘掉的是「占格」，不是「建 widget」——锚点仍须被创建成控件实例，数据才会经
/// `set_repeater_data` 推给它、进而触发展开；把它整体跳过（例如给 DSL 写 `hidden: true`）会让
/// 展开根本不发生，表现为一整块网格空白。
pub fn is_repeater_anchor_component(component: &Component) -> bool {
    component.tag == "Repeater"
}

/// 解析通用属性 `opacity`，归一为**渲染层透明度系数** 0-255（255 = 不透明，即未声明时的缺省）。
///
/// 本函数是 `opacity` 的**唯一取值出口**：主递归、脏渲染路径、9 类宿主内层子件都调它，
/// 不得再各自 `attributes.get("opacity")` 读一遍——「两套解析口径迟早分叉」正是  要堵的那类洞。
///
/// 值形态（三种写法都接受，与 CSS 分数写法和位图 0-255 写法同时兼容，因为二者取值域不重叠）：
/// - `opacity: 0.5` / `opacity: 1` → 值 ≤ 1.0 时按**分数**换算（`v × 255`）；
/// - `opacity: 128` → 值 > 1.0 时按**字节**解释（钳到 0..255）；
/// - `opacity: 50%` → 带 `%` 单位时按百分数换算（`v / 100 × 255`）。
///
/// 字符串形态（`opacity: "0.5"`、模板/绑定回写后的文本值）按同一口径解析。
///
/// **不猜测、不报错**：属性缺失、值不可解析、`NaN`/无穷 ⇒ 一律返回 255（不透明），
/// 即「写了但不认识」退化为「没写」，绝不因解析失败把组件整体抹掉（对齐 [`is_hidden_component`]
/// 的保守取向）。越界值按 CSS 口径**钳位**而非判非法（`opacity: -1` ≡ `0`、`opacity: 300` ≡ `255`）。
/// `0` = 完全透明，但**仍占布局、仍可交互**——与 `hidden` 的区别只在是否落笔
/// （类比 CSS `opacity:0` 而非 `display:none`）。
///
/// 父链级联**不在这里**处理：本函数只返回**自身声明值**，与父链生效值的相乘折算由渲染层
/// `huiyu_gui_graphics::render::AlphaStack::push` 自动完成（调用点只负责配对压栈/弹出）。
pub fn component_alpha(component: &Component) -> u8 {
    let raw = match component.attributes.get("opacity") {
        Some(AttrValue::Number(v, unit)) => {
            return normalize_alpha(*v, unit.as_deref());
        }
        // 百分号**裸写**由词法收成 `Number(v, Some("%"))`（tokenizer 的 Unit 规则含 `%`），走上面那条臂；
        // 引号形态 `"35%"` 才落 String ⇒ 两条路径都必须折成同一个系数（金标逐档钉住）。
        Some(AttrValue::String(s)) => s.clone(),
        Some(AttrValue::Interpolation(s)) | Some(AttrValue::Expression(s)) | Some(AttrValue::Template(s)) => {
            // 绑定/模板尚未重放到数值形态时（如未挂载数据）⇒ 按「未声明」处理，绝不返回半路值。
            s.clone()
        }
        _ => return 255,
    };
    // 文本形态（String / 尚未重放成数值的绑定）统一走 [`alpha_from_text`]，与运行期写入口
    // （core 侧 `widget_trait::opacity_alpha_from_str`）共用同一把尺，绝不出现两套解析。
    alpha_from_text(&raw).unwrap_or(255)
}

/// 把 `opacity` 的**文本形态**折成 alpha：`"0.35"` / `"35%"` / `"128"` 三档都认。
///
/// 返回 `None` = 不可解析。调用方各自决定兜底语义，这是**刻意**不合并成一处的部分：
/// - [`component_alpha`]（读组件树静态声明）把 `None` 折成 **255**——「写了个看不懂的 opacity」
///   等价于「没写」，与属性缺失同值；
/// - 运行期写入（`{{}}` 绑定重放 / 内层件穿透 / 动画补间帧）把 `None` 当作**保持现值不变**——
///   表达式的瞬时坏值不该把已经生效的透明度抹成不透明。
pub fn alpha_from_text(text: &str) -> Option<u8> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    // 文本形态只可能来自**引号**里的值（`"35%"` / `"0.35"` / `"128"`）与尚未重放成数值的绑定；
    // 裸写 `35%` 在词法层就是 Number、走不到这里。三档换算仍与数值口共用 normalize_alpha。
    if let Some(pct) = text.strip_suffix('%') {
        return pct
            .trim()
            .parse::<f32>()
            .ok()
            .map(|v| normalize_alpha(v, Some("%")));
    }
    text.parse::<f32>().ok().map(|v| normalize_alpha(v, None))
}

/// [`component_alpha`] 的取值换算内核（无副作用，便于单测直查三种值形态）。
///
/// **已公开**：动画侧（`PropertyAnimation` 的 `opacity` 目标）与运行期写入口
/// （`widget_trait.rs` 的自由函数 `set_widget_alpha_own` 之前的 `alpha_from_text` 文本换算）必须吃
/// **同一把换算尺**，否则「DSL 写 0.5」和
/// 「动画补间到 0.5」会折算成两个不同的系数——同类漂移正是  立门禁⑭ 要堵的形状。
pub fn normalize_alpha(value: f32, unit: Option<&str>) -> u8 {
    if !value.is_finite() {
        return 255;
    }
    let fraction = if unit == Some("%") {
        value / 100.0
    } else if value <= 1.0 {
        value
    } else {
        // > 1.0 视为 0..255 字节写法
        (value / 255.0).min(1.0)
    };
    if fraction < 0.0 {
        return 0;
    }
    ((fraction.clamp(0.0, 1.0) * 255.0).round() as i32).clamp(0, 255) as u8
}

/// 解析 `gravity` / `align` 这对**双轴复合快捷写法**，拆成水平/垂直两个轴的取值。
///
/// 定位：`h-align`/`v-align` 是逐轴的定形写法，`gravity`/`align` 只是它们的一行式简写
/// （二者同义，推荐 `gravity`），不引入第三套对齐语义。词表的**唯一来源**是 [`Gravity`]
/// （`style::gravity`）——该枚举此前是无人消费的历史遗留代码，此处救活复用，避免另造
/// 第二套词汇（两套词汇迟早分叉，正是  要堵的那类「登记了但没人消费」的洞）。
///
/// 值形态：
/// - 单值 `gravity: center` → 两轴都定；`gravity: bottom` 只钉垂直轴，水平轴保持未声明，
///   由调用方继续回落容器默认（这样简写不会把另一轴强行拽回 left/top）。
/// - 组合值 `gravity: "left|bottom"` 或裸写 `gravity: left|bottom` → 逐轴各定其一。分隔符兼容 `|` 与空格。
/// - 连字符写法归一为下划线后再查表（`center-vertical` ≡ `center_vertical`）。
/// - 大小写不敏感。
///
/// 词法口径（已放开裸写）：组合值**裸写与加引号都生效**。裸写 `left|bottom` 由 `tokenizer.rs`
/// 的 `PipeIdent` 规则整体取最长匹配、吞成一个 Ident ⇒ 与引号版产出同一 `AttrValue::String`；
/// `|` 两侧**不得留空格**（空格属 skip、会打断整体匹配，退化成不生效多值），要带空格请用引号版。
/// 单个方位词可裸写（与 `h-align: center` 同）；连字符不受此限（`center_horizontal` / `center-horizontal` 裸写均可）。
/// 该等价性由 `composite_gravity_value_bare_form_takes_effect` 常驻钉住。
///
/// 返回值：`(水平, 垂直)`，元素为 `None` 表示该轴未被简写声明（或词不可识别）。
///
/// **随 [`effective_h_align`] / [`effective_v_align`] 一同公开**：本函数是方位
/// 词表的唯一入口，core 侧自绘容器只调那两级出口，不得再解析一遍 `gravity`/`align` 字符串。
pub fn gravity_pair(component: &Component) -> (Option<String>, Option<String>) {
    match get_attr_as_string(component, "gravity")
        .or_else(|| get_attr_as_string(component, "align"))
    {
        Some(raw) => gravity_axes(&raw),
        None => (None, None),
    }
}

/// [`gravity_pair`] 的**裸字符串**内核：把一个 `gravity`/`align` 属性值拆成
/// `(水平, 垂直)` 两轴取值。
///
/// 存在的理由是「取值形态只该有一套词表」：组件的运行期绑定入口（`Widget::set_attr`）
/// 手上只有属性值本身、没有 `Component`，若它再写一份 `match` 来解析 `left|bottom`，
/// 就会与主引擎的简写解析分叉（正是  要堵的「同一词汇两处实现」）。故此处剥出纯函数，
/// 组件侧与 [`gravity_pair`] 共用同一份判定。语义（含裸写/引号两形态、连字符归一、
/// 大小写不敏感、不可识别词按「该轴未声明」处理）全部见 [`gravity_pair`] 的文档。
pub fn gravity_axes(raw: &str) -> (Option<String>, Option<String>) {
    let mut horizontal: Option<String> = None;
    let mut vertical: Option<String> = None;
    for token in raw.split(['|', ' ', '\t']) {
        let key = token.trim().to_lowercase().replace('-', "_");
        if key.is_empty() {
            continue;
        }
        match Gravity::from(key.as_str()) {
            Gravity::Left => horizontal = Some("left".to_string()),
            Gravity::Right => horizontal = Some("right".to_string()),
            Gravity::Top => vertical = Some("top".to_string()),
            Gravity::Bottom => vertical = Some("bottom".to_string()),
            Gravity::Center => {
                horizontal = Some("center".to_string());
                vertical = Some("center".to_string());
            }
            Gravity::CenterHorizontal => horizontal = Some("center".to_string()),
            Gravity::CenterVertical => vertical = Some("center".to_string()),
            // 不可识别的词按「该轴未声明」处理，交给下一级回落，绝不猜一个方位。
            Gravity::None => {}
        }
    }
    (horizontal, vertical)
}

/// 水平轴对齐的**有效值**，按三级回落定序：自身显式 `h-align` > 自身 `gravity`/`align` 简写
/// > `fallback`。
///
/// 同一函数承担容器与子件两级：容器侧传 `"left"`（历史默认，逐位不变以保证零回归）得到容器
/// 默认值；子件侧再把该容器默认值当作 `fallback` 传入，即自然形成
/// 「子件显式 > 子件简写 > 容器显式 > 容器简写 > left」的完整链条。
pub fn effective_h_align(component: &Component, fallback: &str) -> String {
    let (h, _) = gravity_pair(component);
    get_attr_as_string(component, "h-align")
        .or(h)
        .unwrap_or_else(|| fallback.to_string())
}

/// 垂直轴对齐的有效值，三级回落同 [`effective_h_align`]，缺省为 `"top"`。
///
/// 与 [`effective_h_align`] 一同作为自绘容器的**唯一取值出口**对外暴露，
/// core 侧不得再各自读 `attributes.get("v-align")`。
pub fn effective_v_align(component: &Component, fallback: &str) -> String {
    let (_, v) = gravity_pair(component);
    get_attr_as_string(component, "v-align")
        .or(v)
        .unwrap_or_else(|| fallback.to_string())
}

/// 完整**五级回落**的水平轴有效值：子件显式 `h-align` > 子件 `gravity`/`align` 简写 >
/// 容器显式 `h-align` > 容器简写 > `fallback`。
///
/// 存在的原因：core 侧自绘容器（ List/Tree/Tab/Table/ScrollView/Dialog/…）拿不到
/// 主引擎那种「先算容器默认、再传给孩子」的中间量，若各自串两级就会串错顺序或漏掉简写那一环
/// （正是 G0 要堵的「各写一份回落」）。串接顺序在此定死，两侧共用同一出口。
pub fn child_h_align(child: &Component, container: &Component, fallback: &str) -> String {
    effective_h_align(child, &effective_h_align(container, fallback))
}

/// 完整五级回落的垂直轴有效值，回落链同 [`child_h_align`]，缺省为 `"top"`。
pub fn child_v_align(child: &Component, container: &Component, fallback: &str) -> String {
    effective_v_align(child, &effective_v_align(container, fallback))
}

/// 水平对齐取值 → **交叉轴位移**（`center` 取半个余量、`right` 取满余量、`left`/未识别为 0）。
///
/// 交叉轴落位的**唯一算式**：主引擎 `calculate_children_layout`、`GridLayout` 的单元格内
/// 对齐与 core 侧自绘容器都经此出口，不再各留一份
/// `"center" => slack / 2.0` 的副本。`slack` 内部钳 0 ⇒ 内容溢出时绝不把子件往回推。
///
/// **已知的第二处形态（有意不合并）**：`calculate_box_layout` 的叠放定位把 margin 算进了
/// 起点、且**不钳**负余量（子件比容器宽时 `right` 会把件往左拉）。那是改造前的既有行为，
/// 折进本函数等于同时改这两条 ⇒ 保留原位，只共用 [`effective_h_align`] 这套词汇。
pub fn h_align_shift(align: &str, slack: f32) -> f32 {
    let slack = slack.max(0.0);
    match align.to_lowercase().as_str() {
        "center" => slack / 2.0,
        "right" => slack,
        _ => 0.0,
    }
}

/// 垂直对齐取值 → 交叉轴位移，算式同 [`h_align_shift`]，末侧关键字为 `bottom`。
pub fn v_align_shift(align: &str, slack: f32) -> f32 {
    let slack = slack.max(0.0);
    match align.to_lowercase().as_str() {
        "center" => slack / 2.0,
        "bottom" => slack,
        _ => 0.0,
    }
}

/// 读取容器归一化后的 `justify-content` 取值（去空格、转小写；未声明出空串）。
pub fn justify_mode(container: &Component) -> String {
    get_attr_as_string(container, "justify-content")
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_default()
}

/// 主轴剩余空间分布算式：返回 `(首件前置余量 lead, 相邻两件之间追加的余量 gap)`，
/// 第 k 个流式件的位移即 `lead + gap × k`。
///
/// 与 [`h_align_shift`] 同理，是  定下的**唯一一份**六档算式；主引擎在 locate 内
/// 平移整棵子树，core 侧自绘容器在累加循环里直接消费这两个量，两者数值必须同源。
/// `start`／未声明／不可识别取值 ⇒ `(0, 0)`（= 改造前行为，默认零回归）；`flow_count == 0`
/// 与 `slack <= 0` 同样出 `(0, 0)`，故调用方**无需**再设前置门（但主轴方向存在 `weight`
/// 子件时仍须由调用方跳过——余量已被权重吃满，再分布就是双重分配）。
pub fn justify_lead_gap(mode: &str, slack: f32, flow_count: usize) -> (f32, f32) {
    let slack = slack.max(0.0);
    if slack <= 0.0 || flow_count == 0 {
        return (0.0, 0.0);
    }
    match mode {
        "end" | "flex-end" => (slack, 0.0),
        "center" => (slack / 2.0, 0.0),
        // 两端贴边，只匀中间 n−1 个缝
        "space-between" => (0.0, if flow_count > 1 { slack / (flow_count - 1) as f32 } else { 0.0 }),
        // 每件左右各半个缝 → 缝宽 slack/n，首件前留 gap/2（末件后同样剩 gap/2）
        "space-around" => {
            let gap = slack / flow_count as f32;
            (gap / 2.0, gap)
        }
        // 含两端在内 n+1 个缝等宽
        "space-evenly" => {
            let gap = slack / (flow_count + 1) as f32;
            (gap, gap)
        }
        // `start` / `flex-start` / 空串 / 不可识别取值一律按 `start`，不猜分布方式。
        _ => (0.0, 0.0),
    }
}

// ========== 换行 ==========

/// 换行判定的浮点容差：子件主轴尺寸多为 `100/3` 这类除不尽的值，不留容差会把「刚好排满」的
/// 一行莫名拆成两行。取 1e-3 logical px —— 远小于任何一次真实布局差，又大于单件累加尾数。
const FLOW_WRAP_EPS: f32 = 1e-3;

/// 容器是否声明 `flex-wrap: true`（未写 ⇒ false ⇒ 单行累加，与改造前逐位一致）。
pub fn flex_wrap_enabled(container: &Component) -> bool {
    get_bool_attr(container, "flex-wrap").unwrap_or(false)
}

/// 行（纵向流则为列）间距 `line-spacing`：未声明回落容器 `space`/`gap`，两者都没写 ⇒ 0。
/// 刻意不另立魔法缺省 —— `flex-wrap` 是新属性，缺省沿用既有 `space` 口径最不反直觉。
pub fn line_spacing(container: &Component) -> f32 {
    let declared = get_attr_as_float(container, "line-spacing", 0.0)
        .max(get_attr_as_float(container, "line_spacing", 0.0));
    if declared > 0.0 {
        declared
    } else {
        get_attr_as_float(container, "space", 0.0).max(get_attr_as_float(container, "gap", 0.0))
    }
}

/// 换行的**互斥判据**（定案）：任一子件在**任一轴**上把尺寸交给了权重或 `match_parent`
/// （含 `width: 0px` + `weight: N`、以及只写 `width: 0px` 这类「把尺寸让给权重」的隐式权重写法），
/// 整个容器的 `flex-wrap` **不生效**、退回单行。
///
/// 为什么判互斥而不是「只让那几个子件不拆行」：权重与 `match_parent` 的余量池是**按容器整体**
/// 算的（`weight_available_*`），分行后每行的余量各不相同 ⇒ 要么二次求解每行的权重池、要么给出
/// 一个含糊的「按单行算完再拆」。真实摆放侧与 `wrap_content` 尺寸估算侧必须判同一件事，否则
/// 盒子算小、内容溢出压兄弟件 —— 那正是本条立项时点名的历史事故现场。故 v1 一律判互斥，
/// 已写进 `documents/zh/container.md` 的排查清单。
fn flow_wrap_conflicts(children: &[&Component]) -> bool {
    children.iter().any(|c| {
        let sized_to_pool = |key: &str| match c.attributes.get(key) {
            Some(AttrValue::Weight(_)) | Some(AttrValue::MatchParent) => true,
            Some(AttrValue::Number(v, _)) => *v == 0.0,
            _ => false,
        };
        c.attributes.contains_key("weight")
            || sized_to_pool("width")
            || sized_to_pool("height")
    })
}

/// 排线计划中单个流式子件的落位依据（全部为**容器内容区局部坐标**，调用方再叠加容器起点）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FlowPlanItem {
    /// 所在行（纵向流为列）序号，0 起。
    pub line: usize,
    /// 在该行主轴上的起点。
    pub main_start: f32,
    /// 本行交叉轴尺寸 = 行内子件交叉轴尺寸（含自身交叉轴 margin）的最大值。
    pub line_cross: f32,
    /// 本行在容器交叉轴上的起点（行间已计入 [`line_spacing`]）。
    pub line_cross_start: f32,
}

/// **唯一一份**换行算式：输入按声明序的流式子件 `(主轴尺寸含主轴 margin, 交叉轴尺寸含交叉轴 margin, 该件之后要追加的 space)`，
/// 输出逐件的 [`FlowPlanItem`]。真实摆放（`calculate_children_layout`）与 `wrap_content` 尺寸估算
/// （`calculate_content_size_with_context`）**必须共用本函数** —— 否则两边分行结果不一致，
/// 表现为「盒高按 2 行算、内容按 3 行排」这类静默溢出。
///
/// 断行规则（定案）：
/// - **单项超宽不强行拆**：一行只有这件时无论如何都留下（CSS `min-content` 口径），
///   否则一个比容器还宽的子件会被切成 1px 高的碎片；
/// - 换行只发生在「本行已有件且这件放不下」，行首不留前置 `space`、行末不计尾部 `space`
///   （`trailing` 由调用方按既有「相邻可见子件之间才插 `space`」的口径折进来）；
/// - `main_available <= 0` ⇒ 全部单行（无从判定放不放得下）。
pub fn flow_wrap_plan(items: &[(f32, f32, f32)], main_available: f32, line_spacing: f32) -> Vec<FlowPlanItem> {
    let mut out = vec![FlowPlanItem::default(); items.len()];
    if items.is_empty() {
        return out;
    }
    // 1) 分行：记下每件的 (下标, 行内主轴起点)。
    let mut groups: Vec<Vec<(usize, f32)>> = Vec::new();
    let mut current: Vec<(usize, f32)> = Vec::new();
    let mut used = 0.0f32;
    let bounded = main_available > 0.0;
    for (i, &(main, _cross, trailing)) in items.iter().enumerate() {
        if bounded && !current.is_empty() && used + main > main_available + FLOW_WRAP_EPS {
            used = 0.0;
            groups.push(std::mem::take(&mut current));
        }
        current.push((i, used));
        used += main + trailing;
    }
    if !current.is_empty() {
        groups.push(current);
    }
    // 2) 逐行交叉轴尺寸与累计起点：行间留 `line-spacing`，首行之前与末行之后都不留。
    let mut cross_cursor = 0.0f32;
    for (l, group) in groups.iter().enumerate() {
        if l > 0 {
            cross_cursor += line_spacing.max(0.0);
        }
        let line_cross = group.iter().map(|&(i, _)| items[i].1).fold(0.0f32, f32::max);
        for &(i, main_start) in group {
            out[i] = FlowPlanItem { line: l, main_start, line_cross, line_cross_start: cross_cursor };
        }
        cross_cursor += line_cross;
    }
    out
}

/// 顺序流容器中**占流位**的子件序列：`(在 parent.children 中的下标, 子件)`。
///
/// 过滤条件与 `calculate_children_layout` 摆放循环里「计入流位」的谓词逐字一致（浮层委托自管
/// 定位、`TabPage`/`TabItem` 由 TabControl 内部排布、`hidden` 不占位）。尺寸估算侧也必须经本
/// 函数取数：两边的第 k 件若不是同一件，分行结果必然分叉。
fn flow_children(parent: &Component) -> Vec<(usize, &Component)> {
    parent
        .children
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            !is_floating_component(&c.tag)
                && c.tag != "TabPage"
                && c.tag != "TabItem"
                && !is_hidden_component(c)
                && !is_layout_void_tag(&c.tag)
        })
        .collect()
}

/// 顺序流容器中「占流位」子件的**数量**（谓词与 [`flow_children`] 逐字一致）。
///
/// 用于 [`FlowSizes::child_count`]——「主轴无权重时把剩余量均分给子件」的除数。历史上这里直接
/// 取 `parent.children.len()`：浮层/hidden/结构 tag/TabPage 都白占一个份额，把真实流件的均分
/// 值压矮，且与统计 pass（`calculate_children_layout` 已把它们逐一 `continue`）口径相悖。
fn flow_occupant_count(parent: &Component) -> usize {
    parent
        .children
        .iter()
        .filter(|c| {
            !is_floating_component(&c.tag)
                && c.tag != "TabPage"
                && c.tag != "TabItem"
                && !is_hidden_component(c)
                && !is_layout_void_tag(&c.tag)
        })
        .count()
}

/// 该子件之后是否还要追加一条 `space` —— 逐字复刻摆放循环里的 `has_next_non_floating` 谓词。
///
/// 它与 [`flow_children`] **刻意不是同一个过滤条件**：这里只排除浮层与 `hidden`，`TabPage`
/// 仍算「后面还有件」。那是改造前就存在的口径，`main_used`、`actual_height`、justify 余量
/// 全建立在它之上，故换行档照抄 —— 顺手「修正」等于改动所有既有页面的间距累加。
fn flow_has_next(parent: &Component, index: usize) -> bool {
    parent.children[(index + 1)..]
        .iter()
        .any(|c| !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag))
}

/// 把逐件 `(宽, 高)` 组装成 [`flow_wrap_plan`] 的输入序列 `(主轴占用, 交叉轴占用, 行内后继间距)`。
///
/// 两轴都**含自身 margin**：主轴含是既有累加口径（`offset_x += child_width + margins`），
/// 交叉轴含是为了让行高撑得下 —— 行高漏掉 margin 时 `wrap_content` 盒子会矮于真实占位，
/// 正是本条立项点名要堵的溢出形态。`is_vertical == true` 时主轴为 Y、交叉轴为 X
/// （纵向流的「一行」在视觉上是「一列」）。
fn flow_plan_items(
    parent: &Component,
    flow: &[(usize, &Component)],
    sizes: &[(f32, f32)],
    is_vertical: bool,
    space: f32,
) -> Vec<(f32, f32, f32)> {
    flow.iter()
        .zip(sizes)
        .map(|((index, child), (width, height))| {
            let margins = get_margins(child);
            let main = if is_vertical { *height + margins.1 + margins.3 } else { *width + margins.0 + margins.2 };
            let cross = if is_vertical { *width + margins.0 + margins.2 } else { *height + margins.1 + margins.3 };
            let trailing = if flow_has_next(parent, *index) { space } else { 0.0 };
            (main, cross, trailing)
        })
        .collect()
}

/// 容器主轴是否**有界**：只有显式像素/百分比数字或 `match_parent` 才算。
///
/// `wrap_content` 与「没写该属性」都算无界：容器自己的主轴尺寸由内容决定时，「放到哪儿算放不下」
/// 根本没有参照系，只能保持单行。这条判据只读属性、不读上下文，故摆放侧与估算侧必得同一结论。
fn main_axis_bounded(parent: &Component, main_key: &str) -> bool {
    match parent.attributes.get(main_key) {
        Some(AttrValue::MatchParent) => true,
        Some(AttrValue::Number(value, _)) => *value > 0.0,
        _ => false,
    }
}

/// 换行**是否真正生效**的完整判据 —— 摆放侧与 `wrap_content` 估算侧必须调用同一个函数，
/// 否则会出现「盒高按 2 行算、内容按 3 行排」这类静默溢出。
///
/// 四条不生效的情形都**静默退回单行**（已写进 `documents/zh/container.md` 的不适用清单）：
/// 1. 没写 `flex-wrap: true`（缺省，行为与改造前逐位一致）；
/// 2. 占流位的子件不足 2 件；
/// 3. 容器主轴无界（见 [`main_axis_bounded`]）；
/// 4. 任一子件在任一轴把尺寸交给了权重或 `match_parent`（见 [`flow_wrap_conflicts`]）。
fn flow_wrap_active(parent: &Component, is_vertical: bool, flow: &[(usize, &Component)], main_available: f32) -> bool {
    if !flex_wrap_enabled(parent) || flow.len() < 2 || main_available <= 0.0 {
        return false;
    }
    let main_key = if is_vertical { "height" } else { "width" };
    let children: Vec<&Component> = flow.iter().map(|(_, c)| *c).collect();
    main_axis_bounded(parent, main_key) && !flow_wrap_conflicts(&children)
}

/// 逐行主轴已用长度（下标 = 行号）：`main_start + 主轴占用 (+ 行内后继间距)`。
///
/// 行末那件的后继间距**不计** —— 那条 `space` 属于跨行方向，占的不是本行的量；算进去会让
/// `justify-content` 的余量凭空少一条缝，末件贴不上行尾。
fn flow_line_uses(plan: &[FlowPlanItem], items: &[(f32, f32, f32)]) -> Vec<f32> {
    let lines = plan.iter().map(|p| p.line + 1).max().unwrap_or(0);
    let mut uses = vec![0.0f32; lines];
    for (i, p) in plan.iter().enumerate() {
        let same_line_next = plan.get(i + 1).is_some_and(|n| n.line == p.line);
        let end = p.main_start + items[i].0 + if same_line_next { items[i].2 } else { 0.0 };
        uses[p.line] = uses[p.line].max(end);
    }
    uses
}

/// 子件在 DSL 里**可读**的站点标识：`标签(id)`；没写 `id`/`name` 时退化为 `标签`。
///
/// 刻意**不含** `Component::id`（那是解析期计数器，同一份 `.ui` 重解一次就换一个值）：它既认不出
/// 是页面里哪个控件，一旦当成去重键还会让告警表无界增长。口径同 [`warn_wrap_pool_once`]。
fn component_site_label(component: &Component) -> String {
    match component
        .attributes
        .get("id")
        .or_else(|| component.attributes.get("name"))
    {
        Some(AttrValue::String(s)) if !s.is_empty() => format!("{}({s})", component.tag),
        _ => component.tag.clone(),
    }
}

/// 「权重/定长子件累计超出容器主轴」的去重告警表（advice §4.5）。
///
/// 键 = 容器站点 + 轴（见 [`flow_overflow_key`]），**不含** `Component::id`，口径同
/// [`WRAP_POOL_WARNED`]：布局每个重排 pass 都会回到同一个调用点，不去重就是把真信号埋进刷屏。
static FLOW_OVERFLOW_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 溢出告警的去重键：容器站点 + 主轴轴名。抽出来是为了能进常驻单测直接断言（无需日志捕获工装）。
fn flow_overflow_key(parent: &Component, is_vertical: bool) -> String {
    format!("{}:{}", component_site_label(parent), if is_vertical { "height" } else { "width" })
}

/// 启动期未定尺寸 / 折叠态容器的主轴下限（px）：可用主轴小于它时不做溢出诊断。
///
/// 拆分器折叠、隐藏面板首帧与窗口尺寸尚未落定的瞬态布局里，容器会拿到 30px / 78px 一类
/// 的极小可用长度，而子组件仍按稳态尺寸（201px / 786px）累加。此时「溢出」是过渡态的
/// 必然结果而非页面缺陷，报出来只会淹没真信号。稳态页面里真正被压到 64px 以下的容器
/// 用户一眼可见，无需诊断通道再点名。
const MIN_OVERFLOW_AXIS: f32 = 96.0;

/// 子件累计主轴超出容器多少像素（**纯函数**，返回 `0.0` 表示不值得告警）。
///
/// 四重降噪：
/// - `main_available <= 0.0` ⇒ 容器该轴无参照系（`wrap_content` / 未写），「超出」本就是它的语义；
/// - `main_available < MIN_OVERFLOW_AXIS` ⇒ 未定尺寸 / 折叠态的瞬态布局，不判稳态溢出；
/// - 溢出量 ≤ `1.0` 像素与主轴长度 2% 里的较大者 ⇒ 不报：`wrap_content` 子件的文字估宽误差、
///   末件 `space` 的累计，都能把游标顶过去一两个像素，报出来只会淹没真信号；
/// - 数值非有限（上游 `NaN` 传播）⇒ 不报，诊断通道不该替几何错误背书。
///
/// 抽成自由函数而不是内联 `if`：这段阈值是**唯一**会被页面天天触碰的判据，必须能被单测钉住。
fn flow_overflow_over_main(main_used: f32, main_available: f32) -> f32 {
    if main_available < MIN_OVERFLOW_AXIS || !main_used.is_finite() || !main_available.is_finite() {
        return 0.0;
    }
    let over = main_used - main_available;
    if over > 1.0f32.max(main_available * 0.02) {
        over
    } else {
        0.0
    }
}

/// 摆放循环里的越界登记（advice §4.5）：本件主轴起点已 ≥ 容器可用长度 ⇒ 记下它的站点，已记过则原样保留。
///
/// 抽成函数是为了能进常驻单测（「首件整件出界」这条判据只影响告警文案，没有日志工装就断不到）。
/// 判据用 `>=` 而非 `>`：起点正好等于可用长度＝本件一格都不剩，同样属于「整件在框外」。
fn note_flow_straggler(found: &mut Option<String>, main_start: f32, main_available: f32, child: &Component) {
    if found.is_none() && main_available > 0.0 && main_start >= main_available {
        *found = Some(component_site_label(child));
    }
}

/// 顺序流容器子件累计主轴超出容器 ⇒ 按控件标识告警一次（advice §4.5）。
///
/// 立项原因：改造前这条链是**彻底静默**的 —— 权重分配算法本身没错（`weight_available_*` 已把
/// 定长件挤剩的量算干、超出的定长件拿 0 份额），但页面作者看到的只有「最后一格被截了」，
/// 只能靠截图对眼。本函数只诊断、**不改任何几何量**：是否裁剪属应用侧职责（`ScrollView` /
/// 容器 clip），框架替页面偷偷裁掉内容会制造更难查的第二次事故。
///
/// `straggler` = 摆放循环里记下的**首个整件落在容器主轴之外**的子件站点（`None` 表示只是末件
/// 探出去一点），点名它是为了让作者一眼定位到该缩哪一件。
fn warn_flow_overflow_once(parent: &Component, is_vertical: bool, main_used: f32, main_available: f32, straggler: Option<String>, has_weight: bool, overflow_children: &[String]) {
    let key = flow_overflow_key(parent, is_vertical);
    let fresh = FLOW_OVERFLOW_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(key.clone());
    if !fresh {
        return;
    }
    let over = main_used - main_available;
    let axis = if is_vertical { "高度" } else { "宽度" };
    let site = component_site_label(parent);
    let parent_id = parent.id;
    let straggler = match straggler {
        Some(child) => format!("，自子件 `{child}` 起整件已落在容器之外"),
        None => "（末件探出容器）".to_string(),
    };
    let children_list = if overflow_children.is_empty() {
        String::new()
    } else {
        format!("；溢出子件清单：{}", overflow_children.join("、"))
    };
    // 带 `weight` 时溢出另有专有意涵：定长件已经把池子吃干，权重件领到的是 0 份额。
    let weight_hint = if has_weight {
        "；该容器主轴带 weight，定长子件已挤占权重件的份额（权重件按 0 剩余空间求解）"
    } else {
        ""
    };
    let shrink_hint = if shrink_overflow_enabled(parent) {
        "；已启用 shrink-overflow，定长子件按可用空间等比收缩"
    } else {
        "——框架不会自动裁剪，溢出部分会压住后继兄弟或落到容器之外；需要滚动请改用 ScrollView，\
         否则给子件定小尺寸、改用 weight 按剩余空间分配，或声明 shrink-overflow: true 等比收缩"
    };
    warn!(
        "{site}（父容器 id={parent_id}）的子件累计{axis} {main_used:.1} 超出容器可用{axis} {main_available:.1}\
         （溢出 {over:.1}）{straggler}{children_list}{weight_hint}{shrink_hint}"
    );
}

/// 顺序流容器是否启用定长子件等比收缩（advice §21：`shrink-overflow: true`）。
/// 仅收缩主轴上的显式定长子件，不改 `weight` / `match_parent` / `wrap_content` 语义。
fn shrink_overflow_enabled(parent: &Component) -> bool {
    parent.attributes.get("shrink-overflow").is_some_and(|v| match v {
        AttrValue::Bool(b) => *b,
        AttrValue::String(s) | AttrValue::Color(s) => matches!(s.trim().to_ascii_lowercase().as_str(), "true" | "yes" | "1"),
        AttrValue::Number(n, _) => *n != 0.0,
        _ => false,
    })
}

/// 顺序流容器求解「单个子件尺寸」所需的一次统计结果（从摆放循环里机械抽出的载体，
/// 字段与 `calculate_children_layout` 统计 pass 的产出逐一对应，**数值口径未作任何调整**）。
#[derive(Debug, Clone, Copy)]
struct FlowSizes {
    is_vertical: bool,
    /// 仅用于既有 `debug!` 的层级前缀，保持日志与抽取前同形。
    depth: usize,
    /// 占流位子件数（[`flow_occupant_count`]）：「主轴无权重时把剩余量均分给子件」的除数。
    /// 浮层/hidden/结构 tag/TabPage 不占流位，不得白占份额（统计 pass 同口径剔除）。
    child_count: usize,
    available_width: f32,
    available_height: f32,
    weight_available_width: f32,
    weight_available_height: f32,
    total_weight_x: i32,
    total_weight_y: i32,
    match_parent_unit_width: f32,
    match_parent_unit_height: f32,
    /// 定长子件主轴等比收缩系数（`1.0` = 不收缩；仅 `shrink-overflow: true` 且溢出时 < 1）。
    shrink_main: f32,
}

/// 求解单个流式子件在容器内容区里的 `(宽, 高)`。
///
/// 抽取动机：换行必须**先知道所有子件的尺寸**才能定行，而摆放循环是一边量一边放。抽出后
/// 摆放循环照旧逐件调用本函数（调用次数、顺序、数值与抽取前完全一致），换行档在循环前多量
/// 一轮；`wrap_content` 估算侧（[`wrapped_content_size`]）同样调本函数 ⇒ 「盒子按几行算」与
/// 「内容排成几行」用的是同一份算式，这就是判据 3 要的「尺寸估算同步」。
fn flow_child_size(child: &Component, s: &FlowSizes) -> (f32, f32) {
    let FlowSizes {
        is_vertical,
        depth,
        child_count,
        available_width,
        available_height,
        weight_available_width,
        weight_available_height,
        total_weight_x,
        total_weight_y,
        match_parent_unit_width,
        match_parent_unit_height,
        shrink_main,
    } = *s;
    // `available_*_without_border` 在改造前与 `available_*` 同值（边框已在上游扣掉），
    // 保留原名以免两条 `match_parent` 分支的算式与抽取前出现可读的差异。
    let available_width_without_border = available_width;
    let available_height_without_border = available_height;

    let child_width = match child.attributes.get("width") {
        Some(AttrValue::Weight(w)) => {
            if total_weight_x > 0 {
                weight_available_width * (*w as f32) / (total_weight_x as f32)
            } else {
                calculate_content_size_with_context(child, "width", available_width, available_height)
            }
        }
        Some(AttrValue::Number(v, unit)) => {
            let px_value = resolve_number_px(*v, unit.as_deref(), available_width);
            if px_value.abs() > 0.0001 {
                // 横向主轴且启用 shrink-overflow：定长件等比收缩以塞进容器（advice §21）。
                if !is_vertical && shrink_main < 1.0 { px_value * shrink_main } else { px_value }
            } else if total_weight_x > 0 {
                // 「主轴宽」加权占位必须与纵轴同一套比例语义。
                //
                // 改造前这里是 `weight_available_width / total_weight_x`——**不乘子件自己的 weight**，
                // 于是 `width: 0 weight: 25` 与 `width: 0 weight: 50` 领到同样宽的栏；而纵轴
                // （下面 `height` 的同名分支）早就按 `w / total` 比例分配。业务把三栏写成
                // `25/50/25` 时，横轴只得到「三等分里每栏各 1%」（统计 pass 把 25/50/25 累加成
                // total=100），三栏既不等宽也不按比例 ⇒ 整条 `weight` 语义在主轴方向是静默失效的。
                //
                // 未写 `weight` 属性时走 else 分支，算式与改造前逐字相同（零回归护栏）。
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    weight_available_width * (*w as f32) / (total_weight_x as f32)
                } else {
                    weight_available_width / (total_weight_x as f32)
                }
            } else {
                calculate_content_size_with_context(child, "width", available_width, available_height)
            }
        }
        Some(AttrValue::MatchParent) => {
            let w = if is_vertical {
                available_width_without_border.max(0.0)
            } else {
                match_parent_unit_width.max(0.0)
            };
            debug!("DEBUG [{}] Child {}: width=MatchParent, is_vertical={}, result={}",
                     depth, child.tag, is_vertical, w);
            w
        }
        Some(AttrValue::WrapContent) => {
            let w = calculate_content_size_with_context(child, "width", available_width, available_height);
            debug!("DEBUG [{}] Child {}: width=WrapContent, result={}", depth, child.tag, w);
            w
        }
        _ => calculate_content_size_with_context(child, "width", available_width, available_height),
    };

    let child_height = match child.attributes.get("height") {
        Some(AttrValue::Weight(w)) => {
            let h = if total_weight_y > 0 {
                weight_available_height * (*w as f32) / (total_weight_y as f32)
            } else {
                weight_available_height / (child_count as f32)
            };
            debug!("DEBUG [{}] Child {}: height=Weight({}), total_weight_y={}, weight_available_height={}, result={}", depth, child.tag, w, total_weight_y, weight_available_height, h);
            h
        }
        Some(AttrValue::Number(v, unit)) => {
            let px_value = resolve_number_px(*v, unit.as_deref(), available_height);
            let h = if px_value.abs() > 0.0001 {
                if is_vertical && shrink_main < 1.0 { px_value * shrink_main } else { px_value }
            } else if total_weight_y > 0 {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    weight_available_height * (*w as f32) / (total_weight_y as f32)
                } else {
                    weight_available_height / (total_weight_y as f32)
                }
            } else {
                weight_available_height / (child_count as f32)
            };
            debug!("DEBUG [{}] Child {}: height=Number({}), total_weight_y={}, weight_available_height={}, result={}", depth, child.tag, v, total_weight_y, weight_available_height, h);
            h
        }
        Some(AttrValue::MatchParent) => {
            let h = if is_vertical {
                match_parent_unit_height.max(0.0)
            } else {
                available_height_without_border.max(0.0)
            };
            debug!("DEBUG [{}] Child {}: height=MatchParent, is_vertical={}, result={}",
                     depth, child.tag, is_vertical, h);
            h
        }
        Some(AttrValue::WrapContent) => {
            // 带上高度上下文：子件本身是 `flex-wrap` 的 VLayout 时，展开列数需要它自己的
            // 可用高度。多行 Label 等既有分支只看 available_width ⇒ 传入第三、四参不改变旧数值。
            calculate_content_size_with_context(child, "height", available_width, available_height)
        }
        _ => {
            let h = if child.tag == "Collapse" {
                // Collapse 自带内容布局（面板头 + 展开内容），高度由自身内容决定，
                // 不能走「剩余空间均分」：均分给出与内容无关的高度，外边框会横切
                // 最后一个面板头、末条分割线落到框外（视觉上「最后一格间距变窄」）。
                calculate_content_size_with_context(child, "height", available_width, available_height)
            } else if total_weight_y > 0 {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    weight_available_height * (*w as f32) / (total_weight_y as f32)
                } else {
                    weight_available_height / (total_weight_y as f32)
                }
            } else {
                weight_available_height / (child_count as f32)
            };
            debug!("DEBUG [{}] Child {}: no height attr, total_weight_y={}, weight_available_height={}, result={}", depth, child.tag, total_weight_y, weight_available_height, h);
            h
        }
    };

    // 通用尺寸约束（min/max）：顺序流摆放、换行估价、游标推进共用本出口，夹后尺寸一致。
    clamp_to_size_constraints(child, child_width, child_height, available_width, available_height)
}

/// 换行容器的 `wrap_content` 尺寸（**估算侧**）。
///
/// 立项原话是「真实成本不在排布循环，而在容器 `wrap_content` 尺寸估算须按行数扩展」：只改
/// 摆放侧的话盒子仍停在单行高度，多出来的行会溢出背景、压住下一个兄弟件。本函数与摆放侧共用
/// [`flow_wrap_plan`]，因此行数、行高、行间距在两处必然一致。
///
/// 返回 `None` ⇒ 换行不生效（含四条互斥情形），调用方沿用既有单行累加口径，逐位不变。
fn wrapped_content_size(component: &Component, dimension: &str, available_width: f32, available_height: f32) -> Option<f32> {
    // 只有顺序流容器有「换行」语义：BoxLayout/FrameLayout 是叠放、GridLayout 自有 rows/cols，
    // 均在 `documents/zh/container.md` 的不适用清单里登记，此处一律 None 不参与。
    // Layout 与 VLayout/HLayout 同族，方向由 `flow_is_vertical` 统一判定。
    if !is_flow_container(&component.tag) {
        return None;
    }
    let is_vertical = flow_is_vertical(component);
    let paddings = get_padding(component);
    let borders = get_borders(component);
    let extra_w = paddings.0 + paddings.2 + borders.0 + borders.2;
    let extra_h = paddings.1 + paddings.3 + borders.1 + borders.3;
    let main_key = if is_vertical { "height" } else { "width" };
    let parent_main = if is_vertical { available_height } else { available_width };

    // 主轴可用长度：自身显式数字/`match_parent` 都以上下文可用值为基准解析（与
    // `calculate_position_and_size` 同序），`wrap_content`/未写 ⇒ 无参照系 ⇒ 不换行。
    let main_available = flow_content_extent(component, main_key, parent_main, if is_vertical { extra_h } else { extra_w });
    let flow = flow_children(component);
    if !flow_wrap_active(component, is_vertical, &flow, main_available) {
        return None;
    }

    let content_width = flow_content_extent(component, "width", available_width, extra_w);
    let content_height = flow_content_extent(component, "height", available_height, extra_h);
    let space = get_attr_as_float(component, "space", 0.0).max(get_attr_as_float(component, "gap", 0.0));
    let sizes: Vec<(f32, f32)> = flow
        .iter()
        .map(|(_, child)| {
            // 权重池/`match_parent` 均分在换行档不可达（[`flow_wrap_conflicts`] 已把这类容器
            // 整体判为不换行），故这些字段填 0 也不会影响数值，仅为满足签名。
            flow_child_size(
                child,
                &FlowSizes {
                    is_vertical,
                    depth: 0,
                    child_count: flow_occupant_count(component),
                    available_width: content_width,
                    available_height: content_height,
                    weight_available_width: 0.0,
                    weight_available_height: 0.0,
                    total_weight_x: 0,
                    total_weight_y: 0,
                    match_parent_unit_width: 0.0,
                    match_parent_unit_height: 0.0,
                    shrink_main: 1.0,
                },
            )
        })
        .collect();
    let items = flow_plan_items(component, &flow, &sizes, is_vertical, space);
    let plan = flow_wrap_plan(&items, main_available, line_spacing(component));
    // 交叉轴总占位 = 末行的起点 + 末行的交叉尺寸（行间 `line-spacing` 已在计划里累计）。
    let cross_total = plan.last().map(|p| p.line_cross_start + p.line_cross).unwrap_or(0.0);
    let main_total = flow_line_uses(&plan, &items).into_iter().fold(0.0f32, f32::max);

    let size = if is_vertical {
        if dimension == "width" { cross_total + extra_w } else { main_total + extra_h }
    } else {
        if dimension == "width" { main_total + extra_w } else { cross_total + extra_h }
    };
    // 高度保留既有分支的 50 兜底（盒高为 0 时背景/边框不可省，是历史页面的既成依赖），
    // 换行档不新立下界。
    Some(if dimension == "width" { size.max(0.0) } else { size.max(50.0) })
}

/// 容器某一轴的内容区可用长度：自身显式数字/`match_parent` 以上下文可用值为基准解析，
/// `wrap_content`/未写则原样透传上下文，最后扣掉该轴的 `padding + border`。
fn flow_content_extent(component: &Component, key: &str, context_available: f32, extra: f32) -> f32 {
    let own = match component.attributes.get(key) {
        Some(AttrValue::Number(value, unit)) => resolve_number_px(*value, unit.as_deref(), context_available),
        Some(AttrValue::MatchParent) => context_available,
        _ => context_available,
    };
    (own - extra).max(0.0)
}

/// 沿给定方向**递归**平移整棵布局子树。
///
/// 必需递归：[`LayoutResult`] 存的是绝对坐标，只改顶层会让子件留在原地（表现为「容器动了、
/// 内容没动」）。调用点两处，都是「先按左上角落位算完，再把余量补成位移」的路子：
/// `justify-content` 的主轴剩余空间分配与 `GridLayout` 的单元格内对齐。
fn translate_result(node: &mut LayoutResult, dx: f32, dy: f32) {
    node.x += dx;
    node.y += dy;
    for child in &mut node.children {
        translate_result(child, dx, dy);
    }
}

#[derive(Debug, Clone, Default)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub resizable: bool,
    pub minimizable: bool,
    pub maximizable: bool,
    pub closeable: bool,
    pub decorations: bool,
    pub transparent: bool,
    pub always_on_top: bool,
    pub maximized: bool,
    pub visible: bool,
    pub fullscreen: bool,
    pub focused: bool,
    /// 窗口层级（对齐 winit `WindowLevel`，建窗期生效）。归一化取值：
    /// `normal`（默认）/ `always-on-top` / `always-on-bottom`。
    /// 为 `normal`（或未写）时由旧 `always_on_top` bool 回落，保证既有 `.ui` 逐位不变（零回归）。
    /// 注：winit 0.30.13 的 `WindowLevel` 仅此三档，无 Floating / 自定义数值层级。
    pub window_level: String,
    /// 打开显示形式（建窗期生效）。归一化取值：
    /// `normal`（默认）/ `centered` / `maximized` / `fullscreen` / `minimized`。
    /// 为 `normal`（或未写）时由旧 `maximized`/`fullscreen` bool 回落（零回归）；
    /// `centered` 因 winit 0.30.13 无建窗居中枚举与运行期 `set_position`，故按主显示器尺寸
    /// 在建窗前算出物理偏移施加；`minimized` 由建窗后补一次 `set_minimized(true)` 实现。
    pub display_mode: String,
    /// 窗口图标资源路径（标题栏 / 任务栏图标）。空表示使用系统默认图标。
    pub icon: String,
    /// 渲染分辨率缩放比（相对 OS 物理像素），DSL 属性 `render-scale`。默认 `1.0` =
    /// 与 OS 物理尺寸逐像素一致（零回归）；`0.5` 表示只按 1/4 像素数光栅化+上传、
    /// 由合成器拉伸回原尺寸（Retina 高分屏软路径的「性能档」，代价是文字略软）。
    /// 实际封顶由 core `Window::resize_surface` 应用。
    pub render_scale: f32,
    /// 铺屏底色（DSL `background-color`）。空串 = 未声明 ⇒ 渲染器铺底回落主题 `background_color`。
    ///
    /// 这条属性过去在解析期就被丢掉，写了既不生效也不告警（想做
    /// 「整幅蓝底 + 居中白卡」的登录页只能把底色改写在包裹整页的容器上）。现在它进 `WindowConfig`，
    /// 由 core `WindowAttr::from_window_config` 解析成 clear color，声明优先、主题兜底。
    ///
    /// 此处只原样存字符串、不在 ui 层校验色值：全仓颜色解析只有一处实现
    /// （core `ui::builder::parse_color`），在这里重复一份关键字表必然漂移。
    pub background_color: String,
    /// 常驻层开关（DSL `persistent-layer: auto | none | all`，别名 `dialog: true` ⇒ `none`）。三态：
    /// - `None`（未声明）⇒ 完全走运行期门控（进程级名单 / 窗口级 API），与改造前逐位一致（零回归）；
    /// - `Some(false)` ⇒ 本 `.ui` 作为内容界面时**不叠任何常驻层**（对话框窗不凭空长出顶栏）；
    /// - `Some(true)` ⇒ 强制叠加（压过应用侧黑名单）。
    ///
    /// 存在理由：常驻层默认「所有窗口、所有界面都叠」，而应用侧只能按
    /// 内容界面 `.ui` 名列**进程级**黑名单（`exclude_persistent_on`）——漏一个名字就多一个凭空
    /// 长出顶栏、内容整体下移一个条带高度的对话框。现在页面自己声明即可，业务无需持有 window_id；
    /// 生效链口径见 core `ui::persistent_layer::declare_dsl_retention`（由 DSL 解析路径自动回报）。
    pub persistent_layer: Option<bool>,
    /// 常驻层显隐的**数据驱动绑定**（DSL `rail-visible: {{表达式}}`）。
    ///
    /// 与 [`Self::persistent_layer`] 的分工：后者是**静态**三态声明（建窗期一次定死），本字段是
    /// 交给运行期按当前模型反复求值的表达式（「有数据才显示常驻层」这类判据只能来自模型）。
    /// 存的是**带 `{{}}` 的表达式原文**（词法的 `Interpolation`/`Expression` 两态在入表时统一
    /// 包回花括号，反引号 `Template` 原样保留），求值出口只有 core
    /// `ui::widget_factory::WidgetFactory::apply_rail_visible_expr` 一处；生效链口径见 core
    /// `ui::persistent_layer::declare_dsl_retention`（由 DSL 解析路径自动回报）。
    ///
    /// `None`（未声明）⇒ 本能力零参与，判定退回「运行期显隐 ＞ 窗口级 ＞ DSL 声明 ＞ 进程级」四层。
    pub rail_visible: Option<String>,
}

impl WindowConfig {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            width: 800,
            height: 600,
            x: -1,
            y: -1,
            min_width: 0,
            min_height: 0,
            max_width: 0,
            max_height: 0,
            resizable: true,
            minimizable: true,
            maximizable: true,
            closeable: true,
            decorations: true,
            transparent: false,
            always_on_top: false,
            maximized: false,
            visible: true,
            fullscreen: false,
            focused: true,
            window_level: "normal".to_string(),
            display_mode: "normal".to_string(),
            icon: String::new(),
            // 注：`derive(Default)` 得到的是 0.0，core `resize_surface` 把 `rs<=0` 与 1.0
            // 同样按恒等处理，故两种构造途径的桌面数值表现一致（零回归）。
            render_scale: 1.0,
            background_color: String::new(),
            persistent_layer: None,
            rail_visible: None,
        }
    }

    pub fn from_component(component: &Component) -> Self {
        let mut config = Self::new();
        
        if let Some(AttrValue::String(title)) = component.attributes.get("title") {
            config.title = title.clone();
        }
        if let Some(AttrValue::Number(width, unit)) = component.attributes.get("width") {
            config.width = convert_to_px(*width, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(height, unit)) = component.attributes.get("height") {
            config.height = convert_to_px(*height, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(x, unit)) = component.attributes.get("x") {
            config.x = convert_to_px(*x, unit.as_deref()) as i32;
        }
        if let Some(AttrValue::Number(y, unit)) = component.attributes.get("y") {
            config.y = convert_to_px(*y, unit.as_deref()) as i32;
        }
        if let Some(AttrValue::Number(min_width, unit)) = component.attributes.get("min_width")
            .or_else(|| component.attributes.get("min-width")) {
            config.min_width = convert_to_px(*min_width, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(min_height, unit)) = component.attributes.get("min_height")
            .or_else(|| component.attributes.get("min-height")) {
            config.min_height = convert_to_px(*min_height, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(max_width, unit)) = component.attributes.get("max_width")
            .or_else(|| component.attributes.get("max-width")) {
            config.max_width = convert_to_px(*max_width, unit.as_deref()) as u32;
        }
        if let Some(AttrValue::Number(max_height, unit)) = component.attributes.get("max_height")
            .or_else(|| component.attributes.get("max-height")) {
            config.max_height = convert_to_px(*max_height, unit.as_deref()) as u32;
        }
        if let Some(v) = get_bool_attr(component, "resizable") {
            config.resizable = v;
        }
        if let Some(v) = get_bool_attr(component, "minimizable") {
            config.minimizable = v;
        }
        if let Some(v) = get_bool_attr(component, "maximizable") {
            config.maximizable = v;
        }
        if let Some(v) = get_bool_attr(component, "closeable") {
            config.closeable = v;
        }
        if let Some(v) = get_bool_attr(component, "decorations") {
            config.decorations = v;
        }
        // borderless / frameless：无边框别名属性，为 true 时反推关闭系统边框装饰
        for key in ["borderless", "frameless"] {
            if let Some(v) = get_bool_attr(component, key) {
                config.decorations = !v;
            }
        }
        if let Some(v) = get_bool_attr(component, "transparent") {
            config.transparent = v;
        }
        if let Some(v) = get_bool_attr(component, "always_on_top")
            .or_else(|| get_bool_attr(component, "always-on-top")) {
            config.always_on_top = v;
        }
        if let Some(v) = get_bool_attr(component, "maximized") {
            config.maximized = v;
        }
        if let Some(v) = get_bool_attr(component, "visible") {
            config.visible = v;
        }
        if let Some(v) = get_bool_attr(component, "fullscreen") {
            config.fullscreen = v;
        }
        if let Some(v) = get_bool_attr(component, "focused") {
            config.focused = v;
        }
        // 窗口层级 `window-level`：归一化为小写 kebab，仅接受 winit 0.30.13 支持的三档，
        // 未支持/非法值告警并回退 `normal`（此时建窗层由旧 always-on-top bool 兜底，零回归）。
        if let Some(AttrValue::String(s)) = component
            .attributes
            .get("window-level")
            .or_else(|| component.attributes.get("window_level"))
        {
            let norm = s.trim().to_lowercase().replace('_', "-");
            match norm.as_str() {
                "normal" | "always-on-top" | "always-on-bottom" => config.window_level = norm,
                other => warn!(
                    "窗口 window-level 取值 `{other}` 在当前 winit 不支持或非法，回退 `normal`（可用：normal / always-on-top / always-on-bottom）"
                ),
            }
        }
        // 打开显示形式 `display-mode`：归一化后仅接受 normal/centered/maximized/fullscreen/minimized，
        // 非法值告警回退 `normal`（回退后 maximized/fullscreen 仍由旧 bool 兜底，零回归）。
        if let Some(AttrValue::String(s)) = component
            .attributes
            .get("display-mode")
            .or_else(|| component.attributes.get("display_mode"))
        {
            let norm = s.trim().to_lowercase().replace('_', "-");
            match norm.as_str() {
                "normal" | "centered" | "maximized" | "fullscreen" | "minimized" => {
                    config.display_mode = norm
                }
                other => warn!(
                    "窗口 display-mode 取值 `{other}` 非法，回退 `normal`（可用：normal / centered / maximized / fullscreen / minimized）"
                ),
            }
        }
        // 窗口图标资源路径（标题栏/任务栏图标）；空则用系统默认。
        if let Some(AttrValue::String(p)) = component.attributes.get("icon") {
            config.icon = p.clone();
        }
        // 渲染分辨率缩放比：`render-scale: 0.5`（也接受 `50%`）。只接受
        // (0, 4] 的合理区间——>1 是超采样、软路径代价远超收益，越界则保留默认 1.0 并告警。
        if let Some(AttrValue::Number(v, unit)) = component
            .attributes
            .get("render-scale")
            .or_else(|| component.attributes.get("render_scale"))
        {
            let ratio = if unit.as_deref() == Some("%") { *v / 100.0 } else { *v };
            if ratio > 0.0 && ratio <= 4.0 {
                config.render_scale = ratio;
            } else {
                warn!(
                    "忽略非法 render-scale 值 {}（合法区间 (0, 4]，% 单位按 /100 换算），沿用默认 1.0",
                    ratio
                );
            }
        }
        
        // 铺屏底色 `background-color`：`#rrggbb` / `#rrggbbaa` 由词法给出 `Color`，
        // 带引号或色名写法给出 `String`，两种都收；是否真能解成颜色由 core 那一份解析器定
        //（解不成会去重告警并回落主题底色，不再静默失效）。
        for key in ["background-color", "background_color"] {
            if let Some(v) = component
                .attributes
                .get(key)
                .and_then(|a| match a {
                    AttrValue::Color(c) | AttrValue::String(c) => Some(c.trim().to_string()),
                    _ => None,
                })
                && !v.is_empty() {
                    config.background_color = v;
                }
        }

        // 常驻层开关：`persistent-layer: none|all|auto`（也接受布尔 `false|true`），
        // 别名 `dialog: true` ⇒ `none`。两个都写了时以 `persistent-layer` 为准（更具体）。
        // 非法取值告警后按「未声明」处理，与改造前行为一致（不猜用户想写什么）。
        if let Some(v) = component
            .attributes
            .get("persistent-layer")
            .or_else(|| component.attributes.get("persistent_layer"))
        {
            let parsed = match v {
                AttrValue::Bool(b) => Some(*b),
                AttrValue::String(s) => match s.trim().to_lowercase().replace('_', "-").as_str() {
                    "none" | "off" | "false" => Some(false),
                    "all" | "on" | "true" => Some(true),
                    "auto" | "default" => None,
                    other => {
                        warn!(
                            "窗口 persistent-layer 取值 `{other}` 非法，按未声明处理（可用：auto / none / all）"
                        );
                        None
                    }
                },
                other => {
                    warn!("窗口 persistent-layer 需写 `auto|none|all` 或 `true|false`，实际={other:?}，按未声明处理");
                    None
                }
            };
            config.persistent_layer = parsed;
        } else if let Some(dialog) = get_bool_attr(component, "dialog") {
            // `dialog: true` 只是「本窗不叠常驻层」的别名，**不**改系统边框/置底/模态行为。
            config.persistent_layer = if dialog { Some(false) } else { None };
        }

        // 常驻层显隐绑定：`rail-visible: {{表达式}}`
        // （别名 `persistent-layer-visible`）。只接受**绑定形态**——字面量 `true|false` 的静态取舍
        // 属上面 `persistent-layer` 的口径，写在这里会在运行期反复求同一个常量、语义为空，
        // 故非法取值告警后按未声明处理（不猜用户想写什么，同 `window-level` 的处置）。
        // 入表统一包回 `{{}}`：core 侧只有「模板求值」这一个出口，不必为裸字段名再开第二条判据。
        for key in ["rail-visible", "rail_visible", "persistent-layer-visible", "persistent_layer_visible"] {
            let Some(v) = component.attributes.get(key) else { continue };
            config.rail_visible = match v {
                AttrValue::Interpolation(s) | AttrValue::Expression(s) => {
                    let inner = s.trim();
                    (!inner.is_empty()).then(|| format!("{{{{{inner}}}}}"))
                }
                AttrValue::Template(s) => Some(s.clone()),
                other => {
                    warn!(
                        "窗口 rail-visible 需写成绑定（如 `rail-visible: {{has_data}}`），实际={other:?}，按未声明处理"
                    );
                    None
                }
            };
            break;
        }

        config
    }

    pub fn from_component_with_dpi(component: &Component, _dpi: f32) -> Self {
        Self::from_component(component)
    }
}

#[derive(Debug, Clone)]
pub struct LocateResult {
    pub layouts: Vec<LayoutResult>,
    pub window_config: Option<WindowConfig>,
}

#[derive(Debug, Clone)]
pub struct WindowDefinition {
    pub config: WindowConfig,
    pub components: Vec<Component>,
    pub layouts: Vec<LayoutResult>,
    /// 来源 `.ui` 名（已去 `.ui` 后缀，如 `ui/login`）；空串 = 未知。
    ///
    /// 存在理由：本结构由 DSL 解析产出，而**哪个文件**产出的它不属于 DSL 内容，
    /// 故只能由解析调用方（各平台 `load_ui`）盖印。各平台建窗时把它作为内容视图的 `ui_name` 登记，
    /// 一切「按 ui_name 生效」的运行期接口（常驻层保留名单 `exclude_persistent_on`、`get_id_by_ui_name`、
    /// 按名开浮层、`register_rail_active_key`）才能命中启动页；旧口径把**窗口标题**当 `ui_name` 登记，
    /// 名单里的 `"ui/login"` 与视图登记的 `"心电管理系统"` 永远对不上 ⇒ 启动页上这些门控全部静默失效。
    pub ui_name: String,
}

impl WindowDefinition {
    /// 该窗内容视图应登记的 `ui_name`：优先来源 `.ui` 名，未盖印（空）才回落窗口标题。
    ///
    /// 回落分支只为「拿不到来源名」的旧调用点保留行为，不是默认路径：正常启动链路一定会带上 `.ui` 名。
    /// 标题只应填 `view_name`（日志/调试用），不得冒充 `ui_name`。
    pub fn view_ui_name(&self) -> &str {
        if self.ui_name.is_empty() { &self.config.title } else { &self.ui_name }
    }
}

#[derive(Debug, Clone)]
pub struct MultiWindowResult {
    pub windows: Vec<WindowDefinition>,
    pub non_window_layouts: Vec<LayoutResult>,
}

#[derive(Debug, Clone)]
pub struct LayoutResult {
    pub id: u64,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub children: Vec<LayoutResult>,
}

struct LayoutContext {
    parent_x: f32,
    parent_y: f32,
    parent_width: f32,
    parent_height: f32,
    parent_padding: (f32, f32, f32, f32), // left, top, right, bottom
    /// 父级是否已按本件 DSL 声明求出「该件应占的槽位」。
    ///
    /// 为 `true` 时，`parent_width/parent_height` 即父级摆放循环算好的槽位像素，
    /// 子件的 `%` 尺寸只应取槽位、不得再乘一次；为 `false` 时保持旧语义
    /// （`parent_*` 是父容器可用尺寸，`%` 按父尺寸换算）。
    /// 仅顺序流摆放与 Box/Frame/Stack 主体置真，其余入口逐位不变。
    slot_resolved: bool,
    /// 尺寸约束（`min-width` 等百分比值）的参照基准宽：父容器内容区宽（不是本件槽位）。
    ///
    /// 与 `parent_width` 的分工：`slot_resolved` 时 `parent_width` 是本件槽位，百分比约束若拿它
    /// 换算会把 `50%` 解成槽位的一半；约束一律按父容器内容区基准解，故单列一份。
    constraint_base_width: f32,
    /// 尺寸约束百分比参照基准高（同 [`Self::constraint_base_width`]）。
    constraint_base_height: f32,
}

pub fn locate(tree: &[Component]) -> Vec<LayoutResult> {
    locate_impl(tree)
}

pub fn locate_with_dpi(tree: &[Component], _dpi: f32) -> Vec<LayoutResult> {
    locate(tree)
}

fn locate_impl(tree: &[Component]) -> Vec<LayoutResult> {
    let mut results = Vec::new();
    for (i, component) in tree.iter().enumerate() {
        if component.tag == "Window" {
            let config = WindowConfig::from_component(component);
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: config.width as f32,
                    parent_height: config.height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                    slot_resolved: false,
                    constraint_base_width: config.width as f32,
                    constraint_base_height: config.height as f32,
                };
                let result = locate_component(child, &context, child_idx, 0);
                children_layouts.push(result);
            }
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: config.width as f32,
                height: config.height as f32,
                children: children_layouts,
            };
            results.push(window_layout);
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: 800.0,
                parent_height: 600.0,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                slot_resolved: false,
                constraint_base_width: 800.0,
                constraint_base_height: 600.0,
            };
            let result = locate_component(component, &context, i, 0);
            results.push(result);
        }
    }
    results
}

pub fn locate_with_window_config(tree: &[Component]) -> LocateResult {
    locate_with_window_config_and_size(tree, 0, 0)
}

pub fn locate_with_window_config_and_dpi(tree: &[Component], width: u32, height: u32, _dpi: f32) -> LocateResult {
    locate_with_window_config_and_size(tree, width, height)
}

pub fn locate_with_window_config_and_size(tree: &[Component], width: u32, height: u32) -> LocateResult {
    tracing::debug!("=== locate_with_window_config_and_size ===");
    tracing::debug!("Window size: {}x{}", width, height);
    
    let mut window_config: Option<WindowConfig> = None;
    let mut results = Vec::new();
    
    tracing::debug!("Root context: width={}, height={}", width, height);
    
    for (i, component) in tree.iter().enumerate() {
        tracing::debug!("Processing root component {}: {}", i, component.tag);
        if component.tag == "Window" {
            let mut config = WindowConfig::from_component(component);
            let final_width = if width > 0 { width } else { config.width };
            let final_height = if height > 0 { height } else { config.height };
            config.width = final_width;
            config.height = final_height;
            window_config = Some(config);
            
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: final_width as f32,
                    parent_height: final_height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                    slot_resolved: false,
                    constraint_base_width: final_width as f32,
                    constraint_base_height: final_height as f32,
                };
                let result = locate_component(child, &context, child_idx, 0);
                tracing::debug!("Layout {}: x={}, y={}, width={}, height={}", child.id, result.x, result.y, result.width, result.height);
                children_layouts.push(result);
            }
            
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: final_width as f32,
                height: final_height as f32,
                children: children_layouts,
            };
            results.push(window_layout);
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: if width > 0 { width as f32 } else { 800.0 },
                parent_height: if height > 0 { height as f32 } else { 600.0 },
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                slot_resolved: false,
                constraint_base_width: if width > 0 { width as f32 } else { 800.0 },
                constraint_base_height: if height > 0 { height as f32 } else { 600.0 },
            };
            let result = locate_component(component, &context, i, 0);
            tracing::debug!("Layout {}: x={}, y={}, width={}, height={}", component.id, result.x, result.y, result.width, result.height);
            results.push(result);
        }
    }
    
    LocateResult {
        layouts: results,
        window_config,
    }
}

pub fn locate_with_size(components: &[Component], width: u32, height: u32) -> Vec<LayoutResult> {
    locate_with_size_impl(components, width, height)
}

pub fn locate_with_size_and_dpi(components: &[Component], width: u32, height: u32, _dpi: f32) -> Vec<LayoutResult> {
    locate_with_size(components, width, height)
}

fn locate_with_size_impl(components: &[Component], width: u32, height: u32) -> Vec<LayoutResult> {
    let mut results = Vec::new();
    
    for (i, component) in components.iter().enumerate() {
        if component.tag == "Window" {
            // Window 缁勪欢闇€瑕佺壒娈婂鐞嗭細浣跨敤瀹為檯绐楀彛灏哄浣滀负瀛愮粍浠剁殑鐖朵笂涓嬫枃锛?
            // 鑰屼笉鏄?Window 鑷韩鐨?width/height 灞炴€?
            let config = WindowConfig::from_component(component);
            let final_width = if width > 0 { width } else { config.width };
            let final_height = if height > 0 { height } else { config.height };
            
            let mut children_layouts = Vec::new();
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: final_width as f32,
                    parent_height: final_height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                    slot_resolved: false,
                    constraint_base_width: final_width as f32,
                    constraint_base_height: final_height as f32,
                };
                let result = locate_component(child, &context, child_idx, 0);
                children_layouts.push(result);
            }
            
            let window_layout = LayoutResult {
                id: component.id,
                name: component.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: final_width as f32,
                height: final_height as f32,
                children: children_layouts,
            };
            results.push(window_layout);
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: width as f32,
                parent_height: height as f32,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                slot_resolved: false,
                constraint_base_width: width as f32,
                constraint_base_height: height as f32,
            };
            let result = locate_component(component, &context, i, 0);
            results.push(result);
        }
    }
    
    results
}

pub fn locate_multi_window(tree: &Vec<Component>) -> MultiWindowResult {
    locate_multi_window_impl(tree)
}

/// 启动页可以直接使用布局根；为它建立默认窗口，保留原组件 id 与内容树。
/// 空树仍返回空窗口，由平台报告无效启动页。
pub fn locate_start_windows(tree: &Vec<Component>) -> MultiWindowResult {
    if tree.is_empty() || tree.iter().any(|c| c.tag == "Window") {
        return locate_multi_window(tree);
    }
    let mut shell = Component::new("Window".to_string());
    shell.children = tree.clone();
    locate_multi_window(&vec![shell])
}

pub fn locate_multi_window_with_dpi(tree: &Vec<Component>, _dpi: f32) -> MultiWindowResult {
    locate_multi_window(tree)
}

fn locate_multi_window_impl(tree: &Vec<Component>) -> MultiWindowResult {
    let mut windows = Vec::new();
    let mut non_window_layouts = Vec::new();
    
    for component in tree {
        if component.tag == "Window" {
            let config = WindowConfig::from_component(component);
            let mut layouts = Vec::new();
            
            for (child_idx, child) in component.children.iter().enumerate() {
                let context = LayoutContext {
                    parent_x: 0.0,
                    parent_y: 0.0,
                    parent_width: config.width as f32,
                    parent_height: config.height as f32,
                    parent_padding: (0.0, 0.0, 0.0, 0.0),
                    slot_resolved: false,
                    constraint_base_width: config.width as f32,
                    constraint_base_height: config.height as f32,
                };
                let result = locate_component(child, &context, child_idx, 0);
                layouts.push(result);
            }
            
            windows.push(WindowDefinition {
                config,
                components: component.children.clone(),
                layouts,
                // 来源 `.ui` 名不属 DSL 内容，由解析调用方（各平台 `load_ui`）事后盖印。
                ui_name: String::new(),
            });
        } else {
            let context = LayoutContext {
                parent_x: 0.0,
                parent_y: 0.0,
                parent_width: 800.0,
                parent_height: 600.0,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                slot_resolved: false,
                constraint_base_width: 800.0,
                constraint_base_height: 600.0,
            };
            let result = locate_component(component, &context, non_window_layouts.len(), 0);
            non_window_layouts.push(result);
        }
    }
    
    MultiWindowResult {
        windows,
        non_window_layouts,
    }
}

fn locate_component(component: &Component, context: &LayoutContext, _index: usize, depth: usize) -> LayoutResult {
    // 通用显隐位 `hidden: true`：直接返回零尺寸、无子项的占位布局（仍与父级 children 逐项
    // 一一对齐，供工厂/渲染按位置 zip 时自然跳过），不参与自身尺寸/子树布局计算。
    if is_hidden_component(component) {
        return LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            children: Vec::new(),
        };
    }
    // 结构 tag（VisualState / VisualStateTransition / ImplicitAnimation）不建件、不占几何：
    // 返回零尺寸占位（仍与父级 children 逐位对齐，`collect_state_declarations` 的锁步摘除
    // 不受影响），且不参与子件累计——否则启动路径对「passes 摘除前」的原始树 locate 时，
    // 结构 tag 的 content_size 会计入容器累计，产生「容器溢出」噪声 warn。
    if is_layout_void_tag(&component.tag) {
        return LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            children: Vec::new(),
        };
    }
    // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍囷紝涓嶅弬涓庣埗瀹瑰櫒甯冨眬璁＄畻
    if is_floating_component(&component.tag) {
        // Drawer 特例：从窗口边缘滑出的侧滑面板，按 placement(left/right/top/bottom) 贴边定位，
        // 不走 position 九宫格 / x/y 属性（左/右贴满全高，上/下贴满全宽）。
        if component.tag == "Drawer" {
            return locate_drawer(component, context);
        }
        // 百分比宽度/高度支持：若单位是 %，按父容器（窗口）对应方向尺寸换算
        let fw = get_floating_dimension(component, "width", 200.0, context.parent_width);
        let fh = get_floating_dimension(component, "height", 150.0, context.parent_height);
        // 通用尺寸约束（min/max）：浮层组件同样受约束，且在九宫格定位前夹取（居中基准用夹后尺寸）。
        let (fw, fh) = clamp_to_size_constraints(component, fw, fh, context.parent_width, context.parent_height);

        // position 九宫格定位：设定则自动计算 x/y（覆盖显式 x/y）；未设定走原有 x/y 属性。
        // `custom` 是「我自己摆」的显式声明，必须走 x/y 而不是落进
        // 九宫格兜底（旧实现把 custom 当未识别值 ⇒ 明明写了坐标却被居中）。
        // `offset-x`/`offset-y` 在**任一**落位路径之后统一叠加（口径同 Badge 的 offset），
        // 未声明 ⇒ 0 ⇒ 逐像素等于改造前。
        let (ox, oy) = floating_offset(component);
        let explicit_xy = || {
            (
                get_attr_as_float(component, "x", 0.0) + ox,
                get_attr_as_float(component, "y", 0.0) + oy,
            )
        };
        let (fx, fy) = match get_position_str(component) {
            Some(pos) if is_custom_position(&pos) => explicit_xy(),
            Some(pos) => {
                let (x, y) = compute_floating_pos(&pos, fw, fh, context);
                (x + ox, y + oy)
            }
            None => {
                // 除 Drawer 外，独立对话框 / 弹出框未显式设 position/x/y 时统一默认居中。
                // Drawer 已在上方特例返回贴边定位；ContextMenu 于光标处弹出、SpeedDial 是右下角
                // 常驻 FAB，二者属锚定位不进居中名单；贴触发控件的下拉 / 选择器同理不在此列。
                let has_xy = component.attributes.contains_key("x") || component.attributes.contains_key("y");
                if !has_xy && component.tag.as_str() == "SpeedDial" {
                    // SpeedDial 悬浮按钮：未声明 position/x/y 时默认贴窗口右下角（典型 FAB 锚定位）
                    let (x, y) = compute_floating_pos("bottom-right", fw, fh, context);
                    (x + ox, y + oy)
                } else if !has_xy && matches!(
                    component.tag.as_str(),
                    "Dialog" | "Popup" | "FileDialog" | "MessageBox" | "ProgressDialog"
                        | "AnimalDialog" | "FloatLayout"
                ) {
                    // 居中基准是**本视图内容区**（ctx.parent_*）：常驻层内缩已在
                    // `build_view_content_with_persistent_inset` 里以 locate(aw,ah) + 整树平移
                    // (dx,dy) 的形式承担，故「导航条让出的 50px」由框架算、业务不必手加。
                    let (x, y) = compute_floating_pos("center", fw, fh, context);
                    (x + ox, y + oy)
                } else {
                    explicit_xy()
                }
            }
        };

        return LayoutResult {
            id: component.id,
            name: component.tag.clone(),
            x: fx,
            y: fy,
            width: fw,
            height: fh,
            children: Vec::new(),
        };
    }

    let (x, y, mut width, mut height) = calculate_position_and_size(component, context);

    let id = component.id;
    let name = component.tag.clone();
    
    let has_weight = component.attributes.contains_key("weight");
    let is_height_zero = height.abs() < 0.0001;
    let is_width_zero = width.abs() < 0.0001;
    
    // 甯?weight 涓斿搴︽樉寮忎负 0锛堝 `width: 0 weight: 1`锛夛細calculate_position_and_size
    // 鍐呯殑 get_dimension 浼氭寜鍘熷 Number(0) 鐩存帴杩斿洖 0锛屽拷鐣ョ埗瀹瑰櫒鎸夋潈閲嶇畻鍑虹殑瀹為檯瀹藉害锛?
    // 瀵艰嚧璇ュ瓙缁勪欢锛堝強 ScrollView 杩欑被瀹瑰櫒鍐呭锛夊搴﹀缂╀负 0 鑰屼笉鍙銆備笌涓嬫柟楂樺害瀵圭О澶勭悊锛?
    // 鍥炴敹鐖朵笂涓嬫枃锛坈ontext.parent_width 宸插惈鐖剁骇鏉冮噸鍒嗛厤缁撴灉锛変綔涓烘湁鏁堝搴︺€?
    let mut effective_width = width;
    if has_weight && is_width_zero && context.parent_width > 0.0 {
        let margins = get_margins(component);
        let available_width = context.parent_width - context.parent_padding.0 - context.parent_padding.2;
        effective_width = (available_width - margins.0 - margins.2).max(0.0);
    }
    
    let mut effective_height = height;
    if has_weight && is_height_zero && context.parent_height > 0.0 {
        let margins = get_margins(component);
        let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3;
        effective_height = available_height - margins.1 - margins.3;
    }
    
    let child_context = LayoutContext {
        parent_x: x,
        parent_y: y,
        parent_width: effective_width,
        parent_height: effective_height,
        parent_padding: get_padding(component),
        slot_resolved: false,
        constraint_base_width: effective_width,
        constraint_base_height: effective_height,
    };
    
    let (mut children_results, actual_height) = calculate_children_layout(component, &child_context, depth + 1);

    // P1-5 容器级缩放：容器以自身左上角 (x, y) 为基准，等比缩放整棵子树几何。
    // 嵌套容器各自在本层对子树缩放后，祖先再统一缩放整棵子树 ⇒ 缩放因子自然连乘。
    // 容器自身布局盒（width/height 及对父级的占位）不变（transform 不回流）。
    if is_scale_container(&component.tag) {
        let s = component_scale(component);
        if (s - 1.0).abs() > 1e-4 {
            for child in &mut children_results {
                scale_result_about(child, x, y, s);
            }
        }
    }
    
    if has_weight && is_width_zero {
        width = effective_width;
    }
    
    if has_weight && is_height_zero {
        height = if effective_height > 0.0 {
            effective_height
        } else if actual_height > 0.0 {
            actual_height
        } else {
            0.0
        };
    }
    
    LayoutResult {
        id,
        name,
        x,
        y,
        width,
        height,
        children: children_results,
    }
}

fn calculate_children_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    if parent.tag == "BoxLayout" {
        return calculate_box_layout(parent, context, depth);
    }

    if parent.tag == "GridLayout" {
        return calculate_grid_layout(parent, context, depth);
    }

    if parent.tag == "FrameLayout" {
        // FrameLayout 已并入 BoxLayout：二者同为堆叠/叠加布局，BoxLayout 现已支持
        // 子组件级 h-align/v-align 覆盖，功能完全覆盖原 FrameLayout，故统一走 box 布局。
        return calculate_box_layout(parent, context, depth);
    }

    if parent.tag == "StackLayout" {
        // 叠放容器：只布局并只渲染「当前页」。此处**复用 BoxLayout 主体**（叠放语义一致——
        // 子件同占容器区域、按各自 h-align/v-align 落位），current 过滤不在本层做：构建期已由
        // `WidgetFactory::fold_stack_layouts` 把非当前页折叠成 `hidden`，走 `is_hidden_component`
        // 的既有截断（非当前页 → 零尺寸空布局、不建控件、不进渲染），故 box 主体天然只放当前页。
        return calculate_box_layout(parent, context, depth);
    }

    if parent.tag == "List" {
        return calculate_list_layout(parent, context, depth);
    }

    if parent.tag == "Repeater" {
        // Repeater 是叶子锚点：其直接子节点是委托模板母版，不参与布局、不建 widget。
        // 返回空 children 使工厂的子递归自然跳过模板（规避 {{字段}} 抢占与重复渲染）；
        // 真正的展开项由 WidgetFactory 注入父布局容器后另行布局。
        return (Vec::new(), 0.0);
    }

    if parent.tag == "GridView" {
        // GridView 的真实件档（`delegate-mode: widgets`）：工厂已把可视单元克隆注入**本节点**的
        // children，每个注入节点带 `grid-cell: "x,y,w,h"` 字面量。这里只解读、不重算。
        return calculate_grid_view_layout(parent, context, depth);
    }

    if parent.tag == "Form" {
        return calculate_form_layout(parent, context, depth);
    }

    if parent.tag == "PathLayout" {
        return calculate_path_layout(parent, context, depth);
    }
    
    let parent_borders = get_borders(parent);
    let available_width = context.parent_width - context.parent_padding.0 - context.parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - context.parent_padding.1 - context.parent_padding.3 - parent_borders.1 - parent_borders.3;
    
    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0));

    // 缁熻闈炴诞鍔ㄥ瓙缁勪欢鏁伴噺锛堢敤浜庨棿璺濊绠楋級
    let non_floating_count = parent.children.iter().filter(|c| !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag)).count();

    let mut fixed_width = 0.0;
    let mut fixed_height = 0.0;
    let mut total_weight_x = 0;
    let mut total_weight_y = 0;
    let weight_border_width = 0.0;
    let weight_border_height = 0.0;
    let mut match_parent_count_x = 0;
    let mut match_parent_count_y = 0;

    for child in &parent.children {
        // 娴姩缁勪欢涓嶅弬涓庡昂瀵歌绠?
        if is_floating_component(&child.tag) {
            continue;
        }
        
        // TabPage/TabItem 鐢?TabControl 鍐呴儴绠＄悊甯冨眬锛屼笉鍙備笌鐖跺鍣ㄧ殑灏哄璁＄畻
        if child.tag == "TabPage" || child.tag == "TabItem" {
            continue;
        }

        // hidden 组件不参与尺寸/权重统计（不占位，兄弟自动补位）
        if is_hidden_component(child) {
            continue;
        }

        // 结构 tag 不参与尺寸/权重统计（口径同 hidden：最终建件时已被摘除）
        if is_layout_void_tag(&child.tag) {
            continue;
        }

        match child.attributes.get("width") {
            Some(AttrValue::Weight(w)) => {
                total_weight_x += w;
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = resolve_number_px(*v, unit.as_deref(), available_width);
                if px_value.abs() > 0.0001 {
                    fixed_width += px_value;
                } else {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        total_weight_x += w;
                    } else {
                        total_weight_x += 1;
                    }
                }
            }
            Some(AttrValue::MatchParent) => {
                match_parent_count_x += 1;
            }
            Some(AttrValue::WrapContent) => {
                let content_size = calculate_content_size(child, "width");
                fixed_width += content_size;
                debug!("DEBUG [{}] Child {}: width=WrapContent, content_size={}, added to fixed_width", depth, child.tag, content_size);
            }
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_x += w;
                } else {
                    fixed_width += calculate_content_size(child, "width");
                }
            }
        }
        
        match child.attributes.get("height") {
            Some(AttrValue::Weight(w)) => {
                total_weight_y += w;
                debug!("DEBUG [{}] Child {}: height=Weight({}), added to total_weight_y", depth, child.tag, w);
            }
            Some(AttrValue::Number(v, unit)) => {
                let px_value = resolve_number_px(*v, unit.as_deref(), available_height);
                if px_value.abs() > 0.0001 {
                    fixed_height += px_value;
                    debug!("DEBUG [{}] Child {}: height=Number({}), added to fixed_height", depth, child.tag, v);
                } else {
                    if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                        total_weight_y += w;
                        debug!("DEBUG [{}] Child {}: height=0, weight={}, added to total_weight_y", depth, child.tag, w);
                    } else {
                        total_weight_y += 1;
                        debug!("DEBUG [{}] Child {}: height=0, no weight, added 1 to total_weight_y", depth, child.tag);
                    }
                }
            }
            Some(AttrValue::MatchParent) => {
                match_parent_count_y += 1;
                debug!("DEBUG [{}] Child {}: height=MatchParent, match_parent_count_y={}", depth, child.tag, match_parent_count_y);
            }
            Some(AttrValue::WrapContent) => {
                let content_size = calculate_content_size_with_context(child, "height", available_width, available_height);
                fixed_height += content_size;
                debug!("DEBUG [{}] Child {}: height=WrapContent, content_size={}, added to fixed_height", depth, child.tag, content_size);
            }
            _ => {
                if let Some(AttrValue::Weight(w)) = child.attributes.get("weight") {
                    total_weight_y += w;
                    debug!("[{}] Child {}: no height, weight={}, added to total_weight_y", depth, child.tag, w);
                } else {
                    let content_size = calculate_content_size_with_context(child, "height", available_width, available_height);
                    fixed_height += content_size;
                    debug!("[{}] Child {}: no height, no weight, content_size={}", depth, child.tag, content_size);
                }
            }
        }
    }
    
    if non_floating_count > 1 && space > 0.0 {
        fixed_width += space * (non_floating_count - 1) as f32;
        fixed_height += space * (non_floating_count - 1) as f32;
    }
    
    let weight_available_width = (available_width - fixed_width - weight_border_width).max(0.0);
    let weight_available_height = (available_height - fixed_height - weight_border_height).max(0.0);
    
    let match_parent_unit_width = if match_parent_count_x > 0 {
        weight_available_width / match_parent_count_x as f32
    } else {
        0.0
    };
    let match_parent_unit_height = if match_parent_count_y > 0 {
        weight_available_height / match_parent_count_y as f32
    } else {
        0.0
    };
    
    let mut results = Vec::new();
    // 流式子件在 `results` 中的下标（浮层/hidden 也 push 但不占流位、TabPage 根本不 push，
    // 故不能用子索引 `i` 反推）——`justify-content` 的主轴平移只作用于这批下标。
    let mut flow_positions: Vec<usize> = Vec::new();
    
    let is_vertical = flow_is_vertical(parent);
    // 交叉轴对齐默认：横向（交叉轴=垂直）读 v-align，纵向（交叉轴=水平）读 h-align。
    // 子件自身的 h-align/v-align（或 `gravity`/`align` 复合简写）可覆盖容器默认。
    // 缺省仍是 top/left → 交叉偏移 0，与既有布局逐位一致（零回归）。
    let container_h_align = effective_h_align(parent, "left");
    let container_v_align = effective_v_align(parent, "top");
    let mut offset_x = 0.0f32;
    let mut offset_y = 0.0f32;
    
    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0));
    
    // 把「量一个子件占多大」抽成 [`flow_child_size`]，摆放循环逐件调用它 —— 抽取是纯机械的，
    // 分支顺序、`debug!` 文案、除数（`parent.children.len()`）都不变，故非换行档逐位等价。
    // advice §21：`shrink-overflow: true` 时按主轴定长总量与可用空间的比算出等比收缩系数；
    // 未声明或没有溢出时恒为 1.0（既有页面逐位不变）。间距与权重/撑满件不参与收缩。
    let shrink_main = if shrink_overflow_enabled(parent)
        && (if is_vertical { total_weight_y == 0 && match_parent_count_y == 0 } else { total_weight_x == 0 && match_parent_count_x == 0 })
    {
        let fixed_main = if is_vertical { fixed_height } else { fixed_width };
        let gap_total = space * non_floating_count.saturating_sub(1) as f32;
        let content = fixed_main - gap_total;
        let budget = (if is_vertical { available_height } else { available_width }) - gap_total;
        if budget > 0.0 && content > budget {
            (budget / content).clamp(0.1, 1.0)
        } else {
            1.0
        }
    } else {
        1.0
    };
    let flow_sizes = FlowSizes {
        is_vertical,
        depth,
        child_count: flow_occupant_count(parent),
        available_width,
        available_height,
        weight_available_width,
        weight_available_height,
        total_weight_x,
        total_weight_y,
        match_parent_unit_width,
        match_parent_unit_height,
        shrink_main,
    };

    // 换行档必须先知道所有子件的尺寸才能定行（摆放循环是一边量一边放），所以在循环前整体多量
    // 一轮，交给唯一一份 [`flow_wrap_plan`] 分行；非换行档 `wrap_plan` 为空，循环走改造前的游标分支。
    //
    // 顺带处置：此处原有两段 `for child in &parent.children` 的「贡献量」循环，把结果赋给
    // `_width_contribution` / `_height_contribution` 后即刻丢弃 —— 纯死代码，却让每个子件都多跑一次
    // `calculate_content_size`（含多行 Label 的逐字折行模拟）。删除它只减少一次无用的重复测量，
    // 不影响任何几何量（同一文件内的实测金标数在删除前后一致）。
    let flow = flow_children(parent);
    let main_available = if is_vertical { available_height } else { available_width };
    let wrap_active = flow_wrap_active(parent, is_vertical, &flow, main_available);
    let (wrap_plan, wrap_items) = if wrap_active {
        let sizes: Vec<(f32, f32)> = flow.iter().map(|(_, child)| flow_child_size(child, &flow_sizes)).collect();
        let items = flow_plan_items(parent, &flow, &sizes, is_vertical, space);
        let plan = flow_wrap_plan(&items, main_available, line_spacing(parent));
        (plan, items)
    } else {
        (Vec::new(), Vec::new())
    };
    // 逐行主轴已用长度：换行档的 `justify-content` 余量与 `actual_height` 都取它，非换行档仍取游标。
    let line_uses = flow_line_uses(&wrap_plan, &wrap_items);
    let mut flow_index = 0usize;
    // advice §4.5：摆放循环顺带记下**首个整件落在容器主轴之外**的子件站点（溢出的可读点名，
    // 见 [`warn_flow_overflow_once`]）。零额外测量 —— 只在「本件起点已越界」且尚未记过时才建串。
    let mut overflow_straggler: Option<String> = None;
    // advice §21：溢出子件清单（最多 5 条，仅在本件确实越过容器主轴时收集，零告警则零分配）。
    let mut overflow_children: Vec<String> = Vec::new();

    for (i, child) in parent.children.iter().enumerate() {
        // 结构 tag（VisualState / VisualStateTransition / ImplicitAnimation）不建件、不占几何：
        // 推入零尺寸占位（保持与父 children 逐位 zip 对齐）且不推进 offset、不占流位——
        // 与 `collect_state_declarations` 摘除后的最终口径一致。[`flow_children`] 已把它们
        // 排除在 flow 序列之外，此处同样不推进 flow_index（二者对齐关系保持）。
        if is_layout_void_tag(&child.tag) {
            results.push(LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
                children: Vec::new(),
            });
            continue;
        }
        // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍囷紝涓嶅弬涓庡竷灞€鍋忕Щ
        if is_floating_component(&child.tag) {
            // 浮层子组件委托 locate_component：统一走 position 九宫格 + 百分比宽高逻辑，
            // 否则在 VLayout/HLayout/Box 容器内会退化为 x/y=0（左上角）且忽略百分比尺寸
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        
        // TabPage/TabItem 鐢?TabControl 鍐呴儴绠＄悊甯冨眬锛屼笉鍙備笌鐖跺鍣ㄧ殑甯冨眬璁＄畻
        if child.tag == "TabPage" || child.tag == "TabItem" {
            continue;
        }

        // hidden 组件：推入零尺寸空占位布局（保持与父 children 逐位 zip 对齐），
        // 但不推进 offset——不占据任何流式空间，兄弟组件自动补位。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }

        let child_borders = get_borders(child);
        let (child_width, child_height) = flow_child_size(child, &flow_sizes);

        // 主轴落位基准：非换行档取既有游标 `offset_x`/`offset_y`（逐位不变）；换行档取排线计划里
        // 本件的**行内**主轴起点（行首归零，故第二行不是第一行的延续）。
        let plan_item = wrap_plan.get(flow_index).copied();
        let (flow_offset_x, flow_offset_y) = match plan_item {
            Some(p) => {
                if is_vertical {
                    (0.0, p.main_start)
                } else {
                    (p.main_start, 0.0)
                }
            }
            None => (offset_x, offset_y),
        };

        // advice §4.5：本件的主轴起点已在容器可用长度之外 ⇒ 它就是「第一个整件掉出框外」的那一件。
        // 换行档刻意不记（`main_start` 是**行内**起点、每行归零，语义对不上；且溢出已被分行消化）。
        if !wrap_active {
            let main_start = if is_vertical { flow_offset_y } else { flow_offset_x };
            note_flow_straggler(&mut overflow_straggler, main_start, main_available, child);
            let main_size = if is_vertical { child_height } else { child_width };
            if main_available > 0.0 && main_start + main_size > main_available + 1.0 && overflow_children.len() < 5 {
                overflow_children.push(format!("{}({main_size:.0}px @ {main_start:.0}px)", component_site_label(child)));
            }
        }

        // 交叉轴对齐偏移：HLayout 按 v-align 在垂直方向定位（相对 available_height），
        // VLayout 按 h-align 在水平方向定位（相对 available_width）。子件覆盖容器默认，
        // `gravity`/`align` 复合简写居中于两者之间（见 [`effective_h_align`] 的三级回落）。
        //
        // 换行档把余量从「整条可用宽度/高度」换成**本行**的交叉尺寸（行高＝该行最高的一件，见
        // [`flow_wrap_plan`]），交叉轴起点再加上该行起点与本件自己的前置 margin；单行档保持改造前
        // 口径（行起点恒 0、交叉轴 margin 不参与落位）—— 那已是既有页面的既成事实，
        // 顺手统一等于改动所有页面。
        let (cross_slack, cross_base) = match plan_item {
            Some(p) => {
                let margins = get_margins(child);
                if is_vertical {
                    (p.line_cross - (child_width + margins.0 + margins.2), p.line_cross_start + margins.0)
                } else {
                    (p.line_cross - (child_height + margins.1 + margins.3), p.line_cross_start + margins.1)
                }
            }
            None if is_vertical => (available_width - child_width, 0.0),
            None => (available_height - child_height, 0.0),
        };
        let cross_offset = if is_vertical {
            let h_align = effective_h_align(child, &container_h_align);
            h_align_shift(&h_align, cross_slack) + cross_base
        } else {
            let v_align = effective_v_align(child, &container_v_align);
            v_align_shift(&v_align, cross_slack) + cross_base
        };

        // 注意：parent_x 已叠加"父容器 padding + border"，parent_width(=child_width) 亦已按父可用宽算好，
        // 故此处的 child_context 描述的是子件【自身外框】的定位基准。parent_padding 必须为 0——
        // 不能再填子件自己的 padding，否则 locate_component→calculate_position_and_size 会把子件的
        // padding 当成"父内缩"重复扣一次：导致每个 match_parent/weight 容器被自身 padding 二次收窄、
        // 并向右偏移一个 padding，内容外溢越过容器边框（如卡片右边框被内部 Tree/Input 盖住）。
        // 子件自身 padding 的正确作用点在下一层：locate_component 内为"子件的子树"构造的 child_context。
        let child_context = LayoutContext {
            parent_x: context.parent_x + context.parent_padding.0 + parent_borders.0 + flow_offset_x + if is_vertical { cross_offset } else { 0.0 },
            parent_y: context.parent_y + context.parent_padding.1 + parent_borders.1 + flow_offset_y + if is_vertical { 0.0 } else { cross_offset },
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: (0.0, 0.0, 0.0, 0.0),
            // 槽位已由上面的 `flow_child_size` 按本件 DSL 声明（含 `%` 与 `weight`）求解完毕，
            // 故子件自绘阶段不得再换算一次。
            slot_resolved: true,
            // 约束百分比基准取容器内容区（与 `flow_child_size` 夹取时同一基准）。
            constraint_base_width: available_width,
            constraint_base_height: available_height,
        };
        
        let mut child_result = locate_component(child, &child_context, i, depth);
        // `shrink-overflow` 收缩的是「槽位」：`locate_component` 仍按子件自身声明的定长尺寸返回，
        // 这里把结果盒同步到收缩后的槽位，避免「游标按 100 推进、控件仍画 120」的画点分叉。
        if shrink_main < 1.0 {
            child_result.width = child_width;
            child_result.height = child_height;
        }
        // 流内像素偏移（advice §5 ①）：`x` / `y` 对**流式子件**表示「相对流布局落点的偏移」，
        // 只平移本件与子树，**不推进主轴游标**（不占流位，兄弟仍按原顺序紧排）。
        // 与浮层的 `x`/`y`（`locate_floating` 里的绝对坐标）语义区分：浮层在上方
        // `is_floating_component` 分支已 `continue`，不会走到这里。
        // 与 Badge 的 `offset-x/offset-y` 同族，但粒度是整棵子树（`translate_result` 递归）。
        let flow_dx = get_attr_as_float(child, "x", 0.0);
        let flow_dy = get_attr_as_float(child, "y", 0.0);
        if flow_dx != 0.0 || flow_dy != 0.0 {
            translate_result(&mut child_result, flow_dx, flow_dy);
        }
        results.push(child_result);
        flow_positions.push(results.len() - 1);
        flow_index += 1;
        
        let child_margins = get_margins(child);
        if is_vertical {
            debug!("DEBUG [{}] After child {}: offset_y={}, child_height={}, borders=({},{}), margins=({},{}), space={}",
                     depth, child.tag, offset_y, child_height, child_borders.1, child_borders.3, child_margins.1, child_margins.3, space);
            offset_y += child_height + child_margins.1 + child_margins.3;
            // 浠呭綋鍚庣画杩樻湁闈炴诞鍔ㄥ瓙缁勪欢鏃舵墠娣诲姞闂磋窛
            let has_next_non_floating = parent.children[(i + 1)..].iter().any(|c| !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag));
            if has_next_non_floating {
                offset_y += space;
            }
            debug!("DEBUG [{}] New offset_y={}", depth, offset_y);
        } else {
            offset_x += child_width + child_margins.0 + child_margins.2;
            let has_next_non_floating = parent.children[(i + 1)..].iter().any(|c| !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag));
            if has_next_non_floating {
                offset_x += space;
            }
        }
    }
    
    // `justify-content`：把主轴剩余空间按声明方式分配给流式子件（仅顺序流容器有主轴，
    // BoxLayout/FrameLayout 的叠放语义无主轴，故不消费该属性）。
    //
    // 为何「循环后整体平移」而不是「循环内改起始 offset」：`offset_x/offset_y` 走到这里
    // 恰好已等于已用主轴长度（含 (n−1)×space 与逐件 margin），直接拿来算余量即可，
    // 省掉一次重复测量 pass；而平移要落到已生成的 `results` 上，必须递归（见
    // [`translate_result`]，`LayoutResult` 存绝对坐标）。
    //
    // 三条边界：
    // - 主轴方向存在 `weight` 时整段跳过——余量已被权重吃掉，再分布就是双重分配（互斥规则自然成立）；
    // - `slack` 为负（内容溢出容器）时钳 0，绝不把内容往回推成重叠；
    // - `wrap_content` 容器里可用≈已用 → `slack≈0` → 各模式自动退化为 `start`，无需特判。
    let justify = justify_mode(parent);
    let main_weight = if is_vertical { total_weight_y } else { total_weight_x };

    // advice §4.5：子件累计主轴超出容器 ⇒ 按控件标识 warn 一次（纯诊断，不改任何几何量）。
    //
    // 三道闸门把误报挡在门外：
    // - 只认顺序流容器（Layout/HLayout/VLayout）：口径同 [`wrapped_content_size`]，其余标签是叠放
    //   或自有排布规则，「主轴累计」对它们不是既成事实，报出来只是噪声；
    // - `wrap_active` 不报：溢出已由 [`flow_wrap_plan`] 分行消化；
    // - 容器该轴必须**有界**（[`main_axis_bounded`]）：`wrap_content` / 未写该轴时，容器自己的
    //   尺寸本就随内容长大，不存在「超出」。
    if !wrap_active && is_flow_container(&parent.tag) {
        let main_key = if is_vertical { "height" } else { "width" };
        if main_axis_bounded(parent, main_key) {
            let main_used = if is_vertical { offset_y } else { offset_x };
            if flow_overflow_over_main(main_used, main_available) > 0.0 {
                warn_flow_overflow_once(parent, is_vertical, main_used, main_available, overflow_straggler, main_weight > 0, &overflow_children);
            }
        }
    }

    // 分组：换行档**逐行**分布 —— CSS 语义下每行只用自己的余量、件序从该行 0 起算；
    // 非换行档恒为一组（全部流式件 + 循环累加出来的游标），数字与改造前逐位一致。
    let groups: Vec<(Vec<usize>, f32)> = if wrap_active {
        (0..line_uses.len())
            .map(|l| {
                let positions = wrap_plan
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.line == l)
                    .map(|(k, _)| flow_positions[k])
                    .collect();
                (positions, line_uses[l])
            })
            .collect()
    } else {
        vec![(flow_positions.clone(), if is_vertical { offset_y } else { offset_x })]
    };
    // `start`/未声明 = 当前行为，直接不进入分布逻辑（默认零回归）。
    if !matches!(justify.as_str(), "" | "start" | "flex-start") && main_weight == 0 {
        for (positions, main_used) in &groups {
            if positions.is_empty() {
                continue;
            }
            let slack = (main_available - *main_used).max(0.0);
            // (首件前置余量, 相邻两件之间再追加的余量)：该行第 k 个流式件平移 lead + gap×k。
            // 六档算式取自 [`justify_lead_gap`]——core 侧自绘容器消费同一个函数。
            let (lead, gap) = justify_lead_gap(&justify, slack, positions.len());
            if lead == 0.0 && gap == 0.0 {
                continue;
            }
            for (k, &result_index) in positions.iter().enumerate() {
                let delta = lead + gap * k as f32;
                if delta != 0.0 {
                    if is_vertical {
                        translate_result(&mut results[result_index], 0.0, delta);
                    } else {
                        translate_result(&mut results[result_index], delta, 0.0);
                    }
                }
            }
        }
    }

    // VLayout 换行后主轴（Y）用掉的量是**最高的一列**，不是游标终值（游标只走到最后一列）；
    // 这个回收量仅在「子件带 weight 且高度为 0」时被父级取用，故非换行档仍取游标，逐位不变。
    let actual_height = if is_vertical {
        if wrap_active {
            line_uses.iter().copied().fold(0.0f32, f32::max)
        } else {
            offset_y
        }
    } else {
        available_height
    };
    (results, actual_height)
}

/// 将 Form 级配置（label-width / label-position / inline / show-message /
/// hide-required-asterisk）下沉到其直接子 FormItem 上未显式设置的项。
/// 这样布局引擎与 widget 构建都能从 FormItem 自身读到一致的有效值，
/// 无需在两者间传递父容器上下文。
pub fn propagate_form_attrs(tree: &mut [Component]) {
    for node in tree.iter_mut() {
        if node.tag == "Form" {
            let lw = node.attributes.get("label-width").cloned();
            let lp = node.attributes.get("label-position").cloned();
            let inline = node.attributes.get("inline").cloned();
            let show_msg = node.attributes.get("show-message").cloned();
            let hide_ast = node.attributes.get("hide-required-asterisk").cloned();
            for item in &mut node.children {
                if item.tag != "FormItem" {
                    continue;
                }
                if let Some(v) = lw.clone() {
                    item.attributes.entry("label-width".to_string()).or_insert(v);
                }
                if let Some(v) = lp.clone() {
                    item.attributes.entry("label-position".to_string()).or_insert(v);
                }
                if let Some(v) = inline.clone() {
                    item.attributes.entry("inline".to_string()).or_insert(v);
                }
                if let Some(v) = show_msg.clone() {
                    item.attributes.entry("show-message".to_string()).or_insert(v);
                }
                if let Some(v) = hide_ast.clone() {
                    item.attributes.entry("hide-required-asterisk".to_string()).or_insert(v);
                }
            }
        }
        propagate_form_attrs(&mut node.children);
    }
}

/// 计算 Form 容器的直接子级（FormItem）布局。
/// Form 为纵向（或 inline 横向）容器，每个 FormItem 占一行；行内按 label-width
/// 与 label-position 划分出标签区与字段区，字段子组件经 locate_component 定位到
/// 标签右侧/下方的内容区。FormItem 组件自身负责渲染标签文本、必填星号与错误提示。
fn calculate_form_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let padding = context.parent_padding;
    let borders = get_borders(parent);
    let available_width = (context.parent_width - padding.0 - padding.2 - borders.0 - borders.2).max(0.0);
    let start_x = context.parent_x + padding.0 + borders.0;
    let start_y = context.parent_y + padding.1 + borders.1;

    let inline = matches!(parent.attributes.get("inline"), Some(AttrValue::Bool(true)));
    let gap = get_attr_as_float(parent, "space", 0.0).max(get_attr_as_float(parent, "gap", 0.0));

    let mut results = Vec::new();
    let mut cur_x = start_x;
    let mut cur_y = start_y;
    let mut max_row_height = 0.0f32;

    for child in &parent.children {
        if is_floating_component(&child.tag) {
            let fx = get_attr_as_float(child, "x", 0.0);
            let fy = get_attr_as_float(child, "y", 0.0);
            let fw = get_attr_as_float(child, "width", 200.0);
            let fh = get_attr_as_float(child, "height", 150.0);
            results.push(LayoutResult { id: child.id, name: child.tag.clone(), x: fx, y: fy, width: fw, height: fh, children: Vec::new() });
            continue;
        }

        // hidden 子项：推零尺寸空占位（保持 zip 对齐），不推进 cur_x/cur_y——整行不占位。
        if is_hidden_component(child) {
            results.push(LayoutResult { id: child.id, name: child.tag.clone(), x: 0.0, y: 0.0, width: 0.0, height: 0.0, children: Vec::new() });
            continue;
        }

        // 结构 tag（VisualState 等）零尺寸占位且不推进游标（口径同 hidden：最终建件前已被摘除，
        // 否则这里每件都会凭空多出一条 6/18px 的行间隔）。
        if is_layout_void_tag(&child.tag) {
            results.push(LayoutResult { id: child.id, name: child.tag.clone(), x: 0.0, y: 0.0, width: 0.0, height: 0.0, children: Vec::new() });
            continue;
        }

        if child.tag != "FormItem" {
            let ctx = LayoutContext {
                parent_x: cur_x,
                parent_y: cur_y,
                parent_width: available_width,
                parent_height: 0.0,
                parent_padding: (0.0, 0.0, 0.0, 0.0),
                slot_resolved: false,
                constraint_base_width: available_width,
                constraint_base_height: 0.0,
            };
            let r = locate_component(child, &ctx, results.len(), depth);
            let (rw, rh) = (r.width, r.height);
            max_row_height = max_row_height.max(rh);
            results.push(r);
            if inline {
                cur_x += rw + if gap > 0.0 { gap } else { 18.0 };
            } else {
                cur_y += rh + if gap > 0.0 { gap } else { 6.0 };
            }
            continue;
        }

        let lw = get_attr_as_float(child, "label-width", 80.0);
        let label_position = get_attr_as_string(child, "label-position").unwrap_or_else(|| "right".to_string());
        let field = child.children.iter().find(|c| !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag));

        let field_h = field.map(|f| get_dimension(f, "height", available_width, 34.0)).unwrap_or(34.0).max(28.0);
        let label_h = if label_position == "top" { 26.0 } else { 0.0 };
        let error_h = 20.0;
        let auto_row_h = get_attr_as_float(child, "height", 0.0);
        let row_h = if auto_row_h > 0.0 { auto_row_h } else { label_h + field_h + error_h + 6.0 };

        let row_w = if inline {
            let field_w = field.map(|f| get_dimension(f, "width", available_width, 220.0)).unwrap_or(220.0);
            let content_w = if label_position == "top" { field_w } else { lw + field_w };
            (content_w + 16.0).max(120.0)
        } else {
            available_width
        };

        let (fx, fy, fw, fh) = if label_position == "top" {
            (cur_x, cur_y + label_h, row_w, field_h)
        } else {
            (cur_x + lw, cur_y, (row_w - lw).max(0.0), field_h)
        };

        let mut child_results = Vec::new();
        if let Some(f) = field {
            let fctx = LayoutContext {
                parent_x: fx,
                parent_y: fy,
                parent_width: fw,
                parent_height: fh,
                parent_padding: get_padding(f),
                slot_resolved: false,
                constraint_base_width: available_width,
                constraint_base_height: fh,
            };
            child_results.push(locate_component(f, &fctx, 0, depth));
        }

        results.push(LayoutResult {
            id: child.id,
            name: child.tag.clone(),
            x: cur_x,
            y: cur_y,
            width: row_w,
            height: row_h,
            children: child_results,
        });

        max_row_height = max_row_height.max(row_h);
        if inline {
            cur_x += row_w + if gap > 0.0 { gap } else { 18.0 };
        } else {
            cur_y += row_h + if gap > 0.0 { gap } else { 6.0 };
        }
    }

    let actual_height = if inline { max_row_height } else { cur_y - start_y };
    (results, actual_height)
}

fn calculate_box_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let parent_padding = context.parent_padding;
    let available_width = context.parent_width - parent_padding.0 - parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - parent_padding.1 - parent_padding.3 - parent_borders.1 - parent_borders.3;
    
    // Container-level h-align/v-align act as the default alignment for all children.
    // Each child may override them with its own h-align/v-align (frame-style per-child
    // alignment), or with the `gravity`/`align` two-axis shorthand. Falling back to
    // top-left when neither is specified keeps the legacy placement bit-for-bit.
    let container_h_align = effective_h_align(parent, "left");
    let container_v_align = effective_v_align(parent, "top");
    
    let mut results = Vec::new();
    let mut max_child_height = 0.0f32;
    let mut _total_child_width = 0.0f32;
    
    let mut child_sizes: Vec<(f32, f32)> = Vec::new();
    for child in &parent.children {
        // 娴姩缁勪欢涓嶅弬涓庡昂瀵歌绠楋紝鍗犱綅淇濇寔绱㈠紩瀵归綈
        if is_floating_component(&child.tag) {
            child_sizes.push((0.0, 0.0));
            continue;
        }

        // hidden 组件不参与尺寸统计，占位保持索引对齐（与 floating 同构）
        if is_hidden_component(child) {
            child_sizes.push((0.0, 0.0));
            continue;
        }

        // 结构 tag 零尺寸占位（口径同 hidden：不参与尺寸统计，占位保持索引对齐）
        if is_layout_void_tag(&child.tag) {
            child_sizes.push((0.0, 0.0));
            continue;
        }

        let child_margins = get_margins(child);
        
        let child_width = get_dimension(child, "width", 
            available_width,
            available_height);
        let child_height = get_dimension(child, "height",
            available_width,
            available_height);
        // 通用尺寸约束：叠放族子件测量结果同样按 min/max 夹取。
        let (child_width, child_height) =
            clamp_to_size_constraints(child, child_width, child_height, available_width, available_height);
        
        child_sizes.push((child_width, child_height));
        _total_child_width += child_width + child_margins.0 + child_margins.2;
        max_child_height = max_child_height.max(child_height + child_margins.1 + child_margins.3);
    }
    
    let start_x = context.parent_x + parent_padding.0 + parent_borders.0;
    let start_y = context.parent_y + parent_padding.1 + parent_borders.1;
    
    for (i, child) in parent.children.iter().enumerate() {
        // 娴姩缁勪欢锛氫娇鐢ㄨ嚜韬?x/y 灞炴€т綔涓虹粷瀵瑰潗鏍?
        if is_floating_component(&child.tag) {
            // 浮层子组件委托 locate_component：统一走 position 九宫格 + 百分比宽高逻辑，
            // 否则在 VLayout/HLayout/Box 容器内会退化为 x/y=0（左上角）且忽略百分比尺寸
            results.push(locate_component(child, context, i, depth));
            continue;
        }

        // hidden 组件：推入零尺寸空占位布局（保持 zip 对齐），不参与流式摆放。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }

        // 结构 tag：推入零尺寸空占位布局（保持 zip 对齐），不参与叠放（同 hidden 口径）。
        if is_layout_void_tag(&child.tag) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }

        let (child_width, child_height) = child_sizes[i];
        let child_margins = get_margins(child);
        
        // Child's own h-align/v-align overrides the container default; the `gravity`/`align`
        // shorthand sits between the two (see [`effective_h_align`]'s three-tier fallback).
        let h_align = effective_h_align(child, &container_h_align);
        let v_align = effective_v_align(child, &container_v_align);
        
        let x = match h_align.to_lowercase().as_str() {
            "center" => start_x + (available_width - child_width - child_margins.0 - child_margins.2) / 2.0 + child_margins.0,
            "right" => start_x + available_width - child_width - child_margins.2,
            _ => start_x + child_margins.0,
        };
        
        let y = match v_align.to_lowercase().as_str() {
            "center" => start_y + (available_height - child_height - child_margins.1 - child_margins.3) / 2.0 + child_margins.1,
            "bottom" => start_y + available_height - child_height - child_margins.3,
            _ => start_y + child_margins.1,
        };
        
        let child_context = LayoutContext {
            parent_x: x,
            parent_y: y,
            parent_width: child_width,
            parent_height: child_height,
            parent_padding: get_padding(child),
            // 叠放主体的槽位同样已在上面 `child_sizes` 里按本件声明解过一次
            // （GridLayout 的 `box_w` / Form 的字段区 / PathLayout 的步长都不是「本件声明的解」，
            // 故它们保持 false）——见 。
            slot_resolved: true,
            constraint_base_width: available_width,
            constraint_base_height: available_height,
        };
        
        let child_result = locate_component(child, &child_context, i, depth);
        results.push(child_result);
    }
    
    (results, max_child_height)
}

// GridLayout: arrange non-floating children into an equal-cell grid.
// Container attributes:
//   columns / cols : number of columns (default: derived from rows, or 1 row of all children)
//   rows           : number of rows (optional; authoritative when given)
//   space / gap / spacing : gap between cells
//   column-width / col-width : fixed cell width (optional)
//   row-height              : fixed cell height (optional)
// auto-fit + min-cell-width : responsive column count, overrides columns ()
// flow                    : row (default) | column —— placement direction ()
// Child attributes:
// col-span / row-span     : cell merge ()
// h-align / v-align / gravity : alignment inside the cell ()
fn calculate_grid_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let parent_padding = context.parent_padding;
    let available_width = context.parent_width - parent_padding.0 - parent_padding.2 - parent_borders.0 - parent_borders.2;
    let available_height = context.parent_height - parent_padding.1 - parent_padding.3 - parent_borders.1 - parent_borders.3;

    let start_x = context.parent_x + parent_padding.0 + parent_borders.0;
    let start_y = context.parent_y + parent_padding.1 + parent_borders.1;

    let space = get_attr_as_float(parent, "space", 0.0)
        .max(get_attr_as_float(parent, "gap", 0.0))
        .max(get_attr_as_float(parent, "spacing", 0.0));

    // Collect grid cells (non-floating children participate in the grid flow).
    // Repeater 锚点只借下标不占格（展开项是它的兄弟、各自另占一格），hidden 同理，详见
    // [`is_repeater_anchor_component`]。漏掉前者会让整行右移一格、末项掉次行、行数多算把格高腰斩。
    // 结构 tag（VisualState 等）不建件、不占格：摘除口径同 `collect_state_declarations`，
    // 否则它们在网格里白占一格、把真实件挤去次行，与最终建件口径完全不符。
    let cells: Vec<&Component> = parent.children.iter()
        .filter(|c| {
            !is_floating_component(&c.tag)
                && !is_hidden_component(c)
                && !is_repeater_anchor_component(c)
                && !is_layout_void_tag(&c.tag)
        })
        .collect();
    let cell_count = cells.len();

    let columns = get_attr_as_float(parent, "columns", 0.0)
        .max(get_attr_as_float(parent, "cols", 0.0)) as usize;
    let rows_attr = get_attr_as_float(parent, "rows", 0.0) as usize;

    // `auto-fit` + `min-cell-width`：列数由可用宽度反推，优先级高于 `columns`。
    // n 列 + (n-1) 条缝要塞得进可用宽 ⇒ n ≤ (available + space) / (min + space)。
    // 三条退化路径都必须保证 cols ≥ 1，下面 cell_width 拿 cols 当除数：
    //   · 写了 auto-fit 却没给（或给 0）min-cell-width ⇒ 没有可 fit 的基准，视同未声明；
    //   · 容器宽未定（≤0）⇒ 单列；
    //   · 负 space 把分母吃平 ⇒ 单列。
    let auto_fit = get_bool_attr(parent, "auto-fit").unwrap_or(false);
    let min_cell_width = get_attr_as_float(parent, "min-cell-width", 0.0);
    let auto_fit_on = auto_fit && min_cell_width > 0.0 && min_cell_width + space > 0.0;

    let mut cols = if auto_fit_on {
        if available_width > 0.0 {
            ((available_width + space) / (min_cell_width + space)).floor().max(1.0) as usize
        } else {
            1
        }
    } else if columns > 0 {
        columns
    } else if rows_attr > 0 {
        if rows_attr >= cell_count { cell_count.max(1) } else { cell_count.div_ceil(rows_attr) }
    } else {
        cell_count.max(1)
    };
    if auto_fit_on {
        // auto-fit 下多出来的空轨道只会把每格挤瘦，塌缩到内容数（等价 CSS auto-fit 塌缩空轨）。
        cols = cols.min(cell_count.max(1));
    }
    // 超声明的空轨道照旧留白（等分基准仍是 cols），但占位模拟只需建「实际用得上」的列：
    // 每件至少占一格，起始列号不可能超过件数。这一步同时把 first-fit 的扫描宽度与占用表
    // 行宽夹到内容数量级，`columns: 1e6` 这类离谱声明既不会撑爆位图也不会亿次空扫。
    let sim_cols = cols.min(cell_count.max(1));

    // `flow`：只切换**候选位置的扫描顺序**，不改行列推导（列优先要有一个确定的
    // 泳道高度，取既有 rows 推导值；显式 `rows` 仍是硬规定）。未识别值退化为缺省 row。
    let flow = get_attr_as_string(parent, "flow").unwrap_or_default().to_lowercase();
    let column_flow = flow == "column";
    let lane_rows = if rows_attr > 0 { rows_attr } else { cell_count.div_ceil(cols) };

    // —— 占位模拟（纯逻辑，与像素无关）——
    // 先解出每件落在第几行第几列、跨几格，再算行高：行数依赖占位结果、而 cell_height 又依赖
    // 行数，只有在逻辑层先跑一遍才解得开这个环。span 全为 1 且 row-major 时，密集 first-fit
    // 精确退化为既有的 `idx / cols` ⇒ 由基线测试逐位钉住零回归。
    let mut occupancy: Vec<Vec<bool>> = Vec::new();
    let mut placements: Vec<(usize, usize, usize, usize)> = Vec::with_capacity(cell_count);
    for cell in &cells {
        // 跨格夹到 `[1, 轨道数]`：`col-span: 99` 在 3 列网格上就是「占满整行」，
        // 负数/NaN 落到下界 1，绝不出现 0 格件（那会让它谁都不占、后续全错位）。
        let sc = (get_attr_as_float(cell, "col-span", 1.0).max(1.0) as usize).clamp(1, sim_cols);
        let sr = (get_attr_as_float(cell, "row-span", 1.0).max(1.0) as usize).clamp(1, cell_count.max(1));

        // 候选行上界分两档：
        //   · 列优先先按**泳道高** `lane_rows` 扫（一列自上而下装满才进下一列），泳道内全占满
        //     才放宽到已有行之后——所以第二档永远留作兜底，不会把「泳道还空着就窜到下一列」
        //     这种错序当成合法解（本轮首版正是踩在这里：上界取了占用表已分配的行数，结果
        //     column 与 row 输出逐位相同，`flow` 等于没写）；
        //   · 行优先不设上界，占用表按需长行。
        // 上界统一再夹一道 `cell_count`：每件至少占一格，任何一列的「第一个空位」行号必然
        // ≤ 已放件数，故 `rows: 1e9` 这类离谱声明不会把扫描拉成十亿次空转。
        let row_cap = lane_rows.min(cell_count.max(1));
        let limits: [usize; 2] = if column_flow {
            [row_cap.max(sr), occupancy.len().max(row_cap) + sr]
        } else {
            [occupancy.len() + sr, 0]
        };
        let mut placed = None;
        for &limit in &limits {
            if limit == 0 {
                break;
            }
            if let Some(p) = grid_first_fit(&occupancy, sc, sr, sim_cols, column_flow, limit) {
                placed = Some(p);
                break;
            }
        }
        // 两档都扫空是不可能的（兜底档的最后一行整行空闲且 sc ≤ sim_cols），仍留一条自然落点
        // 兜底：宁可往后排一行，也绝不让某件凭空消失或在这里 panic。
        let (r, c) = placed.unwrap_or((occupancy.len(), 0));

        // 占用表**只长不缩**：`Vec::resize_with` 在新长度更小时会把尾部截掉，而落位顺序与
        // 行号无关（列优先下第 2 件常落在比第 1 件更靠前的行），直接 resize 会连带删掉
        // 已登记的高行号占位，表现为后到的件把别人占过的格子又占一遍。
        if let Some(extra) = (r + sr).checked_sub(occupancy.len())
            && extra > 0 {
                occupancy.resize_with(occupancy.len() + extra.max(1), || vec![false; sim_cols]);
            }
        for row in occupancy.iter_mut().skip(r).take(sr) {
            for cell in row.iter_mut().skip(c).take(sc) {
                *cell = true;
            }
        }
        placements.push((r, c, sc, sr));
    }

    let rows_used = placements.iter().map(|p| p.0 + p.3).max().unwrap_or(0);
    // 显式 `rows` 仍是硬规定（既有页面零回归，装不下即照旧溢出）；未声明时取占位模拟实际
    // 用掉的行数，并与既有的 ceil(count/cols) 取大 —— span 全为 1 时两者逐位相等。
    let rows = if rows_attr > 0 {
        rows_attr
    } else {
        rows_used.max(cell_count.div_ceil(cols))
    };

    let col_w = get_attr_as_float(parent, "column-width", 0.0)
        .max(get_attr_as_float(parent, "col-width", 0.0));
    let row_h = get_attr_as_float(parent, "row-height", 0.0);

    let cell_width = if col_w > 0.0 {
        col_w
    } else if cols > 0 {
        ((available_width - space * (cols.saturating_sub(1)) as f32) / cols as f32).max(0.0)
    } else {
        0.0
    };
    let cell_height = if row_h > 0.0 {
        row_h
    } else if rows > 0 {
        ((available_height - space * (rows.saturating_sub(1)) as f32) / rows as f32).max(0.0)
    } else {
        0.0
    };

    // 单元格内对齐：容器声明作整格缺省、子件覆盖，走与 BoxLayout **同一个回落出口**
    // （`effective_h_align`/`effective_v_align`，不另造词表）。未声明即 left/top ⇒ 位移恒 0。
    let container_h_align = effective_h_align(parent, "left");
    let container_v_align = effective_v_align(parent, "top");

    let mut results = Vec::with_capacity(parent.children.len());
    let mut grid_index = 0usize;
    let mut pending = placements.into_iter();

    for child in &parent.children {
        // Floating component: delegate to locate_component (position + percent size).
        if is_floating_component(&child.tag) {
            results.push(locate_component(child, context, 0, depth));
            continue;
        }

        // hidden 组件：推入零尺寸空占位（保持 zip 对齐），不占用网格单元 grid_index 不增。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, 0, depth));
            continue;
        }

        // Repeater 锚点：同样不占网格单元（模板母版本就不布局），但**照样产出一条布局**让工厂把它
        // 建成 widget——展开数据要靠这个实例推给它，缺实例就等于整块网格不出行。
        if is_repeater_anchor_component(child) {
            results.push(locate_component(child, context, 0, depth));
            continue;
        }

        // 取出预放结果；`cells` 与本循环用的是同一组过滤谓词（浮层 / hidden / Repeater 锚点），故序号必然一一对应。
        let (r, c, sc, sr) = pending.next().unwrap_or((0, 0, 1, 1));
        let x = start_x + c as f32 * (cell_width + space);
        let y = start_y + r as f32 * (cell_height + space);
        // 跨格后的格子 = sc 列宽 + 其间 sc-1 条缝（判据 4 的口径，行向同理）。
        let box_w = cell_width * sc as f32 + space * sc.saturating_sub(1) as f32;
        let box_h = cell_height * sr as f32 + space * sr.saturating_sub(1) as f32;

        let child_context = LayoutContext {
            parent_x: x,
            parent_y: y,
            parent_width: box_w,
            parent_height: box_h,
            parent_padding: get_padding(child),
            slot_resolved: false,
            constraint_base_width: box_w,
            constraint_base_height: box_h,
        };

        let mut child_result = locate_component(child, &child_context, grid_index, depth);

        // 对齐量在 **locate 之后**以平移补齐（与  justify-content 同一手法）：先按既有的
        // 「左上角落位」算完子件及其整棵子树，再把剩余量补成位移。于是
        //   · 未声明对齐 ⇒ dx ≡ dy ≡ 0；
        //   · `match_parent` 子件 ⇒ free ≡ 0（下面三个减法刻意与 `calculate_position_and_size`
        //     同序，连浮点尾数都不产生）；
        // 既有页面的落位不变是**结构性保证**，不是测试碰巧。
        let pad = child_context.parent_padding;
        let margins = get_margins(child);
        let free_w = (((box_w - pad.0 - pad.2) - margins.0 - margins.2) - child_result.width).max(0.0);
        let free_h = (((box_h - pad.1 - pad.3) - margins.1 - margins.3) - child_result.height).max(0.0);
        let dx = h_align_shift(&effective_h_align(child, &container_h_align), free_w);
        let dy = v_align_shift(&effective_v_align(child, &container_v_align), free_h);
        if dx != 0.0 || dy != 0.0 {
            translate_result(&mut child_result, dx, dy);
        }

        // 负值 margin-left / margin-top：通用 `get_margins` 会把负 margin 夹到 0（其它布局
        // 的常规口径不变），网格子件借负 margin 做「悬浮上浮 2px」这类微位移时，在此单独
        // 平移整棵子树。正值仍由 `locate_component` 内 `get_margins` 处理，避免双重位移。
        let shift_x = get_attr_as_float(child, "margin-left", 0.0).min(0.0);
        let shift_y = get_attr_as_float(child, "margin-top", 0.0).min(0.0);
        if shift_x != 0.0 || shift_y != 0.0 {
            translate_result(&mut child_result, shift_x, shift_y);
        }

        results.push(child_result);
        grid_index += 1;
    }

    let total_height = if rows > 0 {
        rows as f32 * cell_height + space * (rows.saturating_sub(1)) as f32
    } else {
        0.0
    };
    (results, total_height)
}

///  网格占位模拟的可放性判定：自 `(r, c)` 起的 `sc × sr` 矩形是否既落在轨道内、
/// 又还没被前面的件占掉。占用表只登记**已用行**，行号超出表尾即视作空闲行（调用方随后
/// `resize_with` 补齐），这样扫描上界就不必与表的物理行数绑死。纯逻辑，不涉及任何像素。
fn grid_cell_free(occ: &[Vec<bool>], r: usize, c: usize, sc: usize, sr: usize, cols: usize) -> bool {
    c + sc <= cols
        && (r..r + sr).all(|rr| rr >= occ.len() || (c..c + sc).all(|cc| !occ[rr][cc]))
}

///  密集 first-fit：按 `column_flow` 决定的候选扫描序（行优先＝先行后列、列优先＝先列后行），
/// 在 `row_limit` 行 × `cols` 列的窗口里返回第一个能放下 `sc × sr` 的左上角；找不到返回 `None`，
/// 由调用方放宽行上界重试。空洞会被后续件回填（密集排布），与 CSS Grid 的 `dense` 同口径。
fn grid_first_fit(
    occ: &[Vec<bool>],
    sc: usize,
    sr: usize,
    cols: usize,
    column_flow: bool,
    row_limit: usize,
) -> Option<(usize, usize)> {
    if column_flow {
        for c in 0..cols {
            for r in 0..row_limit {
                if grid_cell_free(occ, r, c, sc, sr, cols) {
                    return Some((r, c));
                }
            }
        }
    } else {
        for r in 0..row_limit {
            for c in 0..cols {
                if grid_cell_free(occ, r, c, sc, sr, cols) {
                    return Some((r, c));
                }
            }
        }
    }
    None
}

/// GridView 真实件档的子件摆放：只认注入节点上的 `grid-cell` 字面量（见 [`GRID_CELL_MARKER`]）。
///
/// **为什么不在这里算行列**：`第 i 格在哪` 同时取决于列数（可能由 `min-cell-width` 反推）、单元宽
/// （可能按列均分）、行步进（可能取委托模板自报高度）与滚动偏移，四者的唯一权威算式是
/// `huiyu-gui-core::GridView::cell_rect`。布局层重抄一份就会在任何一个属性上分叉（全仓禁止的
/// 「第四份会分叉的实现」），症状是「卡片背景与卡片内容错开一格」。故由工厂烘成字面量、这里当
/// 哑放位器读——与 [`calculate_list_layout`] 只在 List 内摆模板母版的分量相当，不含任何网格算式。
///
/// 逐子件 1:1 产出（含模板母版），以保证工厂两条递归的 `zip` 对齐不破。
fn calculate_grid_view_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let mut results = Vec::with_capacity(parent.children.len());
    for child in &parent.children {
        let Some((cx, cy, cw, ch)) = cell_marker_of(child) else {
            // 委托模板母版（或被外部改坏、丢了 marker 的节点）：零尺寸空占位。
            // 不布局、不建件，只为保住与 `parent.children` 的逐位对齐（同 hidden 件的占位口径）。
            results.push(LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
                children: Vec::new(),
            });
            continue;
        };
        // 单元矩形说了算：直接把 marker 当作本节点的落位，再以其为容器摆内部子件。
        // 刻意不走 `locate_component`——那条路会用节点自身的 width/height 声明重算尺寸，
        // 于是「模板里写了 height: 120px 而单元只有 110px」时两者各画一半（错位）。
        let cell_context = LayoutContext {
            parent_x: cx,
            parent_y: cy,
            parent_width: cw,
            parent_height: ch,
            parent_padding: get_padding(child),
            slot_resolved: false,
            constraint_base_width: cw,
            constraint_base_height: ch,
        };
        let (kids, _) = calculate_children_layout(child, &cell_context, depth + 1);
        results.push(LayoutResult {
            id: child.id,
            name: child.tag.clone(),
            x: cx,
            y: cy,
            width: cw,
            height: ch,
            children: kids,
        });
    }
    (results, context.parent_height)
}

fn calculate_list_layout(parent: &Component, context: &LayoutContext, _depth: usize) -> (Vec<LayoutResult>, f32) {
    let mut results = Vec::new();

    for child in &parent.children {
        if child.tag == "ListItemLayout" {
            let child_result = LayoutResult {
                id: child.id,
                name: child.tag.clone(),
                x: context.parent_x,
                y: context.parent_y,
                width: context.parent_width,
                height: context.parent_height,
                children: Vec::new(),
            };
            results.push(child_result);
        }
    }

    (results, context.parent_height)
}

fn get_attr_as_string(component: &Component, key: &str) -> Option<String> {
    // 词法层取值口径统一走 AttrValue::keyword（与 core 的 get_attr_string 同源）。
    component.attributes.get(key).and_then(|v| v.keyword())
}

///  布局计算：子件沿路径均匀/间距分布。
fn calculate_path_layout(parent: &Component, context: &LayoutContext, depth: usize) -> (Vec<LayoutResult>, f32) {
    let parent_borders = get_borders(parent);
    let padding = get_padding(parent);
    let avail_w = (context.parent_width - padding.0 - padding.2 - parent_borders.0 - parent_borders.2).max(0.0);
    let avail_h = (context.parent_height - padding.1 - padding.3 - parent_borders.1 - parent_borders.3).max(0.0);
    let start_x = context.parent_x + padding.0 + parent_borders.0;
    let start_y = context.parent_y + padding.1 + parent_borders.1;

    // 解析路径属性（当前布局层用均匀线性近似分布，真正弧长参数化在 core 渲染侧完成）
    let _path_str = match parent.attributes.get("path") {
        Some(AttrValue::String(s)) => s.clone(),
        _ => "M 0,0 L 100,0".to_string(),
    };
    // 简化版路径解析（此处不依赖 core crate，用纯 ui crate 类型实现基本直线分布）
    // 实际的路径解析在 create_widget 中完成，布局层只需均匀分配子件位置
    let n = parent.children.iter().filter(|c| !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag)).count();
    if n == 0 {
        return (Vec::new(), 0.0);
    }

    // 偏移量
    let offset = get_attr_as_float(parent, "offset", 0.0);

    let mut results = Vec::new();
    for (i, child) in parent.children.iter().enumerate() {
        if is_floating_component(&child.tag) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        // hidden 组件：推入零尺寸空占位（保持 zip 对齐），不参与路径分布。
        if is_hidden_component(child) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        // 结构 tag：同样零尺寸占位、不参与路径分布（n 计数已剔除，此处保持 zip 对齐）。
        if is_layout_void_tag(&child.tag) {
            results.push(locate_component(child, context, i, depth));
            continue;
        }
        // 均匀分布：第 i 个子件在路径比例 (i + offset) / n 处
        let frac = if n > 1 {
            (i as f32 + offset) / (n as f32 - 1.0)
        } else {
            0.5
        };
        // 映射到容器内部坐标
        let cx = start_x + (avail_w * frac).clamp(0.0, avail_w);
        let cy = start_y;

        let child_w = get_attr_as_float(child, "width", 40.0);
        let child_h = get_attr_as_float(child, "height", 40.0);

        let child_ctx = LayoutContext {
            parent_x: cx - child_w / 2.0,
            parent_y: cy - child_h / 2.0,
            parent_width: child_w,
            parent_height: child_h,
            parent_padding: (0.0, 0.0, 0.0, 0.0),
            slot_resolved: false,
            constraint_base_width: avail_w,
            constraint_base_height: avail_h,
        };
        let r = locate_component(child, &child_ctx, results.len(), depth);
        results.push(r);
    }
    (results, avail_h)
}

/// 该尺寸属性是否以**百分比**声明（`width: 50%` ⇒ `AttrValue::Number(50.0, Some("%"))`）。
///
/// 只用于 [`calculate_position_and_size`] 判断「父级下发的槽位是否已含本件的 `%` 换算」，
/// 其它形态（像素、weight、match_parent、wrap_content、绑定）一律返回 `false` ⇒ 走旧算式。
fn is_percent_declared(component: &Component, attr_name: &str) -> bool {
    matches!(
        component.attributes.get(attr_name),
        Some(AttrValue::Number(_, unit)) if unit.as_deref() == Some("%")
    )
}

fn calculate_position_and_size(component: &Component, context: &LayoutContext) -> (f32, f32, f32, f32) {
    let padding = context.parent_padding;
    let margins = get_margins(component);
    
    let available_width = context.parent_width - padding.0 - padding.2;
    let available_height = context.parent_height - padding.1 - padding.3;
    
    let x = context.parent_x + padding.0 + margins.0;
    let y = context.parent_y + padding.1 + margins.1;
    
    // 百分比只求解一次。
    //
    // 父级摆放循环已经按本件的 DSL 声明把 `%` 换成槽位像素，并经由
    // `LayoutContext::slot_resolved = true` 告知「`parent_*` 就是本件应占的尺寸」。此时若再走
    // `get_dimension` → `resolve_number_px(v, "%", 槽位)`，就是把同一个百分数乘第二遍：
    // 父宽 800 里的 `width: 50%` 先解成槽位 400，再解成 400×50% = 200 —— 控件按 1/4 父宽自绘，
    // 而父级给它的排布位是 1/2 父宽，右侧凭空空出半栏（业务侧只能改写死像素绕过）。
    //
    // 直接取槽位即可与**像素声明**同构：`px` 走 `get_dimension` 时也是「取声明字面值、不看
    // available」，槽位与最终尺寸天然相等。故本分支只让 `%` 追上 `px` 的单次换算语义。
    // 未被置真的入口（root/Window/Form/Grid/Path/List 等）保持逐位不变。
    let width = if context.slot_resolved && is_percent_declared(component, "width") {
        context.parent_width
    } else {
        get_dimension(component, "width", available_width - margins.0 - margins.2, available_height)
    };
    let height = if context.slot_resolved && is_percent_declared(component, "height") {
        context.parent_height
    } else {
        get_dimension(component, "height", available_width, available_height - margins.1 - margins.3)
    };
    // 通用尺寸约束（min/max）：非浮层组件在测量/分配出口统一夹取，覆盖显式 px / 百分比 /
    // wrap_content / match_parent / weight（weight 的槽位已由调用方求出并放入 slot）。
    //
    // 百分比约束一律按 `constraint_base_*`（父容器内容区）换算：`slot_resolved` 入口的
    // `available_width` 是本件槽位而非容器内容区，用它会解错基准（见字段文档）。
    let (width, height) = clamp_to_size_constraints(
        component,
        width,
        height,
        context.constraint_base_width,
        context.constraint_base_height,
    );
    
    (x, y, width, height)
}

fn get_dimension(component: &Component, attr_name: &str, available_width: f32, available_height: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            // 支持百分比：width% 依父可用宽、height% 依父可用高换算（见 resolve_number_px）
            let available = if attr_name == "width" { available_width } else { available_height };
            resolve_number_px(*value, unit.as_deref(), available)
        }
        Some(AttrValue::Weight(_)) => {
            if attr_name == "width" {
                available_width
            } else {
                available_height
            }
        }
        Some(AttrValue::MatchParent) => {
            if attr_name == "width" {
                available_width
            } else {
                available_height
            }
        }
        Some(AttrValue::WrapContent) => {
            // 计算高度时传递 available_width（多行 Label 行数估算）；available_height 供
            // 纵向流子件的 `flex-wrap` 列数展开。
            calculate_content_size_with_context(component, attr_name, available_width, available_height)
        }
        _ => {
            // 计算高度时传递 available_width（多行 Label 行数估算）；available_height 供
            // 纵向流子件的 `flex-wrap` 列数展开。
            calculate_content_size_with_context(component, attr_name, available_width, available_height)
        }
    }
}

/// 灏?CSS 椋庢牸鐨勭洅瀛愮畝鍐欏€硷紙1~4 涓級灞曞紑涓哄洓杈?(left, top, right, bottom)銆?
/// 浠呭綋灞炴€т负 AttrValue::Values 涓斿叏閮ㄥ厓绱犻兘鏄暟瀛楁椂鐢熸晥锛屽惁鍒欒繑鍥?None銆?
/// 鍊间釜鏁伴伒寰?CSS 绾﹀畾锛?
/// - 1 鍊?鈫?鍥涜竟鐩稿悓
/// - 2 鍊?鈫?[鍨傜洿(涓?涓?, 姘村钩(宸?鍙?]
/// - 3 鍊?鈫?[涓? 宸?鍙? 涓媇
/// - 4 鍊?鈫?[涓? 鍙? 涓? 宸
fn expand_box_shorthand(attr: &AttrValue) -> Option<(f32, f32, f32, f32)> {
    let vs = match attr {
        AttrValue::Values(vs) => vs,
        _ => return None,
    };
    if vs.is_empty() || vs.len() > 4 {
        return None;
    }
    let mut nums: Vec<f32> = Vec::with_capacity(vs.len());
    for v in vs {
        match v {
            AttrValue::Number(n, u) => nums.push(convert_to_px(*n, u.as_deref())),
            _ => return None, // 鍚潪鏁板瓧鍊硷紝涓嶅綋浣滅洅瀛愮畝鍐?
        }
    }
    let (top, right, bottom, left) = match nums.len() {
        1 => (nums[0], nums[0], nums[0], nums[0]),
        2 => (nums[0], nums[1], nums[0], nums[1]),
        3 => (nums[0], nums[1], nums[2], nums[1]),
        4 => (nums[0], nums[1], nums[2], nums[3]),
        _ => unreachable!(),
    };
    Some((left, top, right, bottom))
}

/// 读取组件四边内边距 `(left, top, right, bottom)`：`padding-left/top/right/bottom`
/// 优先，全 0 时回落 CSS 风格 `padding` 简写（1~4 个值）。
///
/// `pub` 供 `huiyu-gui-core` 中自绘容器（List/Tree/Table/Tab/ScrollView/Dialog/
/// Drawer/FloatLayout/Splitter）复用——这些容器不走本文件的主布局流程，但必须与
/// 顶层容器对同一份 .ui 声明出同样的内缩，否则页面上的 `padding-*` 在模板内会静默失效。
pub fn get_padding(component: &Component) -> (f32, f32, f32, f32) {
    let padding_left = get_attr_as_float(component, "padding-left", 0.0)
        .max(get_attr_as_float(component, "padding_left", 0.0));
    let padding_top = get_attr_as_float(component, "padding-top", 0.0)
        .max(get_attr_as_float(component, "padding_top", 0.0));
    let padding_right = get_attr_as_float(component, "padding-right", 0.0)
        .max(get_attr_as_float(component, "padding_right", 0.0));
    let padding_bottom = get_attr_as_float(component, "padding-bottom", 0.0)
        .max(get_attr_as_float(component, "padding_bottom", 0.0));
    
    if padding_left == 0.0 && padding_top == 0.0 && padding_right == 0.0 && padding_bottom == 0.0 {
        // 绠€鍐欏舰寮忥細鏀寔 CSS 椋庢牸鐨?1~4 涓€硷紙濡?padding: 10px 20px锛?
        if let Some(v) = component.attributes.get("padding")
            && let Some(box4) = expand_box_shorthand(v) {
                return box4;
            }
        let padding = get_attr_as_float(component, "padding", 0.0);
        if padding > 0.0 {
            return (padding, padding, padding, padding);
        }
    }
    
    (padding_left, padding_top, padding_right, padding_bottom)
}

fn get_margins(component: &Component) -> (f32, f32, f32, f32) {
    let margin_left = get_attr_as_float(component, "margin-left", 0.0)
        .max(get_attr_as_float(component, "margin_left", 0.0));
    let margin_top = get_attr_as_float(component, "margin-top", 0.0)
        .max(get_attr_as_float(component, "margin_top", 0.0));
    let margin_right = get_attr_as_float(component, "margin-right", 0.0)
        .max(get_attr_as_float(component, "margin_right", 0.0));
    let margin_bottom = get_attr_as_float(component, "margin-bottom", 0.0)
        .max(get_attr_as_float(component, "margin_bottom", 0.0));
    
    if margin_left == 0.0 && margin_top == 0.0 && margin_right == 0.0 && margin_bottom == 0.0 {
        // 绠€鍐欏舰寮忥細鏀寔 CSS 椋庢牸鐨?1~4 涓€硷紙濡?margin: 10px 20px锛?
        if let Some(v) = component.attributes.get("margin")
            && let Some(box4) = expand_box_shorthand(v) {
                return box4;
            }
        let margin = get_attr_as_float(component, "margin", 0.0);
        if margin > 0.0 {
            return (margin, margin, margin, margin);
        }
    }
    
    (margin_left, margin_top, margin_right, margin_bottom)
}

fn get_attr_as_float(component: &Component, attr_name: &str, default: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            convert_to_px(*value, unit.as_deref())
        }
        _ => default,
    }
}

/// 浮层组件尺寸解析：支持百分比（`width: 50%` → parent_size * 0.5）与普通像素值。
fn get_floating_dimension(component: &Component, attr_name: &str, default: f32, parent_size: f32) -> f32 {
    match component.attributes.get(attr_name) {
        Some(AttrValue::Number(value, unit)) => {
            resolve_number_px(*value, unit.as_deref(), parent_size)
        }
        _ => default,
    }
}

/// 从浮层组件中提取 position 属性字符串（标识符在 parser 中被存为 AttrValue::String）。
fn get_position_str(component: &Component) -> Option<String> {
    match component.attributes.get("position") {
        Some(AttrValue::String(s)) => Some(s.to_lowercase().replace('_', "-")),
        _ => None,
    }
}

/// `position` 的「自定义坐标」哨兵取值。
///
/// 命中即**完全不走九宫格**，落位改读 DSL 的 `x/y`（未写则 0）——保留「精确摆放」能力。
/// 与「未写 position 但写了 x/y」的隐式 custom 等价，只是把它显式化，便于业务把
/// 「这个框我就是要摆在某处」写在纸面上（`custom` 档）。
fn is_custom_position(pos: &str) -> bool {
    matches!(pos, "custom" | "manual")
}

/// 浮层 `offset-x` / `offset-y` 微调（口径同 Badge 的同名属性）。
///
/// 只平移原点、不改尺寸，在九宫格/默认居中算出坐标**之后**叠加。未声明 ⇒ `(0, 0)` ⇒
/// 逐像素等于改造前（零回归护栏）。
fn floating_offset(component: &Component) -> (f32, f32) {
    (
        get_attr_as_float(component, "offset-x", 0.0),
        get_attr_as_float(component, "offset-y", 0.0),
    )
}

/// 非法 `position` 取值的去重告警表（同一取值只报一次，避免每帧/每重建刷屏）。
/// 键只取 DSL 字面量，不含 `Component::id`（解析期计数器每次重解都变 ⇒ 表会无界增长），
/// 口径同 [`warn_wrap_pool_once`]。
static FLOAT_POSITION_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 未识别的浮层 `position` 取值告警一次并回落居中（回落行为与改造前逐字一致，只多一条诊断）。
fn warn_floating_position_once(pos: &str) {
    let need_warn = FLOAT_POSITION_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(pos.to_string());
    if need_warn {
        warn!(
            "浮层 position 取值 '{pos}' 无法识别，已按 center 回落。\
             合法取值：center / top / bottom / left / right / custom，\
             以及九宫格组合 top-left / top-center / top-right / center-left / center-right / \
             bottom-left / bottom-center / bottom-right（大小写与下划线不敏感）"
        );
    }
}

/// 根据 position 九宫格关键词 + 组件尺寸 + 父（窗口）上下文，计算 x/y 坐标。
/// 支持值：center / top-left / top-center / top-right / center-left / center-right
/// / bottom-left / bottom-center / bottom-right
/// 追加**单轴词** top / bottom / left / right：等价于「该轴贴边 +
/// 另一轴居中」，与组合词共用同一份分数算式，不另立第二套定位实现。
/// 未识别值告警一次后退化为 center。
fn compute_floating_pos(pos: &str, w: f32, h: f32, ctx: &LayoutContext) -> (f32, f32) {
    let pw = ctx.parent_width;
    let ph = ctx.parent_height;

    let (x_frac, y_frac) = match pos {
        "center"        => (0.5, 0.5),
        "top" | "top-center"    => (0.5, 0.0),
        "bottom" | "bottom-center" => (0.5, 1.0),
        "left" | "center-left"  => (0.0, 0.5),
        "right" | "center-right" => (1.0, 0.5),
        "top-left"      => (0.0, 0.0),
        "top-right"     => (1.0, 0.0),
        "bottom-left"   => (0.0, 1.0),
        "bottom-right"  => (1.0, 1.0),
        _               => {
            warn_floating_position_once(pos);
            (0.5, 0.5) // 未识别默认居中
        }
    };

    let x = x_frac * (pw - w);
    let y = y_frac * (ph - h);
    (x.max(0.0), y.max(0.0))
}

/// Drawer 边缘定位：解析 `placement` 属性（left / right / top / bottom，缺省 right），
/// 面板沿贴边轴占满窗口：左/右抽屉全高，宽由 `width` 属性决定（百分比按窗宽换算，缺省 30%）；
/// 上/下抽屉全宽，高由 `height` 属性决定（百分比按窗高换算，缺省 30%）。
fn locate_drawer(component: &Component, ctx: &LayoutContext) -> LayoutResult {
    let placement = match component.attributes.get("placement") {
        Some(AttrValue::String(s)) => s.to_lowercase().replace('_', "-"),
        _ => "right".to_string(),
    };
    let pw = ctx.parent_width;
    let ph = ctx.parent_height;
    let (fw, fh, fx, fy) = match placement.as_str() {
        "left" => {
            let w = get_floating_dimension(component, "width", pw * 0.3, pw).max(1.0);
            (w, ph, 0.0, 0.0)
        }
        "top" => {
            let h = get_floating_dimension(component, "height", ph * 0.3, ph).max(1.0);
            (pw, h, 0.0, 0.0)
        }
        "bottom" => {
            let h = get_floating_dimension(component, "height", ph * 0.3, ph).max(1.0);
            (pw, h, 0.0, (ph - h).max(0.0))
        }
        // right（缺省）：贴右缘，全高
        _ => {
            let w = get_floating_dimension(component, "width", pw * 0.3, pw).max(1.0);
            (w, ph, (pw - w).max(0.0), 0.0)
        }
    };
    LayoutResult {
        id: component.id,
        name: component.tag.clone(),
        x: fx,
        y: fy,
        width: fw,
        height: fh,
        children: Vec::new(),
    }
}

fn get_borders(component: &Component) -> (f32, f32, f32, f32) {
    let border_left = get_attr_as_float(component, "border-left", 0.0)
        .max(get_attr_as_float(component, "border_left", 0.0));
    let border_top = get_attr_as_float(component, "border-top", 0.0)
        .max(get_attr_as_float(component, "border_top", 0.0));
    let border_right = get_attr_as_float(component, "border-right", 0.0)
        .max(get_attr_as_float(component, "border_right", 0.0));
    let border_bottom = get_attr_as_float(component, "border-bottom", 0.0)
        .max(get_attr_as_float(component, "border_bottom", 0.0));
    
    if border_left == 0.0 && border_top == 0.0 && border_right == 0.0 && border_bottom == 0.0 {
        let border = match component.attributes.get("border") {
            Some(AttrValue::Number(v, unit)) => convert_to_px(*v, unit.as_deref()),
            Some(AttrValue::Border(width_val, _, _)) => {
                match width_val.as_ref() {
                    AttrValue::Number(v, unit) => convert_to_px(*v, unit.as_deref()),
                    _ => 1.0,
                }
            }
            _ => 0.0,
        };
        if border > 0.0 {
            return (border, border, border, border);
        }
    }
    
    (border_left, border_top, border_right, border_bottom)
}

/// 估算文本视觉宽度（逻辑像素）：CJK/全角字符约 1em，ASCII 约 0.75em。
/// 用于布局引擎在无渲染器上下文时快速估算 wrap_content 尺寸。
/// 注：ASCII 系数从 0.6 提升到 0.75，以更接近实际字体渲染宽度（尤其是等宽/混合字体）。
///
/// 对外出口：`Label::remeasure_content` 在运行期文本变化后要按**同一口径**重算盒宽——
/// 否则「建件时量一次、改文本时另算一套」会让同一份 `wrap_content` 声明出现两种盒宽。
pub fn estimate_text_width(text: &str, font_size: f32) -> f32 {
    text.chars().map(|c| {
        // CJK Unified Ideographs、假名、全角符号、韩文等宽字符阈值
        if (c as u32) > 0x2E80 { 1.0 } else { 0.75 }
    }).sum::<f32>() * font_size
}

/// 带字距的估算宽度：基础字宽 + `letter_spacing × (字符数 − 1)`（末字之后不加间隔，
/// 与渲染侧 `Label::draw_line` 的逐字符推进同源）。
///
/// 布局臂（`calculate_content_size_with_context` 的 Label 宽度支）与运行期
/// `Label::remeasure_content` 都走这里——字距算式只此一处，否则盒宽会与实际绘制分叉。
pub fn estimate_text_width_sp(text: &str, font_size: f32, letter_spacing: f32) -> f32 {
    let base = estimate_text_width(text, font_size);
    if letter_spacing.abs() > 0.01 {
        base + letter_spacing * text.chars().count().saturating_sub(1) as f32
    } else {
        base
    }
}

/// Label 的 `wrap_content` 宽度（含 padding/margin；`elide` 生效且声明 `max-width` 时钳到
/// `max-width`）。
///
/// 布局臂（[`calculate_content_size_with_context`] 的 Label 宽度支）与运行期
/// [`resolved_bound_text_width`]（布局重放变更检测的几何签名）共用这一份算式，
/// 避免「文本实际量宽」与「判是否需重排」两处口径漂移。
fn label_wrap_content_width(
    component: &Component,
    text: &str,
    font_size: f32,
    paddings: (f32, f32, f32, f32),
    margins: (f32, f32, f32, f32),
) -> f32 {
    let letter_spacing = get_attr_as_float(component, "letter-spacing", 0.0);
    // 字距算式收在 [`estimate_text_width_sp`]：布局臂与运行期
    // `Label::remeasure_content` 走同一处（否则盒宽与真实绘制分叉）。
    let text_width = estimate_text_width_sp(text, font_size, letter_spacing);
    let natural = text_width + paddings.0 + paddings.2 + margins.0 + margins.2;
    // 设了 `elide`（非空/非 none）时，单行（非 multiline）wrap_content 宽
    // 不再无界撑到整段文本；若同时声明了 max-width，则钳到 max-width——文本在渲染侧
    // 按 elide 截断，而非把上游布局撑开。未声明 elide 时逐像素原样返回（零回归）。
    let elide_active = match component.attributes.get("elide") {
        Some(AttrValue::String(s)) => !matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "" | "none"
        ),
        _ => false,
    };
    if elide_active && !get_bool_attr(component, "multiline").unwrap_or(false) {
        let mw = get_attr_as_float(component, "max-width", 0.0);
        if mw > 0.0 {
            // 钳制语义是「上限」而非「目标」：短文本的自然宽低于 max-width 时必须取自然宽，
            // 否则短文本的盒子也被撑到 max-width（文本只有 3 个字、盒子却恒为整条上限）。
            return natural.min(mw + paddings.0 + paddings.2 + margins.0 + margins.2);
        }
    }
    natural
}

/// 绑定文本解析为 `text` 后，`Label`/`Button` 组件在 locate 中的 `wrap_content` 宽度。
///
/// 供布局重放（`apply_layout_bindings`）的变更检测做「几何签名」：绑定文本值变了但
/// 估算宽度不变（如 `心跳 #1 → 心跳 #2`）时可跳过整树重建，由控件自己的增量文本路径刷新。
/// 与 `calculate_content_size_with_context` 的 Label/Button 宽度臂共用同一算式。
pub fn resolved_bound_text_width(component: &Component, text: &str) -> f32 {
    let font_size = {
        let fs = get_attr_as_float(component, "font-size", 0.0);
        if fs > 0.0 { fs } else { get_attr_as_float(component, "font_size", 14.0) }
    };
    let margins = get_margins(component);
    let paddings = get_padding(component);
    match component.tag.as_str() {
        "Label" => label_wrap_content_width(component, text, font_size, paddings, margins),
        "Button" => {
            estimate_text_width(text, font_size) + paddings.0 + paddings.2 + margins.0 + margins.2 + 20.0
        }
        _ => calculate_content_size_with_context(component, "width", 0.0, 0.0),
    }
}

/// Label 的 `wrap_content` **高度**（不含 padding/margin，逻辑像素）。
///
/// 单行就是一个字身高；多行按 [`estimate_multiline_line_count`] 折行后 `行数 × 行高`，
/// `max_lines > 0` 时行数钳到上限（与渲染侧 `text_overflow::wrap_and_elide` 的行数上限
/// 同源）。宽度上下文缺失（`content_width <= 0`）时退回单行——与布局臂的兜底一致。
///
/// 布局臂与运行期 `Label::remeasure_content` 同走此处：`height: wrap_content` 的盒子在
/// 「重新跑一遍布局」与「控件自己重算」之间必须是同一个值。
pub fn estimate_text_height(
    text: &str,
    font_size: f32,
    line_height: f32,
    content_width: f32,
    max_lines: usize,
    multiline: bool,
) -> f32 {
    if !multiline || content_width <= 0.0 {
        return font_size;
    }
    let lines = estimate_multiline_line_count(text, font_size, content_width);
    let lines = if max_lines > 0 { lines.min(max_lines as f32) } else { lines };
    lines.max(1.0) * line_height
}

/// 多行文本按可用宽度折行后的**行数**（估算口径，与渲染侧逐字贪心软换行同源）。
///
/// 折行规则：显式 `\n` 强制断行；其余逐字符累加、放不下即断行。单字宽沿用
/// [`estimate_text_width`] 口径（CJK/全角≈1em、其余≈0.75em）。
///
/// 对外出口：除了本文件 `calculate_content_size_with_context` 的 Label 高度臂，
/// Dialog 在**建件后**收到绑定文本推入（`set_inner_widget_attr`）时也用它重排多行
/// 说明 Label 的盒高——绑定文本建件期拿不到真实内容，推入点必须补偿行数，
/// 否则说明文字按真实宽度软换行后溢出盒外、压到后续兄弟（ecg-mis VIP 密码框
/// 说明行压住输入框，2026-11-25）。
pub fn estimate_multiline_line_count(text: &str, font_size: f32, content_width: f32) -> f32 {
    if content_width <= 0.0 {
        // 无可用宽度参照系：按显式 \n 段数计（至少 1 行），与「回退单行」不混淆
        let segs = text.split('\n').count().max(1) as f32;
        return segs;
    }
    let mut line_count = 1.0f32;
    let mut cur_w = 0.0f32;
    for ch in text.chars() {
        if ch == '\n' {
            line_count += 1.0;
            cur_w = 0.0;
            continue;
        }
        let coeff = if (ch as u32) > 0x2E80 { 1.0 } else { 0.75 };
        let cw = coeff * font_size;
        if cur_w > 0.0 && cur_w + cw > content_width {
            line_count += 1.0;
            cur_w = cw;
        } else {
            cur_w += cw;
        }
    }
    line_count
}

/// `wrap_content` 的内容自然尺寸（对外出口）。
///
/// 主布局引擎经 `get_dimension` 内部调用本实现；自绘容器（ScrollView / List / Table /
/// Tab / Tree / Dialog / Drawer / FloatLayout / Splitter）不走 `locate()`，其「子件尺寸」
/// 历史上把 `wrap_content` 与「未写该属性」混为一谈、一律落到 80/40 之类的魔法缺省，
/// 于是同一份声明在顶层正常、在容器内被压扁。容器侧统一改经本函数取数，保证两侧同源。
pub fn content_size(component: &Component, dimension: &str) -> f32 {
    calculate_content_size(component, dimension)
}

/// 带可用宽度上下文的 `wrap_content` 内容尺寸（供自绘容器测量多行 Label 高度等）。
///
/// 多行 Label 的 `wrap_content` 高度必须由**实际可用宽度**决定行数；而 `width: match_parent`
/// 的 Label 无法从自身属性取到像素宽（`content_size` 无宽度上下文时会落到「回退单行高度」，
/// 与渲染侧按真实宽度软换行的行数不符，导致文字溢出容器）。自绘容器（ScrollView/List/Tab …）
/// 在 `compute_natural_height` 里本就把子件宽度逐级透传下来，改经本出口即可与主布局
/// `get_dimension`（内部同样传 available_width）同源，避免「顶层正常、滚动容器内被压扁」。
pub fn content_size_with_width(component: &Component, dimension: &str, available_width: f32) -> f32 {
    calculate_content_size_with_context(component, dimension, available_width, 0.0)
}

/// 带完整宽高上下文的 `wrap_content` 内容尺寸（新增出口）。
///
/// 与 [`content_size_with_width`] 的差别只在多传一个 `available_height`：**纵向流容器**声明
/// `flex-wrap` 时，盒子宽度取决于内容被拆成几列，而拆列的参照系是高度 —— 没有这个上下文就只能
/// 按单列估，盒子会窄于内容（横向流的行高不受影响，它的参照系就是宽度，故三参出口已够）。
/// 自绘容器侧目前只在 `width` 上下文上取数，暂未接入纵向流换行，因此本出口先只给主布局引擎用；
/// 将来容器要实现同样的换行语义时必须改调这里，不得再抄一份排线算式。
pub fn content_size_with_context(component: &Component, dimension: &str, available_width: f32, available_height: f32) -> f32 {
    calculate_content_size_with_context(component, dimension, available_width, available_height)
}

/// 带可用宽**和**高上下文的内容尺寸测量。
///
/// 两个上下文各自服务于一条需要「参照系」的估算：`available_width` 管多行 Label 的行数
/// （`dimension == "height"` 且 `multiline: true`），`available_height` 管纵向流容器换行后的
/// 列数展开（`dimension == "width"` 且 `flex-wrap: true`）。此前本实现只有宽度上下文 ——
/// 纵向流的列展开无从判定放得下放不下，只能按单列估 ⇒ 盒子窄于内容。
fn calculate_content_size_with_context(component: &Component, dimension: &str, available_width: f32, available_height: f32) -> f32 {
    calculate_content_size_with_context_impl(component, dimension, available_width, available_height, (false, false))
}

/// `bound_axis` 逐层下传「祖先链上是否存在运行期绑定的宽/高」，用于抑制
/// `wrap_content` 父 × `match_parent` 子的误报（绑定轴在运行期必是具体像素值）。
fn calculate_content_size_with_context_impl(
    component: &Component,
    dimension: &str,
    available_width: f32,
    available_height: f32,
    bound_axis: (bool, bool),
) -> f32 {
    let tag = component.tag.as_str();
    
    // DSL 使用连字符 font-size，代码侧可能存为 font_size 或 font-size，两者都尝试。
    let font_size = {
        let fs = get_attr_as_float(component, "font-size", 0.0);
        if fs > 0.0 { fs } else { get_attr_as_float(component, "font_size", 14.0) }
    };
    let margins = get_margins(component);
    let paddings = get_padding(component);
    let _borders = get_borders(component);
    
    match tag {
        "Label" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    label_wrap_content_width(component, text, font_size, paddings, margins)
                } else {
                    // 检查 multiline 属性，计算多行高度
                    let is_multiline = get_bool_attr(component, "multiline").unwrap_or(false);
                    if is_multiline {
                        // 获取可用宽度：优先使用传入的 available_width，否则尝试从组件属性获取
                        let content_width = if available_width > 0.0 {
                            available_width - paddings.0 - paddings.2 - margins.0 - margins.2
                        } else if let Some(AttrValue::Number(w, unit)) = component.attributes.get("width") {
                            convert_to_px(*w, unit.as_deref()) - paddings.0 - paddings.2 - margins.0 - margins.2
                        } else {
                            0.0
                        };
                        
                        // 行高与 label.rs 中 render_multiline 同源：显式 line-height(>0) 优先，
                        // 否则回退 font_size + 4.0（见 Label::effective_line_height）。
                        let lh_attr = get_attr_as_float(component, "line-height", 0.0)
                            .max(get_attr_as_float(component, "line_height", 0.0));
                        let line_height = if lh_attr > 0.0 { lh_attr } else { font_size + 4.0 };
                        // `max-lines` 截断估算行数→盒高（与渲染侧 wrap_and_elide 的行数
                        // 上限同源）；>0 时行数不超 max-lines，未设（<=0）不限（零回归）。
                        let max_lines = get_attr_as_float(component, "max-lines", 0.0).max(0.0) as usize;
                        // 折行统计 + 行高累加整体下沉到 [`estimate_text_height`]（与运行期
                        // `Label::remeasure_content` 同一份算式）。它内部按可用宽度逐字贪心折行——
                        // 与渲染侧 `render_multiline` 同源；此前用 `ceil(总估算宽 / 可用宽)` 只按
                        // 面积估行数，忽略行尾空隙，常比真实折行少 1 行 ⇒ 盒高矮一行、多出的行
                        // 溢出压到下一兄弟（launcher 卡片描述文字重叠即此根因）。宽度上下文缺失
                        // （`content_width <= 0`）时它退回单行高度，与下方兜底同口径。
                        estimate_text_height(
                            text,
                            font_size,
                            line_height,
                            content_width,
                            max_lines,
                            true,
                        ) + paddings.1 + paddings.3 + margins.1 + margins.3
                    } else {
                        // 单行模式
                        font_size + paddings.1 + paddings.3 + margins.1 + margins.3
                    }
                }
            } else {
                // 文本非字面量（`{{field}}` / 表达式 / 模板）⇒ 上面那条真实测量整条走不到，
                // 宽度恒落 100px 兜底（ 短期档：先让静默失效可见）。padding/margin 与字面量分支同口径。
                if dimension == "width" && is_bound_text_declared(component) {
                    warn_bound_wrap_once(component, "width");
                }
                if dimension == "width" { 100.0 + paddings.0 + paddings.2 + margins.0 + margins.2 } else { font_size + paddings.1 + paddings.3 + margins.1 + margins.3 }
            }
        }
        "Input" => {
            if dimension == "width" {
                // 兜底宽同样含 padding（高度支已含），否则声明了 padding 的 Input 盒宽比内容窄。
                200.0 + paddings.0 + paddings.2 + margins.0 + margins.2
            } else { 
                font_size + paddings.1 + paddings.3 + margins.1 + margins.3 + 16.0
            }
        }
        "Button" => {
            if let Some(AttrValue::String(text)) = component.attributes.get("text") {
                if dimension == "width" {
                    let text_width = estimate_text_width(text, font_size);
                    text_width + paddings.0 + paddings.2 + margins.0 + margins.2 + 20.0
                } else {
                    font_size + paddings.1 + paddings.3 + margins.1 + margins.3 + 8.0
                }
            } else {
                // 同 Label：绑定形态的按钮文本拿不到真实宽度，恒按 80px 兜底（padding 与字面量分支同口径）。
                if dimension == "width" && is_bound_text_declared(component) {
                    warn_bound_wrap_once(component, "width");
                }
                if dimension == "width" { 80.0 + paddings.0 + paddings.2 + margins.0 + margins.2 } else { font_size + paddings.1 + paddings.3 + margins.1 + margins.3 + 8.0 }
            }
        }
        // `Loader` 按**容器**测宽——装载后它的 children 就是那段片段，不认账的话
        // `height: wrap_content` 的 Loader 永远量不到内容（未装载时 children 为空，走下面
        // 既有的 `.max(50.0)` 兜底，与「按声明尺寸占位」的口径正好吻合：占位靠的是声明宽高，
        // 不是这里的估算）。归入 else（取子件最大值）分支与摆放侧一致：
        // `calculate_children_layout` 的泛化流式主体对非流容器父件走**水平流**，
        // Loader 与之同源 ⇒ 盒尺寸按「最宽/最高子件」估，不会算出比内容更小的盒。
        // 网格自高必须按「行数 × 各行最高子件 + 行间 space + 上下 padding」展开，不能沿用
        // 通用容器臂的「子件最大值」：后者对 `GridLayout { columns: 3, height: wrap_content }`
        // 只量到单行高度（再被 .max(50) 兜到 50），均分给 3 行就把声明 42px 的磁贴压成 10px
        // （ScrollView 内部布局与主引擎同源于本测量出口，两边一起修好）。
        "GridLayout" if dimension == "height" => {
            let (pl, pt, pr, pb) = get_padding(component);
            let extra_h = pt + pb + _borders.1 + _borders.3;
            let space = get_attr_as_float(component, "space", 0.0)
                .max(get_attr_as_float(component, "gap", 0.0))
                .max(get_attr_as_float(component, "spacing", 0.0));
            let children: Vec<&Component> = component.children.iter()
                .filter(|c| {
                    !is_floating_component(&c.tag)
                        && !is_hidden_component(c)
                        && !is_repeater_anchor_component(c)
                        && !is_layout_void_tag(&c.tag)
                })
                .collect();
            let n = children.len();
            if n == 0 {
                return extra_h.max(50.0);
            }
            let columns = get_attr_as_float(component, "columns", 0.0)
                .max(get_attr_as_float(component, "cols", 0.0)) as usize;
            let rows_attr = get_attr_as_float(component, "rows", 0.0) as usize;
            let cols = if columns > 0 {
                columns
            } else if rows_attr > 0 {
                n.div_ceil(rows_attr)
            } else {
                n
            };
            let rows = if rows_attr > 0 { rows_attr } else { n.div_ceil(cols) };
            let inner_w = (available_width - pl - pr - _borders.0 - _borders.2).max(0.0);
            let cell_w = ((inner_w - space * (cols.saturating_sub(1)) as f32) / cols as f32).max(0.0);
            let row_h = get_attr_as_float(component, "row-height", 0.0);
            if row_h > 0.0 {
                return (row_h * rows as f32 + space * rows.saturating_sub(1) as f32 + extra_h).max(0.0);
            }
            let mut row_heights = vec![0.0f32; rows];
            for (i, child) in children.iter().enumerate() {
                let r = i / cols;
                if r < rows {
                    row_heights[r] = row_heights[r]
                        .max(wrap_child_extent(component, child, bound_axis, "height", cell_w, available_height));
                }
            }
            let total: f32 = row_heights.iter().sum::<f32>()
                + space * rows.saturating_sub(1) as f32
                + extra_h;
            total.max(50.0)
        }
        // `Layout` 与 VLayout/HLayout 同族，累加方向由 `flow_is_vertical` 统一判定。
        "Layout" | "HLayout" | "VLayout" | "BoxLayout" | "GridLayout" | "FrameLayout" | "Loader" => {
            // 内容尺寸必须与真实定位路径(calculate_children_layout)一致：
            // 子组件是从 padding+border 内侧开始排布的，且沿主轴累加时会加入 space/gap。
            // 若此处只累加子组件尺寸而漏掉容器自身 padding/border 与子间距，
            // wrap_content 容器算出的高度/宽度会小于内容实际占据范围，
            // 导致子组件（及其文字）溢出到容器背景之外。
            let children: Vec<&Component> = component.children.iter()
                .filter(|c| {
                    !is_floating_component(&c.tag) && !is_hidden_component(c) && !is_layout_void_tag(&c.tag)
                })
                .collect();
            let space = get_attr_as_float(component, "space", 0.0)
                .max(get_attr_as_float(component, "gap", 0.0));
            let total_space = if children.len() > 1 { space * (children.len() - 1) as f32 } else { 0.0 };
            let extra_w = paddings.0 + paddings.2 + _borders.0 + _borders.2;
            let extra_h = paddings.1 + paddings.3 + _borders.1 + _borders.3;

            // 换行容器的盒尺寸必须按**行数**展开。摆放侧与这里共用唯一一份
            // [`flow_wrap_plan`]，否则「盒高按 2 行算、内容按 3 行排」—— 只改排布循环正是
            // 本条立项点名的历史事故形态。返回 `None` ⇒ 换行不生效，继续走下面既有口径。
            if let Some(size) = wrapped_content_size(component, dimension, available_width, available_height) {
                return size;
            }

            // 子件贡献一律经 [`wrap_child_extent`] 取数——过去这里把可用宽高
            // 丢成写死的 800×600，于是子件的 `match_parent` 在测量期恒得 600（宽恒得 800），
            // 一个满铺子件就能把 wrap_content 盒顶到 600 高、把同容器其余行推出窗外。
            if dimension == "width" {
                // 只有顺序流容器且主轴横向时才沿宽度累加；叠放/网格容器与非横向流容器取子件最大值。
                if is_flow_container(tag) && !flow_is_vertical(component) {
                    let mut total_width = extra_w + total_space;
                    for child in &children {
                        let child_width = wrap_child_extent(component, child, bound_axis, "width", available_width, available_height);
                        total_width += child_width;
                    }
                    total_width.max(0.0)
                } else {
                    let mut max_width: f32 = 0.0;
                    for child in &children {
                        let child_width = wrap_child_extent(component, child, bound_axis, "width", available_width, available_height);
                        max_width = max_width.max(child_width);
                    }
                    (max_width + extra_w).max(0.0)
                }
            } else {
                // 只有顺序流容器且主轴纵向时才沿高度累加；叠放/网格容器与非纵向流容器取子件最大值。
                if is_flow_container(tag) && flow_is_vertical(component) {
                    let mut total_height = extra_h + total_space;
                    for child in &children {
                        let child_height = wrap_child_extent(component, child, bound_axis, "height", available_width, available_height);
                        total_height += child_height;
                    }
                    total_height.max(50.0)
                } else {
                    let mut max_height: f32 = 0.0;
                    for child in &children {
                        let child_height = wrap_child_extent(component, child, bound_axis, "height", available_width, available_height);
                        max_height = max_height.max(child_height);
                    }
                    (max_height + extra_h).max(50.0)
                }
            }
        }
        "Tree" => {
            // 默认行高必须与 core 侧 `Tree` 组件的 `row_height` 默认值（30.0）同源，
            // 否则 wrap_content 高度按 25/行估，节点多时会矮一截、末行挤出容器底。
            let row_height = component.attributes.get("row_height")
                .and_then(|v| if let AttrValue::Number(h, _) = v { Some(*h) } else { None })
                .unwrap_or(30.0);
            
            if dimension == "width" {
                200.0 + margins.0 + margins.2
            } else {
                let node_count = count_tree_nodes(component);
                let content_height = node_count as f32 * row_height;
                content_height.max(100.0) + margins.1 + margins.3
            }
        }
        "List" => {
            let item_height = get_attr_as_float(component, "item_height", 50.0);
            let item_count = component.attributes.get("item-count")
                .or(component.attributes.get("count"))
                .and_then(|v| match v {
                    AttrValue::Number(n, _) => Some(*n as usize),
                    _ => None,
                })
                .unwrap_or(0);

            if dimension == "width" {
                200.0 + margins.0 + margins.2
            } else {
                // 行间距只加在行与行之间（末行之后不留），与 List 绘制口径同源。
                let row_gap = get_attr_as_float(component, "row-gap", 0.0)
                    .max(get_attr_as_float(component, "row_gap", 0.0))
                    .max(0.0);
                let content_height = if item_count == 0 {
                    0.0
                } else {
                    item_count as f32 * (item_height + row_gap) - row_gap
                };
                content_height.max(100.0) + margins.1 + margins.3
            }
        }
        "GridView" => {
            let gap = get_attr_as_float(component, "cell-gap", 0.0).max(0.0);
            let cell_w = get_attr_as_float(component, "cell-width", 0.0).max(0.0);
            let min_w = get_attr_as_float(component, "min-cell-width", 0.0).max(0.0);
            let columns = get_attr_as_float(component, "columns", 0.0).max(0.0) as usize;
            let cols = if columns > 0 { columns } else if cell_w.max(min_w) > 0.0 && available_width > 0.0 {
                ((available_width + gap) / (cell_w.max(min_w) + gap)).floor().max(1.0) as usize
            } else { 1 };
            let count = get_attr_as_float(component, "item-count", 0.0).max(0.0) as usize;
            if dimension == "width" {
                (if cell_w.max(min_w) > 0.0 { cell_w.max(min_w) * cols as f32 + gap * cols.saturating_sub(1) as f32 } else { 200.0 }) + margins.0 + margins.2
            } else {
                let rows = count.div_ceil(cols);
                let cell_h = get_attr_as_float(component, "cell-height", 90.0).max(0.0);
                cell_h * rows as f32 + gap * rows.saturating_sub(1) as f32 + margins.1 + margins.3
            }
        }
        "Table" => {
            // Table 自带滚动，故 wrap_content 的语义是「表头 + 全部行」贴住内容：
            // 行数取 `item-count`（数据回填后由 WidgetFactory 按真实行数写回，见
            // `WidgetFactory::apply_table_content_height`），其次静态 `count`；两者都缺省
            // 时视为 0 行——只留表头的高度。宁可等数据回填后由那次重排撑开，也不凭空给
            // 一个大高度把页面撑出空白。
            let header_height = {
                let h = get_attr_as_float(component, "header-height", 0.0);
                if h > 0.0 { h } else { get_attr_as_float(component, "header_height", 30.0) }
            };
            let row_height = {
                let h = get_attr_as_float(component, "row-height", 0.0);
                if h > 0.0 { h } else { get_attr_as_float(component, "row_height", 30.0) }
            };
            let row_count = component.attributes.get("item-count")
                .or(component.attributes.get("count"))
                .and_then(|v| match v {
                    AttrValue::Number(n, _) => Some(*n as usize),
                    _ => None,
                })
                .unwrap_or(0);

            if dimension == "width" {
                // 列宽之和（Column 未写 width 时按 150 计）；无 Column 子件则退回 200。
                let cols_width: f32 = component.children.iter()
                    .filter(|c| c.tag == "Column")
                    .map(|c| get_attr_as_float(c, "width", 150.0))
                    .sum();
                if cols_width > 0.0 { cols_width + margins.0 + margins.2 } else { 200.0 + margins.0 + margins.2 }
            } else {
                // 行间距只加在行与行之间（末行之后不留），与 Table 绘制口径同源。
                let row_gap = get_attr_as_float(component, "row-gap", 0.0)
                    .max(get_attr_as_float(component, "row_gap", 0.0))
                    .max(0.0);
                let body_height = if row_count == 0 {
                    0.0
                } else {
                    row_count as f32 * (row_height + row_gap) - row_gap
                };
                (header_height + body_height).max(header_height) + margins.1 + margins.3
            }
        }
        "Select" => {
            // Select wrap_content: font_size + vertical_padding * 2
            let vertical_padding = 8.0;
            if dimension == "width" {
                150.0 + margins.0 + margins.2
            } else {
                font_size + vertical_padding * 2.0 + margins.1 + margins.3
            }
        }
        "Dropdown" => {
            // Dropdown 触发器按钮 wrap_content——按 size 预设高度，宽度按标签文本估算。
            let sz = get_attr_as_string(component, "size").unwrap_or_else(|| "default".to_string());
            let h = match sz.as_str() {
                "large" => 40.0,
                "small" => 24.0,
                _ => 32.0,
            };
            if dimension == "width" {
                let label = get_attr_as_string(component, "label").unwrap_or_default();
                let label_w = if label.is_empty() { 0.0 } else { estimate_text_width(&label, font_size) };
                let icon_w = if component.attributes.contains_key("icon") { font_size + 4.0 } else { 0.0 };
                let arrow_w = 22.0; // 右侧箭头区
                let pad_x = 20.0; // 左右各 10px
                (label_w + icon_w + arrow_w + pad_x).max(80.0) + margins.0 + margins.2
            } else {
                h + margins.1 + margins.3
            }
        }
        "Switch" => {
            // 内联文字模式（`inline-text` / `inline-prompt`）：胶囊即布局盒，尺寸必须容纳文字，
            // 否则文字会被误截断。口径与 `Switch::inline_capsule_height` /
            // `Switch::inline_needed_width` 同源：胶囊高 = 字号 + 上下呼吸(8)、
            // 滑块直径 = 胶囊高 - 4、胶囊宽 = 字宽 + 滑块直径 + 4 + 两侧呼吸(16)。
            // 宽取**两态文字较长者**，使开关切换时胶囊不跳宽；渲染侧另按实测字宽撑开
            // （`Switch::auto_width`），本处估算只负责让兄弟件避开胶囊实际占位。
            // 未启用内联文字（或文字不是字面量）时保持历史缺省 100 / 50，零回归。
            let inline = matches!(get_bool_attr(component, "inline-text"), Some(true))
                || matches!(get_bool_attr(component, "inline-prompt"), Some(true));
            let cap_h = font_size + 8.0;
            let text_w = ["active-text", "inactive-text"]
                .iter()
                .filter_map(|key| match component.attributes.get(*key) {
                    Some(AttrValue::String(s)) if !s.is_empty() => Some(estimate_text_width(s, font_size)),
                    _ => None,
                })
                .fold(0.0f32, f32::max);
            let fitted = inline && text_w > 0.0;
            if dimension == "width" {
                if !fitted {
                    100.0 + margins.0 + margins.2
                } else {
                    // +4 为估算余量：estimate_text_width 按 CJK 1em / ASCII 0.6em 粗算，宁可宽不可窄
                    text_w + (cap_h - 4.0) + 4.0 + 16.0 + 4.0 + margins.0 + margins.2
                }
            } else {
                if !fitted { 50.0 + margins.1 + margins.3 } else { cap_h + margins.1 + margins.3 }
            }
        }
        "Collapse" => {
            // 折叠面板是自绘容器：CollapseItem 不参与布局，高度必须由本分支给出，
            // 且与 `Collapse` 组件自身的几何同源——面板头 `header-height`（默认 40），
            // 展开内容 = 行数 × `content-line-height`（默认 22）+ 上下 `content-padding`（默认 16）。
            // 口径一致后外边框正好压在最末一条分割线上；若布局给的高度偏小，边框会横切
            // 最后一个面板头、末条分割线落到框外（视觉上「全部收起时最后一格间距变窄」）。
            // ScrollView 内部的同源实现见 `scrollview.rs::compute_natural_height`。
            if dimension == "width" {
                300.0 + margins.0 + margins.2
            } else {
                let header_h = {
                    let v = get_attr_as_float(component, "header-height", 0.0);
                    if v > 0.0 { v } else { get_attr_as_float(component, "header_height", 40.0) }
                };
                let line_h = {
                    let v = get_attr_as_float(component, "content-line-height", 0.0);
                    if v > 0.0 { v } else { get_attr_as_float(component, "content_line_height", 22.0) }
                };
                let padding = {
                    let v = get_attr_as_float(component, "content-padding", 0.0);
                    if v >= 0.0 && component.attributes.contains_key("content-padding") {
                        v
                    } else {
                        get_attr_as_float(component, "content_padding", 16.0)
                    }
                };
                let mut total = 0.0;
                for item in &component.children {
                    if item.tag != "CollapseItem" && item.tag != "Item" {
                        continue;
                    }
                    total += get_attr_as_float(item, "height", header_h).max(1.0);
                    let open = matches!(get_bool_attr(item, "expanded"), Some(true));
                    if open {
                        let lines = match item.attributes.get("content").or_else(|| item.attributes.get("text")) {
                            Some(AttrValue::String(s)) => s.lines().count().max(1),
                            _ => 1,
                        } as f32;
                        let explicit = get_attr_as_float(item, "content-height", 0.0);
                        total += if explicit > 0.0 { explicit } else { lines * line_h + padding * 2.0 };
                    }
                }
                total.max(header_h) + margins.1 + margins.3
            }
        }
        "Repeater" => {
            // Repeater 是 0 尺寸锚点：自身不占空间（可视化全在注入父容器的展开项上）。
            0.0
        }
        // 非可视驱动件，在 wrap_content 测量中零贡献（与 `locate_component` 零占位一致）。
        "BehaviorAnimation" => 0.0,
        // 数据控件的行模板包装壳（Tree/List/Table/GridView 的 `*ItemLayout`）本身没有几何，
        // 其宽度应继承宿主数据控件的可用宽度；若落进未知标签 100px 兜底，行内
        // `width: match_parent` 的 HLayout 会被压成 100px，误报「子件累计宽度溢出」。
        "TreeItemLayout" | "ListItemLayout" | "TableRowLayout" | "GridItemLayout" => {
            if dimension == "width" {
                available_width.max(0.0)
            } else {
                50.0 + margins.1 + margins.3
            }
        }
        _ => {
            if dimension == "width" { 100.0 } else { 50.0 }
        }
    }
}

/// `wrap_content` 容器内含「把尺寸交给父」的子件 ⇒ 去重告警表。
///
/// 键只取「标签名 + DSL 声明的 `id`/`name` + 轴」，**不含** `Component::id`（那来自解析期计数器，
/// 同一份 `.ui` 重解一次就换一个 ⇒ 表会无界增长、告警也会刷屏）。口径同 `tokenizer::warn_lex_once`。
static WRAP_POOL_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 同一种「`wrap_content` 父 × 满铺/权重子」组合只告警一次；锁中毒源自他线程 panic，接管而非 `unwrap`。
fn warn_wrap_pool_once(site: String) {
    let need_warn = WRAP_POOL_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(site.clone());
    if need_warn {
        warn!(
            "容器声明 wrap_content、子件 {site} 却把该轴尺寸交给父（match_parent/weight）——\
             这一轴已按子件**内容尺寸**参与测量（不会撑到父可用尺寸），建议子件改定长或容器改定长"
        );
    }
}

/// `wrap_content` 测量遇到**绑定文本**时的去重告警表（ 短期档）。
///
/// 键的口径同 [`warn_wrap_pool_once`]：只取「标签名 + DSL 声明的 `id`/`name` + 轴」，**不含**
/// `Component::id`（解析期计数器，重解一次就换值 ⇒ 表会无界增长、告警也会刷屏）。
static BOUND_WRAP_WARNED: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(|| RwLock::new(HashSet::new()));

/// 该控件的 `text` 是否是**绑定形态**（`{{field}}` / `{{expr}}` / 反引号模板）。
///
/// 只认这三种：`AttrValue::String` 是字面量（走的是能真实测宽的那条臂），其余形态与文本无关
/// （如 `Bool`/`Number` 型 text）⇒ 一律不报，避免把正常页面刷成一屏警告。
fn is_bound_text_declared(component: &Component) -> bool {
    matches!(
        component.attributes.get("text"),
        Some(AttrValue::Interpolation(_) | AttrValue::Template(_) | AttrValue::Expression(_))
    )
}

/// 绑定文本 × `wrap_content` ⇒ 该轴只能落常量兜底，同一站点只告警一次。
///
/// **完整解已接入**：框架侧 `WidgetFactory::is_wrap_bound_text_candidate`
/// 已把「Label/Button × width: wrap_content × text 绑定」三类形态额外接入 `layout_bindings` 通道，
/// `apply_layout_bindings` 首次回调后就会把解析后的具体字符串烘回 `Component`，locate 自此走
/// 真测那一条臂。候选集合内本函数不再告警（首帧定位时文本仍为绑定 ⇒ 会进本兜底、但下一帧就
/// 重排量准，不是静默失效）；候选之外的仍兜底形态（非候选控件/非 wrap 轴上绑定文本）保留告警。
fn warn_bound_wrap_once(component: &Component, dimension: &str) {
    // 候选集合 ⇒ 已接入布局绑定通道 ⇒ 当前帧兜底、下帧重排即量准，不点名（避免首轮建窗刷屏）。
    if is_layout_channel_wrap_text_candidate(component, dimension) {
        return;
    }
    let site = match component
        .attributes
        .get("id")
        .or_else(|| component.attributes.get("name"))
    {
        Some(AttrValue::String(s)) if !s.is_empty() => format!("{}({s}):{}", component.tag, dimension),
        _ => format!("{}:{}", component.tag, dimension),
    };
    let need_warn = BOUND_WRAP_WARNED
        .write()
        .unwrap_or_else(|p| p.into_inner())
        .insert(site.clone());
    if need_warn {
        warn!(
            "·H68: 控件 {site} 的文本是绑定值、该轴却声明 wrap_content，且不属于已接入布局绑定
             通道的候选集合（Label/Button × width: wrap_content × text 绑定）——布局层拿不到运行期
             字符串，只能按常量兜底测宽（Label 100 / Button 80），文本实际长度与之无关；请给该控件显式
             width/max-width，或由父容器按 weight/百分比分配尺寸"
        );
    }
}

/// 候选集合的 locate 侧同形判据（与 `WidgetFactory::is_wrap_bound_text_candidate` 同一集合）：
/// `dimension == "width"` × `tag ∈ {Label, Button}` × `text` 仍为绑定形态。命中 ⇒ 当前帧虽兜底，
/// 但下一帧 `apply_layout_bindings` 会把文本烘回 `AttrValue::String` ⇒ locate 重排走 `estimate_text_width` 真测。
fn is_layout_channel_wrap_text_candidate(component: &Component, dimension: &str) -> bool {
    dimension == "width"
        && matches!(component.tag.as_str(), "Label" | "Button")
        && is_bound_text_declared(component)
}

/// `wrap_content` 容器测量**单个子件**在该轴上的贡献。
///
/// 两条规则：
/// 1. 子件在该轴写 `match_parent` / `weight` ⇒ **不**把父的可用尺寸当成自己的贡献。
///    父靠子撑开、子又靠父满铺是循环定义，必须选一边：这里按**内在尺寸**口径退化为该子件
///    自己的内容尺寸（与 CSS 固有宽度把百分比当 `auto` 同向）。改造前这里拿到的是随手写死的
///    800×600，于是一个 `height: match_parent` 的 Label 就把 `wrap_content` 行盒顶到 600，
///    同容器其余行全部被推到窗外（实测症状）。
/// 2. 其余取值（定长 / 百分比 / 缺省）⇒ 用**真实**可用宽高上下文求解，`width: 50%` 终于按
///    父实际可用宽折算而不是按 800 折。
///
/// 只量「子件给父盒贡献多少」；**落位**侧仍按父盒最终尺寸把 `match_parent` 子件铺满（父宽已
/// 由内容定下），故不会出现「测量让位、落位又撑爆」的两套口径。
fn wrap_child_extent(
    parent: &Component,
    child: &Component,
    bound_axis: (bool, bool),
    dimension: &str,
    available_width: f32,
    available_height: f32,
) -> f32 {
    let is_bound = |c: &Component, key: &str| {
        matches!(c.attributes.get(key), Some(AttrValue::Interpolation(_) | AttrValue::Expression(_)))
    };
    // 祖先链（含当前父容器）任一节的该轴是 `{{field}}`/表达式绑定时，运行期必被
    // `apply_layout_bindings` 烘成具体像素值而非 wrap_content；编译期测量按内容尺寸
    // 只是保守近似，不应报「wrap_content 父 × match_parent 子」的误警告
    // （如 layout_bind.ui 的 bound_box → bound_inner → color_label）。
    let inherited_bound = (
        bound_axis.0 || is_bound(parent, "width"),
        bound_axis.1 || is_bound(parent, "height"),
    );
    if matches!(child.attributes.get(dimension), Some(AttrValue::MatchParent) | Some(AttrValue::Weight(_))) {
        let axis_bound = if dimension == "width" { inherited_bound.0 } else { inherited_bound.1 };
        if !axis_bound {
            let site = match child
                .attributes
                .get("id")
                .or_else(|| child.attributes.get("name"))
            {
                Some(AttrValue::String(s)) if !s.is_empty() => format!("{}({s})", child.tag),
                _ => child.tag.clone(),
            };
            warn_wrap_pool_once(format!("{site}:{dimension}"));
        }
        return calculate_content_size_with_context_impl(
            child, dimension, available_width, available_height, inherited_bound,
        );
    }
    get_dimension(child, dimension, available_width, available_height)
}

/// 无宽高上下文的内容尺寸测量（向后兼容包装器）。
///
/// 两个上下文都传 0 ⇒ 换行档一律判为「无参照系、不换行」，退回单行累加口径（保守但绝不
/// 把盒子算小得离谱）。需要换行展开的调用方必须改走 [`content_size_with_context`]。
fn calculate_content_size(component: &Component, dimension: &str) -> f32 {
    calculate_content_size_with_context(component, dimension, 0.0, 0.0)
}

fn count_tree_nodes(component: &Component) -> usize {
    let mut count = 0;
    for child in &component.children {
        count += 1 + count_tree_nodes(child);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::tokenizer::parse_layout;
    // 只在测试里直接引用标记常量本体（运行侧一律走 [`cell_marker_of`]，不碰键名）：
    // 放在顶层 import 会让非 test 构建报 unused。
    use crate::tree::tokenizer::GRID_CELL_MARKER;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.5
    }

    fn layout_geom(n: &LayoutResult) -> (f32, f32, f32, f32) {
        (n.x, n.y, n.width, n.height)
    }

    /// Layout 方向判定的唯一权威 `flow_is_vertical`：direction 优先、tag 兜底、值域归一。
    /// 这条钉住"Layout 退化为 V/HLayout"的语义，locate 的 8 处判定全走它。
    #[test]
    fn flow_is_vertical_direction_precedence_and_aliases() {
        let mk = |tag: &str, dir: Option<&str>| {
            let mut c = Component::new(tag.to_string());
            if let Some(d) = dir {
                c.attributes.insert("direction".to_string(), AttrValue::String(d.to_string()));
            }
            c
        };
        // Layout 缺省纵向（等价 VLayout）；显式 direction 覆盖。
        assert!(flow_is_vertical(&mk("Layout", None)), "Layout 缺省纵向");
        assert!(flow_is_vertical(&mk("Layout", Some("vertical"))));
        assert!(flow_is_vertical(&mk("Layout", Some("v"))));
        assert!(!flow_is_vertical(&mk("Layout", Some("horizontal"))));
        assert!(!flow_is_vertical(&mk("Layout", Some("h"))));
        // 大小写 / 下划线归一，未知值回落 tag 缺省。
        assert!(!flow_is_vertical(&mk("Layout", Some(" HORIZONTAL "))));
        assert!(!flow_is_vertical(&mk("Layout", Some("HORIZONTAL"))), "大写归一");
        assert!(flow_is_vertical(&mk("Layout", Some("diagonal"))), "未知值回落缺省纵向");
        // VLayout/HLayout 保留 tag 语义，direction 显式写了也覆盖（向后兼容）。
        assert!(flow_is_vertical(&mk("VLayout", None)));
        assert!(!flow_is_vertical(&mk("HLayout", None)));
        assert!(!flow_is_vertical(&mk("VLayout", Some("horizontal"))), "VLayout 写 direction 也覆盖");
        assert!(flow_is_vertical(&mk("HLayout", Some("vertical"))));
        // 非流容器恒 false（调用方只应在 is_flow_container 为真时用，这里仅钉住兜底值）。
        assert!(!flow_is_vertical(&mk("FrameLayout", None)));
        // 白名单三兄弟。
        assert!(is_flow_container("Layout") && is_flow_container("VLayout") && is_flow_container("HLayout"));
        assert!(!is_flow_container("GridLayout") && !is_flow_container("Box"));
    }

    /// 集成：Layout 在两种 direction 下真实摆位方向相反——验证摆位循环走 flow_is_vertical，
    /// 不是只改了 wrap_content 估算。
    #[test]
    fn layout_direction_flips_child_placement_axis() {
        let place = |dir: &str| {
            let dsl = format!(
                "Window {{ width: 300 height: 200 \
                 Layout {{ direction: {} width: 300 height: 200 space: 0 \
                     Label {{ width: 100px height: 40px }} \
                     Label {{ width: 100px height: 40px }} \
                 }} \
                 }}",
                dir
            );
            let layouts = locate(&parse_layout(&dsl));
            let row = &layouts[0].children[0];
            (row.children[0].x, row.children[0].y, row.children[1].x, row.children[1].y)
        };
        let (hx0, hy0, hx1, hy1) = place("horizontal");
        assert!(approx_eq(hx1, hx0 + 100.0) && approx_eq(hy1, hy0), "横向：x 递增、y 不变");
        let (vx0, vy0, vx1, vy1) = place("vertical");
        assert!(approx_eq(vy1, vy0 + 40.0) && approx_eq(vx1, vx0), "纵向：y 递增、x 不变");
    }

    /// 集成：wrap_content 尺寸估算也走方向（主轴累加 / 交叉轴取最大），与摆位同源。
    #[test]
    fn layout_direction_flips_wrap_content_extent() {
        let size = |dir: &str| {
            let dsl = format!(
                "Window {{ width: 400 height: 400 \
                 Layout {{ direction: {} width: wrap_content height: wrap_content \
                     Label {{ width: 60px height: 30px }} \
                     Label {{ width: 60px height: 30px }} \
                 }} \
                 }}",
                dir
            );
            let layouts = locate(&parse_layout(&dsl));
            let row = &layouts[0].children[0];
            (row.width, row.height)
        };
        // 横向：宽沿主轴累加=120；高取子件最大=30（贴 50 下限⇒50）。
        let (hw, hh) = size("horizontal");
        assert!(approx_eq(hw, 120.0) && approx_eq(hh, 50.0), "横向：宽累加=120、高取最大贴50下限=50，got {hw}x{hh}");
        // 纵向：高沿主轴累加=60（>50 下限）；宽取最大=60。
        let (vw, vh) = size("vertical");
        assert!(approx_eq(vw, 60.0) && approx_eq(vh, 60.0), "纵向：宽取最大=60、高累加=60，got {vw}x{vh}");
    }

    /// P1-5：容器 `scale` 以容器左上角为基准缩放子树几何（位置/尺寸），容器自身占位盒不变；
    /// 命中索引基于同一份缩放后布局结果（命中区域与绘制区域一致）。
    #[test]
    fn p1_5_container_scale_scales_children_geometry_and_hit() {
        let make = |scale: &str| {
            let d = format!(
                r#"
Window {{
    width: 800
    height: 600
    VLayout {{
        x: 100
        y: 60
        width: 400
        height: 300
        {scale}
        Label {{
            width: 200
            height: 80
            text: "child"
        }}
    }}
}}
"#
            );
            parse_layout(&d)
        };
        let base_tree = make("");
        let base = locate(&base_tree);
        let scaled_tree = make("scale: 0.5");
        let scaled = locate(&scaled_tree);

        let (c0, c1) = (&base[0].children[0], &scaled[0].children[0]);
        // 容器自身占位盒不变（transform 不回流）
        assert!(approx_eq(c0.x, c1.x) && approx_eq(c0.y, c1.y), "容器位置不应变");
        assert!(approx_eq(c0.width, c1.width) && approx_eq(c0.height, c1.height), "容器自身盒不应变");

        let (orig_x, orig_y) = (c0.x, c0.y);
        let (b, s) = (&c0.children[0], &c1.children[0]);
        let expect_x = orig_x + (b.x - orig_x) * 0.5;
        let expect_y = orig_y + (b.y - orig_y) * 0.5;
        assert!(approx_eq(s.x, expect_x), "子件 x 应按 0.5 缩放: {} vs {}", s.x, expect_x);
        assert!(approx_eq(s.y, expect_y), "子件 y 应按 0.5 缩放: {} vs {}", s.y, expect_y);
        assert!(approx_eq(s.width, b.width * 0.5), "子件宽应缩放: {} vs {}", s.width, b.width * 0.5);
        assert!(approx_eq(s.height, b.height * 0.5), "子件高应缩放: {} vs {}", s.height, b.height * 0.5);

        // 命中与布局同口径：缩放后矩形中心命中子件；原未缩放矩形中心（已移出）不再命中子件
        use crate::tree::hitmap::hit_test;
        let cx = s.x + s.width / 2.0;
        let cy = s.y + s.height / 2.0;
        assert_eq!(hit_test(&scaled, cx, cy), Some(s.id), "缩放后中心应命中子件");
        let old_cx = b.x + b.width / 2.0;
        let old_cy = b.y + b.height / 2.0;
        assert_ne!(hit_test(&scaled, old_cx, old_cy), Some(s.id), "未缩放旧中心不应再命中子件");
    }

    /// P1-5：嵌套容器 `scale` 沿树连乘叠加。
    #[test]
    fn p1_5_nested_container_scale_multiplies() {
        let tree = parse_layout(
            r#"
Window {
    width: 800
    height: 600
    VLayout {
        x: 0
        y: 0
        width: 400
        height: 300
        scale: 2
        VLayout {
            x: 0
            y: 0
            width: 200
            height: 150
            scale: 0.5
            Label {
                width: 100
                height: 50
                text: "leaf"
            }
        }
    }
}
"#,
        );
        let layouts = locate(&tree);
        let outer = &layouts[0].children[0];
        let inner = &outer.children[0];
        let leaf = &inner.children[0];
        // 外层 scale=2：内层自身盒翻倍
        assert!(approx_eq(inner.width, 400.0), "inner width got {}", inner.width);
        assert!(approx_eq(inner.height, 300.0), "inner height got {}", inner.height);
        // 内层 scale=0.5 先缩 leaf，再由外层 ×2 放大 ⇒ 净倍率 1.0
        assert!(approx_eq(leaf.width, 100.0), "leaf width got {}", leaf.width);
        assert!(approx_eq(leaf.height, 50.0), "leaf height got {}", leaf.height);
    }

    /// P1-5：百分比 scale 与非法值回退（≤0 / 非数值 ⇒ 1.0，子树几何不变）。
    #[test]
    fn p1_5_scale_percent_and_invalid_fallback() {
        let make = |scale: &str| {
            let d = format!(
                r#"
Window {{
    width: 800
    height: 600
    VLayout {{
        width: 400
        height: 300
        {scale}
        Label {{
            width: 100
            height: 40
            text: "x"
        }}
    }}
}}
"#
            );
            let layouts = locate(&parse_layout(&d));
            layout_geom(&layouts[0].children[0].children[0])
        };
        let base = make("");
        let pct = make("scale: 150%");
        assert!(approx_eq(pct.2, base.2 * 1.5), "150% 应等价 1.5: {} vs {}", pct.2, base.2 * 1.5);
        assert!(approx_eq(pct.3, base.3 * 1.5), "150% 高应缩放: {} vs {}", pct.3, base.3 * 1.5);
        for bad in ["scale: 0", "scale: -2", "scale: \"oops\""] {
            let g = make(bad);
            assert!(approx_eq(g.2, base.2) && approx_eq(g.3, base.3), "非法 {bad} 应回退 1.0: {:?} vs {:?}", g, base);
        }
    }

    /// 真实件档 GridView：注入单元的矩形**只来自 `grid-cell` 字面量**，模板母版让位为零尺寸占位。
    /// 漏读 marker 的症状是「卡片建出来了却全叠在左上角」；在此重算行列则是「背景与内容错开一格」。
    #[test]
    fn grid_view_children_honour_the_baked_cell_marker() {
        let master = Component::new("GridItemLayout".to_string());
        let mut cell = Component::new("GridItemLayout".to_string());
        cell.attributes.insert(GRID_CELL_MARKER.to_string(), AttrValue::String("10,20,100,90".to_string()));
        let mut label = Component::new("Label".to_string());
        label.attributes.insert("height".to_string(), AttrValue::Number(20.0, Some("px".to_string())));
        cell.children.push(label);

        let mut grid = Component::new("GridView".to_string());
        grid.children.push(master);
        grid.children.push(cell);
        let mut window = Component::new("Window".to_string());
        window.attributes.insert("width".to_string(), AttrValue::Number(800.0, None));
        window.attributes.insert("height".to_string(), AttrValue::Number(600.0, None));
        window.children.push(grid);

        let layouts = locate(std::slice::from_ref(&window));
        let grid_layout = &layouts[0].children[0];
        assert_eq!(grid_layout.name, "GridView");
        assert_eq!(grid_layout.children.len(), 2, "母版与注入件都要有落位，保持与 children 1:1");
        assert_eq!(
            (grid_layout.children[0].width, grid_layout.children[0].height),
            (0.0, 0.0),
            "模板母版不该占位"
        );

        let injected = &grid_layout.children[1];
        assert!(approx_eq(injected.x, 10.0) && approx_eq(injected.y, 20.0), "注入单元未按 marker 落位: ({},{})", injected.x, injected.y);
        assert!(approx_eq(injected.width, 100.0) && approx_eq(injected.height, 90.0), "注入单元未按 marker 取尺寸: ({},{})", injected.width, injected.height);
        // 单元内部的子件以该矩形为容器继续摆位（真实件档要的就是这条链）
        assert_eq!(injected.children.len(), 1, "单元内子件应照常布局");
        assert!(approx_eq(injected.children[0].width, 100.0), "单元内子件应以单元宽为可用宽，got {}", injected.children[0].width);
    }

    /// 普通组件：width/height 百分比应以父（窗口）内容区为基准换算为像素。
    #[test]
    fn percent_dimension_resolves_against_parent() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Box {
        width: 50%
        height: 25%
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let window = &layouts[0];
        assert_eq!(window.name, "Window");
        let box_layout = &window.children[0];
        assert!(approx_eq(box_layout.width, 400.0), "expected 400 got {}", box_layout.width);
        assert!(approx_eq(box_layout.height, 150.0), "expected 150 got {}", box_layout.height);
    }

    /// 顺序流子件的百分比**只求解一次**。
    ///
    /// 父级摆放循环已按 DSL 声明把 `width: 50%` 换成槽位像素，子件自绘阶段必须直接用槽位。
    /// 改造前这里会把同一个百分数乘第二遍（槽位 400 → 又解 50% ⇒ 200）：父给的是半栏的位置，
    /// 控件却只画四分之一栏宽，右半边凭空留白，业务只能改写死像素绕过。
    /// 叠放主体（BoxLayout）同病同修。
    #[test]
    fn percent_slot_is_resolved_once() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    HLayout {
        width: match_parent
        height: 200
        Label {
            width: 50%
            height: 25%
        }
    }
    BoxLayout {
        width: match_parent
        height: 300
        Label {
            width: 25%
        }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let window = &layouts[0];

        let row = &window.children[0];
        assert_eq!(row.name, "HLayout");
        let flow_label = &row.children[0];
        // 槽位 = 800×50% = 400、200×25% = 50（改造前分别被二次乘算成 200 / 12.5）
        assert!(approx_eq(flow_label.width, 400.0), "expected slot 400 got {}", flow_label.width);
        assert!(approx_eq(flow_label.height, 50.0), "expected slot 50 got {}", flow_label.height);

        let box_node = &window.children[1];
        assert_eq!(box_node.name, "BoxLayout");
        let box_label = &box_node.children[0];
        assert!(approx_eq(box_label.width, 200.0), "expected slot 200 got {}", box_label.width);
    }

    /// 顺序流**主轴宽**的加权占位必须与纵轴同一套比例语义。
    ///
    /// 三栏 `width: 0` + `weight: 25/50/25`：改造前横轴算式是 `weight_available_width / total_weight_x`
    /// （**不乘子件自己的 weight**，且统计 pass 把 25/50/25 累加成 total=100），每栏只拿到行宽 1%，
    /// 既不等宽也不成比例；纵轴同名分支早就按 `w / total` 分配。本条把横轴对齐过去 ⇒ 25%/50%/25%。
    #[test]
    fn flow_main_axis_weight_is_proportional() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    HLayout {
        width: match_parent
        height: 100
        Label { width: 0 height: 40 weight: 25 }
        Label { width: 0 height: 40 weight: 50 }
        Label { width: 0 height: 40 weight: 25 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let row = &layouts[0].children[0];
        let widths: Vec<f32> = row.children.iter().map(|c| c.width).collect();
        assert_eq!(widths.len(), 3, "三栏都应建出布局");
        assert!(approx_eq(widths[0], 200.0), "25 权重应领 800 的 25%，got {}", widths[0]);
        assert!(approx_eq(widths[1], 400.0), "50 权重应领 800 的 50%，got {}", widths[1]);
        assert!(approx_eq(widths[2], 200.0), "25 权重应领 800 的 25%，got {}", widths[2]);

        // 落位跟随比例：第二栏起点 = 第一栏末点，三栏恰好铺满 800 无留白。
        assert!(approx_eq(row.children[1].x, 200.0), "第二栏应接在第一栏之后，got {}", row.children[1].x);
        assert!(approx_eq(row.children[2].x, 600.0), "第三栏应接在第二栏之后，got {}", row.children[2].x);
    }

    /// 未写 `weight` 属性时横轴加权分支的**槽位算式**必须逐位等于改造前（零回归护栏）。
    ///
    /// `total_weight_x` 里「无 `weight` 属性」按 1 计入，故这类件仍分得 `weight_available / total`。
    /// 但它自己的最终宽度仍是 `0` —— `locate_component` 的加权回收只认「带 `weight` 属性且宽为 0」
    /// 那档（改造前既有行为，本批一字未动），所以这里看的是**流位**（后继件的 `x`）而不是它的宽。
    /// 换句话说：这类写法会占住一份加权槽位却画不出内容，属既有的「轴语义混乱」形态之一，
    /// 的完整收敛要让 `width: 0` 无 `weight` 也落到比例语义，本批保守未做。
    #[test]
    fn flow_weight_without_weight_attr_keeps_legacy_division() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    HLayout {
        width: match_parent
        height: 100
        Label { width: 0 height: 40 }
        Label { width: 0 height: 40 weight: 2 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let row = &layouts[0].children[0];
        // total_weight_x = 1(无 weight 属性按 1 计) + 2 = 3 ⇒ 无属性件占 800/3 的流位
        assert!(approx_eq(row.children[0].width, 0.0), "无 weight 属性 + width: 0 仍为 0 宽（本批未动），got {}", row.children[0].width);
        assert!(approx_eq(row.children[1].x, 800.0 / 3.0), "无 weight 件的槽位仍应 800/3，got {}", row.children[1].x);
        // 带 `weight: 2` 的那件按 `w / total` 领两份 ⇒ 800×2/3
        assert!(approx_eq(row.children[1].width, 1600.0 / 3.0), "got {}", row.children[1].width);
    }

    /// advice §4.5 的溢出判据（纯函数档）：无参照系、非有限值与「一两个像素」的估宽误差都不该报。
    #[test]
    fn flow_overflow_gate_skips_unbounded_and_tiny_slips() {
        // 容器该轴无参照系（wrap_content / 未写）⇒ 直接不判，哪怕游标跑到很远
        assert_eq!(flow_overflow_over_main(900.0, 0.0), 0.0);
        assert_eq!(flow_overflow_over_main(900.0, -20.0), 0.0);
        // 启动期未定尺寸 / 折叠态的极小可用主轴不判稳态溢出（设计器首帧 30 / 78px 实测形状）
        assert_eq!(flow_overflow_over_main(201.0, 30.0), 0.0);
        assert_eq!(flow_overflow_over_main(786.0, 78.0), 0.0);
        assert_eq!(flow_overflow_over_main(201.0, MIN_OVERFLOW_AXIS), 105.0);
        // 刚好用满、以及没用到 ⇒ 不报
        assert_eq!(flow_overflow_over_main(200.0, 200.0), 0.0);
        assert_eq!(flow_overflow_over_main(160.0, 200.0), 0.0);
        // 容差下限 1px：`wrap_content` 子件的文字估宽误差、末件 space 累计都落在这一档里
        assert_eq!(flow_overflow_over_main(201.0, 200.0), 0.0);
        // 长容器按比例放宽到 2%：200 的 2% = 4 ⇒ 溢出 3 不报、溢出 10 才报
        assert_eq!(flow_overflow_over_main(203.0, 200.0), 0.0);
        assert_eq!(flow_overflow_over_main(210.0, 200.0), 10.0);
        // 大容器走比例档：1000 的 2% = 20 ⇒ 溢出 30 报、15 不报
        assert_eq!(flow_overflow_over_main(1030.0, 1000.0), 30.0);
        assert_eq!(flow_overflow_over_main(1015.0, 1000.0), 0.0);
        // 上游 NaN 传播 ⇒ 诊断通道不替几何错误背书
        assert_eq!(flow_overflow_over_main(f32::NAN, 200.0), 0.0);
        assert_eq!(flow_overflow_over_main(500.0, f32::NAN), 0.0);
    }

    /// 告警里的控件标识必须是人能认出来的「标签(id)」（advice §4.5 点名的就是「按控件 id」）。
    ///
    /// `Component::id` 是解析期计数器，重解一次就换值 —— 既认不出页面里的哪个控件，又会把去重表
    /// 撑成无界。所以这里只认 DSL 声明的 `id`/`name`，没写就退化成标签名。
    #[test]
    fn flow_overflow_site_label_prefers_dsl_id() {
        let mut with_id = Component::new("VLayout".to_string());
        with_id.attributes.insert("id".to_string(), AttrValue::String("card_list".to_string()));
        assert_eq!(component_site_label(&with_id), "VLayout(card_list)");

        // `name` 是 `id` 的别名出口，写哪个都能点名
        let mut with_name = Component::new("HLayout".to_string());
        with_name.attributes.insert("name".to_string(), AttrValue::String("toolbar".to_string()));
        assert_eq!(component_site_label(&with_name), "HLayout(toolbar)");

        // 没写 / 写了空串 ⇒ 只剩标签名（去重表因此仍是有界的，最坏每种标签一条）
        assert_eq!(component_site_label(&Component::new("Label".to_string())), "Label");
        let mut blank = Component::new("Label".to_string());
        blank.attributes.insert("id".to_string(), AttrValue::String(String::new()));
        assert_eq!(component_site_label(&blank), "Label");

        // 去重键按「站点 + 轴」分开：横纵两轴同时溢出要各报一条
        assert_eq!(flow_overflow_key(&with_id, true), "VLayout(card_list):height");
        assert_eq!(flow_overflow_key(&with_id, false), "VLayout(card_list):width");
    }

    /// 越界子件的登记（advice §4.5 的文案依据）：只记**首个**整件出界的，且不覆盖已记到的。
    #[test]
    fn flow_overflow_points_at_the_first_fully_outside_child() {
        let label = |id: &str| {
            let mut c = Component::new("Label".to_string());
            c.attributes.insert("id".to_string(), AttrValue::String(id.to_string()));
            c
        };
        let mut found = None;
        // 无参照系 ⇒ 永不点名
        note_flow_straggler(&mut found, 900.0, 0.0, &label("a"));
        assert_eq!(found, None);
        // 起点仍在框内
        note_flow_straggler(&mut found, 100.0, 200.0, &label("b"));
        assert_eq!(found, None);
        // 起点正好等于可用长度＝本件一格不剩 ⇒ 也算整件出界
        note_flow_straggler(&mut found, 200.0, 200.0, &label("c"));
        assert_eq!(found, Some("Label(c)".to_string()));
        // 已记过 ⇒ 后面的越界件不再覆盖（要的正是「从哪件开始掉的」）
        note_flow_straggler(&mut found, 400.0, 200.0, &label("d"));
        assert_eq!(found, Some("Label(c)".to_string()));
    }

    /// 溢出必须**落到日志出去**（advice §4.5 的本体：改造前是彻底静默、只能靠截图对眼）。
    ///
    /// 这里断言的是去重表的副作用而非日志文本 —— 仓库没有跨 crate 复用的 `tracing` 捕获工装，
    /// 而去重表恰好就是「这条告警有没有被真正登记」的唯一可观测出口。
    #[test]
    fn flow_overflow_names_the_container_that_overflows() {
        // 200 高的 VLayout 里塞 5 个 100 高的 Label ⇒ 游标跑到 500，溢出 300
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        id: "ov_flow_items"
        width: 400
        height: 200
        Label { height: 100 }
        Label { height: 100 }
        Label { height: 100 }
        Label { height: 100 }
        Label { height: 100 }
    }
}
"#;
        locate(&parse_layout(dsl));
        let table = FLOW_OVERFLOW_WARNED.read().unwrap_or_else(|p| p.into_inner());
        assert!(
            table.contains("VLayout(ov_flow_items):height"),
            "子件累计超出容器却没登记溢出告警，表内容: {table:?}"
        );
    }

    /// 没溢出就不许登记（advice §4.5 的零噪声护栏）：正常页面天天重排，误报会把真信号埋掉。
    #[test]
    fn flow_overflow_stays_silent_when_children_fit() {
        // 同轴同标签、只把件数减到放得下（2×80 = 160 ≤ 200）
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        id: "ov_flow_fit"
        width: 400
        height: 200
        Label { height: 80 }
        Label { height: 80 }
    }
}
"#;
        locate(&parse_layout(dsl));
        let table = FLOW_OVERFLOW_WARNED.read().unwrap_or_else(|p| p.into_inner());
        assert!(
            !table.contains("VLayout(ov_flow_fit):height"),
            "子件放得下却登记了溢出告警"
        );
    }

    /// `flex-wrap` 生效的容器不算溢出（advice §4.5 的闸门之一）：多出来的行是设计意图，不是事故。
    ///
    /// 摆放游标 `offset_y` 在换行档仍会一路累加到「所有件单行排完」的长度（那是既有口径，
    /// 只有 `actual_height` 改取末行终点），所以少了这道闸门，一个正常换行的九宫格页面
    /// 会被判成「纵向溢出」—— 本条钉住它不回归。
    #[test]
    fn flow_overflow_ignores_wrapped_containers() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        id: "ov_flow_wrap"
        width: 400
        height: 200
        flex-wrap: true
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
        Label { width: 100 height: 80 }
    }
}
"#;
        let tree = parse_layout(dsl);
        // 前置确认：换行确实生效（否则本条退化成「件太少没溢出」的假绿灯）
        let list = &tree[0].children[0];
        let flow = flow_children(list);
        assert!(
            flow_wrap_active(list, true, &flow, 200.0),
            "该 DSL 应命中换行档，否则本条断言没有意义"
        );
        locate(&tree);
        let table = FLOW_OVERFLOW_WARNED.read().unwrap_or_else(|p| p.into_inner());
        assert!(
            !table.contains("VLayout(ov_flow_wrap):height"),
            "换行容器按游标累加被判成溢出"
        );
    }

    /// 同一容器同一轴只登记一次，换轴/换容器则是各自独立的键（advice §4.5 的刷屏防护）。
    #[test]
    fn flow_overflow_dedups_per_container_and_axis() {
        let mut list = Component::new("VLayout".to_string());
        list.attributes.insert("id".to_string(), AttrValue::String("ov_flow_dedup".to_string()));
        let height_key = flow_overflow_key(&list, true);
        let width_key = flow_overflow_key(&list, false);
        let table = FLOW_OVERFLOW_WARNED.read().unwrap_or_else(|p| p.into_inner());
        assert!(!table.contains(&height_key) && !table.contains(&width_key), "用例键必须从干净开始");
        drop(table);

        warn_flow_overflow_once(&list, true, 500.0, 200.0, Some("Label".to_string()), false, &[]);
        warn_flow_overflow_once(&list, true, 900.0, 200.0, None, true, &[]);
        warn_flow_overflow_once(&list, false, 900.0, 200.0, None, true, &[]);
        let table = FLOW_OVERFLOW_WARNED.read().unwrap_or_else(|p| p.into_inner());
        assert!(table.contains(&height_key), "首次溢出必须登记");
        assert!(table.contains(&width_key), "另一轴的溢出是独立站点，不该被高度档吃掉");
    }

    /// advice §21：`shrink-overflow: true` 对定长子件按可用主轴等比收缩，消除溢出。
    #[test]
    fn shrink_overflow_scales_fixed_children_to_fit() {
        let dsl = r#"
            HLayout { width: 200 height: 40 shrink-overflow: true
                Label { width: 120 height: 30 }
                Label { width: 120 height: 30 }
            }
        "#;
        let comps = parse_layout(dsl);
        let r = locate(&comps);
        let kids = &r[0].children;
        assert!((kids[0].width - 100.0).abs() < 0.01, "120*200/240 应为 100，实际 {}", kids[0].width);
        assert!((kids[1].width - 100.0).abs() < 0.01);
        assert!(kids[1].x + kids[1].width <= 200.01, "收缩后不得溢出父容器");
        // 未声明 shrink-overflow 时保持原语义（逐位不变）
        let plain = r#"HLayout { width: 200 height: 40 Label { width: 120 height: 30 } Label { width: 120 height: 30 } }"#;
        let c2 = parse_layout(plain);
        let r2 = locate(&c2);
        assert_eq!(r2[0].children[0].width, 120.0);
    }

    /// 绑定文本 + `wrap_content`（ 短期档）。
    ///
    /// **兜底数值仍不变** —— 本金标直接 `locate(&parse_layout(dsl))`，不跑框架侧 `apply_layout_bindings` ⇒
    /// 传入的 DSL 树里 text 仍为 `Interpolation` ⇒ locate 侧看不到烘回来的 `AttrValue::String`，本帧依旧
    /// 落 100/80 常量兜底（与改造前逐字同）。 只改了告警口——候选集合内不再点名，本
    /// 金标断言的数值与 `is_bound_text_declared` 归类均不变（零回归）。候选接入后真测量见
    /// [`substitute_text_bakes_string_and_measures`]。
    #[test]
    fn bound_text_wrap_content_falls_back_and_is_recognized() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    HLayout {
        width: match_parent
        height: 100
        Label { text: {{name}} width: wrap_content height: 20 }
        Button { text: {{name}} width: wrap_content height: 20 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let row = &layouts[0].children[0];
        assert!(approx_eq(row.children[0].width, 100.0), "Label 兜底宽应不变，got {}", row.children[0].width);
        assert!(approx_eq(row.children[1].width, 80.0), "Button 兜底宽应不变，got {}", row.children[1].width);

        let bound = &parse_layout(dsl)[0].children[0].children[0];
        assert!(is_bound_text_declared(bound), "`text: {{name}}` 应判为绑定形态");

        let literal = &parse_layout("Window { Label { text: \"张三\" } }")[0].children[0];
        assert_eq!(literal.tag, "Label");
        assert!(!is_bound_text_declared(literal), "字面量文本不该被告警点名");

        let no_text = &parse_layout("Window { Label { width: wrap_content } }")[0].children[0];
        assert_eq!(no_text.tag, "Label");
        assert!(!is_bound_text_declared(no_text), "没写 text 更不该被告警点名");
    }

    /// 完整解的 locate 侧验证：一旦 `substitute_layout_attrs` 把绑定值烘成
    /// `AttrValue::String`，本函数就能走 `estimate_text_width` 真测——随字符数线性增长、
    /// 不再落 100px 兜底。与 `wrap_bound_text_candidate_tests` 成对：前者钉「能进通道」，
    /// 本条钉「进通道后真能测量」（两者合起来 = 完整链路，业务侧无需中间任何手动绕过）。
    #[test]
    fn substitute_text_bakes_string_and_measures() {
        // 同形于框架侧 substitute_layout_attrs 烘回后的形态：text 已为 String，width 仍 wrap_content
        let mk = |text: &str| {
            let mut c = crate::tree::tokenizer::Component::new("Label".to_string());
            c.attributes.insert("text".to_string(), AttrValue::String(text.to_string()));
            c.attributes.insert("width".to_string(), AttrValue::WrapContent);
            c.attributes.insert("font-size".to_string(), AttrValue::Number(14.0, Some("px".to_string())));
            c
        };
        // 30 个 ASCII 字 与 60 个 ASCII 字，均应超过旧 100px 兜底，且后者 > 前者（线性增长）
        let short = mk(&"a".repeat(30));
        let long = mk(&"a".repeat(60));
        let w_short = calculate_content_size_with_context(&short, "width", 0.0, 0.0);
        let w_long = calculate_content_size_with_context(&long, "width", 0.0, 0.0);
        assert!(w_short > 100.0, "烘成 String 后 30 字应超 100px 兜底，实得 {w_short}");
        assert!(w_long > 100.0, "烘成 String 后 60 字应超 100px 兜底，实得 {w_long}");
        assert!(w_long > w_short, "内容更长时应量得更宽（真测而非兜底），实得 short={w_short} long={w_long}");

        // 非候选（定宽）仍不受影响 ⇒ 零回归对照
        let mut fixed = mk("aaaa");
        fixed.attributes.insert("width".to_string(), AttrValue::Number(240.0, Some("px".to_string())));
        let locate_fixed = locate(&{
            let mut root = crate::tree::tokenizer::Component::new("Window".to_string());
            root.attributes.insert("width".to_string(), AttrValue::Number(800.0, Some("px".to_string())));
            root.attributes.insert("height".to_string(), AttrValue::Number(600.0, Some("px".to_string())));
            root.children.push(fixed);
            vec![root]
        });
        assert!(approx_eq(locate_fixed[0].children[0].width, 240.0), "定宽不受本批影响");
    }

    /// 浮层组件：百分比尺寸 + position 九宫格居中，坐标按 (父尺寸 - 子尺寸) / 2 计算。
    #[test]
    fn floating_percent_size_and_center_position() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Popup {
        position: center
        width: 50%
        height: 30%
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let window = &layouts[0];
        let popup = &window.children[0];
        assert_eq!(popup.name, "Popup");
        assert!(approx_eq(popup.width, 400.0), "expected 400 got {}", popup.width);
        assert!(approx_eq(popup.height, 180.0), "expected 180 got {}", popup.height);
        // center: x = (800-400)*0.5 = 200, y = (600-180)*0.5 = 210
        assert!(approx_eq(popup.x, 200.0), "expected x 200 got {}", popup.x);
        assert!(approx_eq(popup.y, 210.0), "expected y 210 got {}", popup.y);
    }

    /// 浮层位置词表：单轴词 top/bottom/left/right 等价于「该轴贴边 +
    /// 另一轴居中」；`custom` 必须吃显式 x/y（旧实现把它当未识别值 ⇒ 写了坐标却被居中）；
    /// 未识别取值仍回落 center（零回归），只是多一条去重告警。
    ///
    /// 参照系：Window 800×600、Dialog 400×300 ⇒ 居中 (200,150)。
    #[test]
    fn floating_position_vocabulary_single_axis_and_custom() {
        let dlg = |attrs: &str| {
            let dsl = format!(
                "Window {{ width: 800 height: 600 Dialog {{ width: 400 height: 300 {attrs} }} }}"
            );
            let layouts = locate(&parse_layout(&dsl));
            let d = &layouts[0].children[0];
            assert_eq!(d.name, "Dialog");
            (d.x, d.y)
        };

        // 默认（既不写 position 也不写 x/y）= center：业务无需手算居中坐标。
        assert_eq!(dlg(""), (200.0, 150.0), "Dialog 缺省应居中");
        assert_eq!(dlg("position: center"), (200.0, 150.0));
        // 单轴词：贴边轴取满余量、另一轴取半余量。
        assert_eq!(dlg("position: top"), (200.0, 0.0));
        assert_eq!(dlg("position: bottom"), (200.0, 300.0));
        assert_eq!(dlg("position: left"), (0.0, 150.0));
        assert_eq!(dlg("position: right"), (400.0, 150.0));
        // 组合词与大小写/下划线归一（既有九宫格口径不得漂移）。
        assert_eq!(dlg("position: top-center"), (200.0, 0.0));
        assert_eq!(dlg("position: BOTTOM_RIGHT"), (400.0, 300.0));
        assert_eq!(dlg("position: center_left"), (0.0, 150.0));
        // custom：显式 x/y 原样生效（保留精确摆放能力）。
        assert_eq!(dlg("position: custom x: 760 y: 400"), (760.0, 400.0));
        assert_eq!(dlg("position: manual x: 12 y: 34"), (12.0, 34.0));
        // 未写 position 但写了 x/y ⇒ 隐式 custom（改造前的既有行为，逐位不变）。
        assert_eq!(dlg("x: 760 y: 400"), (760.0, 400.0));
        // 写了 position 就压过 x/y（既有「设定则覆盖显式 x/y」口径）。
        assert_eq!(dlg("position: center x: 760 y: 400"), (200.0, 150.0));
        // 非法取值 ⇒ 告警一次 + 回落 center。
        assert_eq!(dlg("position: cenetr"), (200.0, 150.0));
    }

    /// `offset-x` / `offset-y`：在算出的落位**之后**平移原点，
    /// 不改尺寸；对 center / 单轴词 / custom 三条路径一致生效。未声明 ⇒ 0（零回归）。
    #[test]
    fn floating_offset_shifts_origin_only() {
        let dlg = |attrs: &str| {
            let dsl = format!(
                "Window {{ width: 800 height: 600 Dialog {{ width: 400 height: 300 {attrs} }} }}"
            );
            let layouts = locate(&parse_layout(&dsl));
            let d = &layouts[0].children[0];
            (d.x, d.y, d.width, d.height)
        };
        // center (200,150) + (10,-20) ⇒ (210,130)，尺寸不变。
        assert_eq!(dlg("position: center offset-x: 10 offset-y: -20"), (210.0, 130.0, 400.0, 300.0));
        // 缺省居中同样吃 offset（center 基础上微调）。
        assert_eq!(dlg("offset-y: 50"), (200.0, 200.0, 400.0, 300.0));
        // 单轴词：贴边轴也被 offset 推离边缘（微调语义一致，不做二次钳制）。
        assert_eq!(dlg("position: top offset-y: 8"), (200.0, 8.0, 400.0, 300.0));
        // custom：手写坐标 + offset。
        assert_eq!(dlg("position: custom x: 100 y: 200 offset-x: 5"), (105.0, 200.0, 400.0, 300.0));
        // 未声明 offset ⇒ 与不带该属性时逐位相同。
        assert_eq!(dlg("position: right"), dlg("position: right offset-x: 0 offset-y: 0"));
    }

    /// 除 Drawer 外，独立对话框 / 弹出框未写 position/x/y 时统一默认居中；
    /// 显式 x/y、position、offset 三条覆盖路径都不变。ContextMenu（光标锚点）与
    /// SpeedDial（右下角常驻 FAB）属锚定位，仍走各自原有落点。
    #[test]
    fn all_standalone_overlays_default_to_center_except_drawer() {
        let place = |tag: &str, attrs: &str| {
            let dsl = format!(
                "Window {{ width: 800 height: 600 {} {{ width: 400 height: 300 {} }} }}",
                tag, attrs
            );
            let layouts = locate(&parse_layout(&dsl));
            let d = &layouts[0].children[0];
            assert_eq!(d.name, tag);
            (d.x, d.y)
        };

        // 居中基准：(800-400)/2 = 200, (600-300)/2 = 150。
        for tag in ["Dialog", "Popup", "FileDialog", "MessageBox",
                    "ProgressDialog", "AnimalDialog", "FloatLayout"] {
            assert_eq!(place(tag, ""), (200.0, 150.0), "{} 缺省应居中", tag);
            // 显式 x/y 优先于默认居中（隐式 custom，逐位保留）。
            assert_eq!(place(tag, "x: 60 y: 90"), (60.0, 90.0), "{} 显式坐标应生效", tag);
            // position 压过 x/y，九宫格口径不变。
            assert_eq!(place(tag, "position: top x: 60 y: 90"), (200.0, 0.0),
                       "{} position 应覆盖 x/y", tag);
            // offset 在算定落位之后再平移。
            assert_eq!(place(tag, "offset-x: 10 offset-y: -20"), (210.0, 130.0),
                       "{} offset 应生效", tag);
        }

        // Drawer 在浮层分支之前就走贴边特例，不受居中名单影响。
        assert_ne!(place("Drawer", ""), (200.0, 150.0), "Drawer 应保持贴边");
        // 锚定位两件：右键菜单沿用 x/y、悬浮按钮仍落右下角。
        assert_eq!(place("ContextMenu", ""), (0.0, 0.0), "ContextMenu 仍按光标锚点");
        assert_eq!(place("SpeedDial", ""), (400.0, 300.0), "SpeedDial 仍落右下角");
    }

    /// Drawer 贴边定位：右抽屉全高、宽按百分比；下抽屉全宽、高按百分比。
    #[test]
    fn drawer_placement_pins_to_window_edges() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Drawer {
        placement: right
        width: 25%
    }
    Drawer {
        placement: bottom
        height: 40%
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let window = &layouts[0];
        let right = &window.children[0];
        assert_eq!(right.name, "Drawer");
        // 宽 = 800*25% = 200，全高，贴右缘
        assert!(approx_eq(right.width, 200.0), "expected 200 got {}", right.width);
        assert!(approx_eq(right.height, 600.0), "expected 600 got {}", right.height);
        assert!(approx_eq(right.x, 600.0), "expected x 600 got {}", right.x);
        assert!(approx_eq(right.y, 0.0), "expected y 0 got {}", right.y);
        let bottom = &window.children[1];
        // 高 = 600*40% = 240，全宽，贴下缘
        assert!(approx_eq(bottom.width, 800.0), "expected 800 got {}", bottom.width);
        assert!(approx_eq(bottom.height, 240.0), "expected 240 got {}", bottom.height);
        assert!(approx_eq(bottom.x, 0.0), "expected x 0 got {}", bottom.x);
        assert!(approx_eq(bottom.y, 360.0), "expected y 360 got {}", bottom.y);
    }

    /// 窗口层级/显示形式解析：默认 `normal`；合法枚举归一化（大小写 + 下划线 → 小写 kebab）；
    /// winit 0.30.13 未支持的层级值（如 floating）与非法显示形式均告警回退 `normal`。
    #[test]
    fn window_level_and_display_mode_parsing_and_fallback() {
        let cfg = |dsl: &str| WindowConfig::from_component(&parse_layout(dsl)[0]);

        // 未写 → 默认 normal（这是平台层回落旧 bool 的前提）。
        let d = cfg("Window { width: 800 height: 600 }");
        assert_eq!(d.window_level, "normal");
        assert_eq!(d.display_mode, "normal");

        // window-level 三档合法值原样归一。
        assert_eq!(cfg("Window { window-level: always-on-top }").window_level, "always-on-top");
        assert_eq!(cfg("Window { window-level: always-on-bottom }").window_level, "always-on-bottom");
        assert_eq!(cfg("Window { window-level: normal }").window_level, "normal");
        // 大小写 + 下划线归一化。
        assert_eq!(cfg("Window { window-level: Always_On-Top }").window_level, "always-on-top");
        // 未支持值（当前 winit 无 Floating 档）→ 告警并回退 normal。
        assert_eq!(cfg("Window { window-level: floating }").window_level, "normal");

        // display-mode 五档合法值。
        for m in ["normal", "centered", "maximized", "fullscreen", "minimized"] {
            assert_eq!(cfg(&format!("Window {{ display-mode: {m} }}")).display_mode, m);
        }
        // 非法值 → 告警并回退 normal。
        assert_eq!(cfg("Window { display-mode: nonsense }").display_mode, "normal");
    }

    /// 旧 bool 与 display-mode 并存：未写枚举（保持 normal）时，`maximized/fullscreen/always-on-top`
    /// 三个旧 bool 仍照常写入 config，交由平台层回落——这是零回归的关键不变式。
    #[test]
    fn window_legacy_bools_still_populate_config() {
        let c = WindowConfig::from_component(
            &parse_layout("Window { maximized: true fullscreen: true always-on-top: true }")[0],
        );
        assert!(c.maximized, "旧 maximized bool 应写入");
        assert!(c.fullscreen, "旧 fullscreen bool 应写入");
        assert!(c.always_on_top, "旧 always-on-top bool 应写入");
        // 未写新枚举 → 均保持 normal，平台层据此回落旧 bool。
        assert_eq!(c.display_mode, "normal");
        assert_eq!(c.window_level, "normal");
    }

    /// 常驻层开关：`persistent-layer` 三态解析 + `dialog` 别名 + 非法值告警回落。
    ///
    /// 「未写 ⇒ `None`」是本条的**零回归护栏**：既有 `.ui` 一行不改，门控仍完全走运行期那两张表，
    /// 判定结果与改造前逐位一致；只有显式写了开关的页面才会插到进程级名单之前。
    #[test]
    fn window_config_parses_persistent_layer_switch() {
        let cfg = |dsl: &str| WindowConfig::from_component(&parse_layout(dsl)[0]);

        // ① 未写 ⇒ None（`dialog: false` 也不该凭空产生声明）。
        assert_eq!(cfg("Window { width: 800 height: 600 }").persistent_layer, None);
        assert_eq!(cfg("Window { title: \"t\" dialog: false }").persistent_layer, None);

        // ② 关键字三档：大小写 / 下划线别名 / 引号写法都归一（`off`/`false` 与 `none` 同义）。
        assert_eq!(cfg("Window { persistent-layer: none }").persistent_layer, Some(false));
        assert_eq!(cfg("Window { persistent-layer: \"NONE\" }").persistent_layer, Some(false));
        assert_eq!(cfg("Window { persistent-layer: off }").persistent_layer, Some(false));
        assert_eq!(cfg("Window { persistent_layer: all }").persistent_layer, Some(true));
        assert_eq!(cfg("Window { persistent-layer: auto }").persistent_layer, None);
        assert_eq!(cfg("Window { persistent-layer: default }").persistent_layer, None);
        // 布尔写法直接透传（`false` 被词法给成 Bool，不走字符串分支）。
        assert_eq!(cfg("Window { persistent-layer: false }").persistent_layer, Some(false));
        assert_eq!(cfg("Window { persistent-layer: true }").persistent_layer, Some(true));

        // ③ 非法取值 ⇒ 告警后按「未声明」处理（不猜用户想写什么，与改造前一致）。
        assert_eq!(cfg("Window { persistent-layer: maybe }").persistent_layer, None);

        // ④ 别名 `dialog: true` ⇒ none；二者都写了时 `persistent-layer` 赢（更具体）。
        assert_eq!(cfg("Window { dialog: true }").persistent_layer, Some(false));
        assert_eq!(
            cfg("Window { dialog: true persistent-layer: all }").persistent_layer,
            Some(true),
            "persistent-layer 应压过 dialog 别名"
        );

        // ⑤ 新增字段不得扰动其它窗口属性解析（只多一段分派，不改既有路径）。
        let mixed = cfg("Window { title: \"对话框\"; width: 640; height: 480; persistent-layer: none }");
        assert_eq!(mixed.title, "对话框");
        assert_eq!((mixed.width, mixed.height), (640, 480));
        assert_eq!(mixed.persistent_layer, Some(false));
    }

    /// 常驻层显隐的**数据驱动绑定**：`rail-visible: {{表达式}}` 的解析口径。
    ///
    /// 「未写 ⇒ `None`」是本条的零回归护栏：既有 `.ui` 一行不改 ⇒ core 侧那条求值链根本不被触发。
    /// 入表文本一律带 `{{}}`——core 只保留「模板求值」这一个绑定出口，不在这里另开
    /// 第二条「裸字段名」判据，否则两处语义会随表达式能力演进而漂移。
    #[test]
    fn window_config_parses_rail_visible_binding() {
        let cfg = |dsl: &str| WindowConfig::from_component(&parse_layout(dsl)[0]);

        // ① 未写 ⇒ None（含只写了静态开关的页面）。
        assert_eq!(cfg("Window { width: 800 height: 600 }").rail_visible, None);
        assert_eq!(cfg("Window { persistent-layer: none }").rail_visible, None);

        // ② 纯字段与运算符表达式都归一成 `{{…}}`（词法两态 `Interpolation`/`Expression` 同路）。
        assert_eq!(cfg("Window { rail-visible: {{rows}} }").rail_visible.as_deref(), Some("{{rows}}"));
        assert_eq!(cfg("Window { rail-visible: {{ rows > 0 }} }").rail_visible.as_deref(), Some("{{rows > 0}}"));
        // 别名：下划线写法与全称写法同义。
        assert_eq!(cfg("Window { rail_visible: {{has_data}} }").rail_visible.as_deref(), Some("{{has_data}}"));
        assert_eq!(
            cfg("Window { persistent-layer-visible: {{rows}} }").rail_visible.as_deref(),
            Some("{{rows}}")
        );
        // 反引号模板：内含 `{{}}` 标记，交同一个子器处理，原样入表。
        assert_eq!(cfg("Window { rail-visible: `{{flag}}` }").rail_visible.as_deref(), Some("{{flag}}"));

        // ③ 字面量非法 ⇒ 告警后按未声明（静态取舍属上面的 `persistent-layer`，这里写了语义为空）。
        assert_eq!(cfg("Window { rail-visible: false }").rail_visible, None);
        assert_eq!(cfg("Window { rail-visible: \"rows\" }").rail_visible, None);

        // ④ 与静态开关正交：两者可同时声明（静态定基线、绑定驱动翻转），互不覆盖。
        let mixed = cfg("Window { persistent-layer: none rail-visible: {{rows}} }");
        assert_eq!(mixed.persistent_layer, Some(false));
        assert_eq!(mixed.rail_visible.as_deref(), Some("{{rows}}"));
    }

    /// 多行 Label（`multiline: true` + `width: match_parent` + `height: wrap_content`）的高度
    /// 必须由**可用宽度**决定行数：窄宽度行数多、宽宽度行数少；而无宽度上下文（`content_size`）
    /// 对 match_parent 宽度取不到像素宽会退化成单行——这正是自绘容器（ScrollView 内卡片描述）
    /// 此前丢弃 width 导致文字溢出卡片的根因，改走 [`content_size_with_width`] 传入落位宽度即修复。
    #[test]
    fn multiline_match_parent_label_height_is_width_aware() {
        let dsl = r#"
Window {
    width: 400
    height: 300
    VLayout {
        width: match_parent
        height: wrap_content
        Label {
            text: "这是一段需要换行的较长中文描述文本用来验证多行高度是否随可用宽度变化"
            font-size: 12px
            width: match_parent
            height: wrap_content
            multiline: true
        }
    }
}
"#;
        let tree = parse_layout(dsl);
        let label = &tree[0].children[0].children[0];
        assert_eq!(label.tag, "Label");
        // 窄盒(120) 折出的行数 明显多于 宽盒(1000)。
        let narrow = content_size_with_width(label, "height", 120.0);
        let wide = content_size_with_width(label, "height", 1000.0);
        assert!(narrow > wide, "窄宽度高度应大于宽宽度: narrow={narrow} wide={wide}");
        // 无宽度上下文（match_parent 取不到像素宽）退化为单行高度，应显著小于窄盒多行高度。
        let no_ctx = content_size(label, "height");
        assert!(narrow > no_ctx * 2.0, "match_parent 多行 Label 无宽度上下文会误判单行: narrow={narrow} no_ctx={no_ctx}");
    }

    /// 多行 Label 的 `wrap_content` 高度必须按 **`line-height`** 行高累加（与 label.rs
    /// `render_multiline`/`effective_line_height` 同源）：同一折行行数下，显式 `line-height: 32px`
    /// 的盒高应是缺省（自动 = font_size+4 = 16）的 2 倍。若估算侧漏读 line-height，两值会相等，
    /// 表现为「调了 line-height 但容器不跟着撑开」——正是本测试要拦的分叉。
    #[test]
    fn multiline_label_line_height_scales_wrap_content() {
        // 30 个全角汉字 → estimate_text_width = 30×12 = 360px，可用宽 200 → 稳定折成 2 行。
        let text = "中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文";
        let base_dsl = format!(
            "Window {{ width: 400 height: 300 VLayout {{ width: match_parent height: wrap_content \
             Label {{ text: \"{text}\" font-size: 12px width: match_parent height: wrap_content multiline: true }} }} }}"
        );
        let lh_dsl = format!(
            "Window {{ width: 400 height: 300 VLayout {{ width: match_parent height: wrap_content \
             Label {{ text: \"{text}\" font-size: 12px line-height: 32px width: match_parent height: wrap_content multiline: true }} }} }}"
        );
        let base_label = &parse_layout(&base_dsl)[0].children[0].children[0];
        let lh_label = &parse_layout(&lh_dsl)[0].children[0].children[0];

        let h_default = content_size_with_width(base_label, "height", 200.0);
        let h_big = content_size_with_width(lh_label, "height", 200.0);
        // 盒无 padding/margin → h = 行数 × 行高。缺省行高 = font_size+4 = 16，line-height = 32 = 2×16，
        // 同一折行行数下 h_big 恰为 h_default 的 2 倍。再加一道「多于一行」的下界，
        // 证明 line-height 漏读时两值会相等（分叉），从而拦住渲染侧与估算侧不同源。
        assert!(h_default > 16.0, "应折成多行（盒高 > 单行 16），实得 {h_default}");
        assert!(approx_eq(h_big, h_default * 2.0), "line-height 应把盒高线性放大 2 倍: {h_big} vs {h_default}");
    }

    /// 通用 `hidden: true` 语义（类比 CSS display:none）：命中组件从布局移除、不占空间，
    /// 兄弟自动补位；同时仍在布局树中推入零尺寸空占位，保持与组件树 1:1 索引对齐。
    #[test]
    fn hidden_component_collapses_and_reflows_siblings() {
        let dsl = r#"
Window {
    width: 200
    height: 600
    VLayout {
        width: 200
        height: 400
        space: 10
        Label {
            width: 200
            height: 100
        }
        Label {
            width: 200
            height: 100
            hidden: true
        }
        Label {
            width: 200
            height: 100
        }
    }
}
"#;
        let tree = parse_layout(dsl);
        let layouts = locate(&tree);
        let vlayout = &layouts[0].children[0];
        assert_eq!(vlayout.name, "VLayout");
        // 三个子件仍逐项对齐（hidden 不删条目，只推零尺寸占位）。
        assert_eq!(vlayout.children.len(), 3, "hidden 节点应保留占位以维持 zip 对齐");
        let a = &vlayout.children[0];
        let b = &vlayout.children[1];
        let c = &vlayout.children[2];
        // 中间 hidden 组件零尺寸、无子项。
        assert!(approx_eq(b.width, 0.0), "hidden width 应为 0，实得 {}", b.width);
        assert!(approx_eq(b.height, 0.0), "hidden height 应为 0，实得 {}", b.height);
        assert!(b.children.is_empty(), "hidden 不应带子布局");
        // 第三个补位到紧邻第二个可见项之后：间距 = 一项高(100)+space(10)=110，
        // 而非两项(220)，证明 hidden 不占据流式空间。
        let gap = c.y - a.y;
        assert!(approx_eq(gap, 110.0), "兄弟补位后间距应≈110，实得 {}", gap);
    }

    ///  叠放容器布局侧半程：`StackLayout` 路由到 box 主体（子件叠放同一区域、
    /// 按 h-align/v-align 落位），而非当前页在构建期已由 core 侧 `fold_stack_layouts` 折叠成
    /// `hidden`——本用例以「已折叠后的形态」（当前页无 hidden、其余页 `hidden: true`）直接验布局：
    /// 当前页拿到真实矩形、非当前页零尺寸空占位（不进布局）。折叠本身的正确性另由 core 侧
    /// `widget_factory.rs` 的 `stack_layout_*` 系列金标钉住。
    #[test]
    fn stack_layout_routes_to_box_with_hidden_pages() {
        let dsl = r#"
Window {
    width: 200
    height: 600
    StackLayout {
        width: 200
        height: 400
        Label { width: 100 height: 100 text: "page0" }
        Label { width: 100 height: 100 hidden: true text: "page1" }
        Label { width: 100 height: 100 hidden: true text: "page2" }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let stack = &layouts[0].children[0];
        assert_eq!(stack.name, "StackLayout");
        assert_eq!(stack.children.len(), 3, "三项 zip 对齐保留");
        // 当前页（未 hidden）按 box 叠放拿到真实尺寸。
        let cur = &stack.children[0];
        assert!(approx_eq(cur.width, 100.0), "当前页应正常叠放，实得 {}", cur.width);
        assert!(approx_eq(cur.height, 100.0), "当前页高 100，实得 {}", cur.height);
        // 非当前页（已折叠为 hidden）零尺寸、无子布局——即「不进布局」。
        for idx in [1usize, 2] {
            let off = &stack.children[idx];
            assert!(approx_eq(off.width, 0.0), "非当前页 width 应 0，实得 {}", off.width);
            assert!(approx_eq(off.height, 0.0), "非当前页 height 应 0，实得 {}", off.height);
            assert!(off.children.is_empty(), "非当前页不带子布局");
        }
    }

    /// Table 的 `height: wrap_content`：表高 = 表头高 + 行数 × 行高。
    /// 行数取 `item-count`（运行时由 `WidgetFactory::apply_table_content_height` 写回）；
    /// 数据不够一页时表高随之收缩，溢出没了就自然无纵向滚动条。
    #[test]
    fn table_wrap_content_height_is_header_plus_rows() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 800
        height: 600
        Table {
            width: 800
            height: wrap_content
            row-height: 40
            header-height: 50
            item-count: 3
            Column { field: "a" title: "A" width: 120 }
            Column { field: "b" title: "B" width: 180 }
        }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0].children[0];
        assert_eq!(table.name, "Table");
        // 50(表头) + 3 × 40 = 170
        assert!(approx_eq(table.height, 170.0), "expected 170 got {}", table.height);
    }

    /// 行间距（`row-gap`）计入 `wrap_content` 的自然高度：只加在行与行之间，末行之后不留，
    /// 与 List / Table 的绘制口径同源（否则自适应的表/列表会矮掉每个缝隙那么多）。
    #[test]
    fn wrap_content_height_includes_row_gap_between_rows_only() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 800
        height: 600
        Table {
            width: 800
            height: wrap_content
            row-height: 40
            header-height: 50
            row-gap: 10
            item-count: 3
            Column { field: "a" title: "A" width: 120 }
        }
        List {
            width: 800
            height: wrap_content
            item-count: 3
            row-gap: 10
        }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0].children[0];
        // 50(表头) + 3×40 + 2×10 = 190
        assert!(approx_eq(table.height, 190.0), "expected 190 got {}", table.height);
        let list = &layouts[0].children[0].children[1];
        // 默认行高 50：3×50 + 2×10 = 170（末行之后不再补 10）
        assert!(approx_eq(list.height, 170.0), "expected 170 got {}", list.height);
    }

    /// 行数缺省（数据绑定尚未回填）时只给表头高，不凭空撑开页面。
    #[test]
    fn table_wrap_content_height_without_rows_keeps_header_only() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Table {
        width: 800
        height: wrap_content
        Column { field: "a" title: "A" width: 120 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0];
        // 默认表头高 30，行数 0
        assert!(approx_eq(table.height, 30.0), "expected 30 got {}", table.height);
    }

    /// Table 的 `width: wrap_content`：列为各 Column 声明宽之和，无 Column 时退回 200。
    #[test]
    fn table_wrap_content_width_sums_columns() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Table {
        width: wrap_content
        height: 200
        Column { field: "a" title: "A" width: 120 }
        Column { field: "b" title: "B" width: 180 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let table = &layouts[0].children[0];
        assert!(approx_eq(table.width, 300.0), "expected 300 got {}", table.width);
    }

    /// Switch 启用内联文字（`inline-text`）后，胶囊即布局盒，`wrap_content` 必须按文字撑开，
    /// 否则渲染侧会把「完整展示多个内容」误当溢出截断、且兄弟件会与胶囊重叠。
    /// 口径：字宽(8×14=112) + 滑块直径(22-4=18) + 呼吸与估算余量(24) → 明显大于历史缺省 100。
    #[test]
    fn switch_wrap_content_width_fits_inline_text() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    HLayout {
        width: 800
        height: 100
        space: 20
        Switch {
            inline-text: true
            active-text: "完整展示多个内容"
            inactive-text: "否"
            width: wrap_content
            height: wrap_content
        }
        Label { text: "后" width: 40 height: 20 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let sw = &layouts[0].children[0].children[0];
        assert_eq!(sw.name, "Switch");
        assert!(sw.width > 150.0, "内联文字 Switch 的 wrap_content 盒宽应被撑开, got {}", sw.width);
        // 盒高 = 胶囊高 = font_size + 上下呼吸(8) = 22，且两态取较长者故切换不跳宽
        assert!(approx_eq(sw.height, 22.0), "expected 22 got {}", sw.height);
        // 兄弟件确实排在撑开之后的位置，证明布局侧占位与渲染侧一致
        let sib = &layouts[0].children[0].children[1];
        let right = sw.x + sw.width;
        assert!(sib.x >= right - 0.5, "兄弟应从胶囊右缘排开: sib.x={} sw.right={}", sib.x, right);
    }

    /// 零回归：未启用内联文字时，Switch 的 `wrap_content` 仍是历史缺省 100 / 50，
    /// 文字（若有）画在胶囊外部、不参与盒尺寸估算。
    #[test]
    fn switch_wrap_content_without_inline_text_keeps_legacy_default() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    Switch {
        active-text: "开"
        inactive-text: "关"
        width: wrap_content
        height: wrap_content
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let sw = &layouts[0].children[0];
        assert!(approx_eq(sw.width, 100.0), "expected 100 got {}", sw.width);
        assert!(approx_eq(sw.height, 50.0), "expected 50 got {}", sw.height);
    }

    // ----------  `gravity` / `align` 双轴复合快捷写法 ----------

    /// 词法边界（放开后）：`|` 现已进入主词法器——裸写 `gravity: left|bottom` 被
    /// `PipeIdent` 规则整体取最长匹配、吞成一个 Ident，下游按单值解析为 `AttrValue::String("left|bottom")`，
    /// **与引号版产出同一形态** ⇒ gravity / justify 消费口零改动即生效。
    ///
    /// 本条现钉的是「裸写 == 引号写」这一**等价性**（两档都真把两轴钉到左下、逐位一致），
    /// 取代 G7 之前「裸写退化为不生效多值、必须加引号」的旧结论。
    #[test]
    fn composite_gravity_value_bare_form_takes_effect() {
        // 判据 1：未识别字符不得再打死解析 ⇒ 这里**不加** catch_unwind。
        let bare = parse_layout("Window { BoxLayout { Label { gravity: left|bottom } } }");
        let gravity = &bare[0].children[0].children[0].attributes["gravity"];
        assert!(
            matches!(gravity, crate::tree::tokenizer::AttrValue::String(s) if s == "left|bottom"),
            "G7 后裸写组合值应整体识别为单值 String，实际={gravity:?}"
        );

        // 引号版仍是同一 String 形态（零回归）。
        let quoted = parse_layout("Window { BoxLayout { Label { gravity: \"left|bottom\" } } }");
        let qg = &quoted[0].children[0].children[0].attributes["gravity"];
        assert!(
            matches!(qg, crate::tree::tokenizer::AttrValue::String(s) if s == "left|bottom"),
            "引号组合值仍须解析为单值 String，实际={qg:?}"
        );

        // 裸写与引号写在**布局效果**上逐位一致（都落 left|bottom）：容器 gravity: center、子件把两轴改判到左下。
        let base = r#"Window { width: 200 height: 200 BoxLayout { width: 200 height: 100 gravity: center"#;
        let got_bare = first_child(&format!("{base} Label {{ width: 40 height: 20 gravity: left|bottom }} }} }}"));
        let got_quoted = first_child(&format!("{base} Label {{ width: 40 height: 20 gravity: \"left|bottom\" }} }} }}"));
        assert!(
            approx_eq(got_bare.x, 0.0) && approx_eq(got_bare.y, 80.0),
            "裸写 left|bottom 应把水平钉到 left、垂直钉到 bottom, got=({}, {})",
            got_bare.x, got_bare.y
        );
        assert!(
            approx_eq(got_bare.x, got_quoted.x) && approx_eq(got_bare.y, got_quoted.y),
            "裸写与引号写效果必须逐位一致: bare=({}, {}) quoted=({}, {})",
            got_bare.x, got_bare.y, got_quoted.x, got_quoted.y
        );

        // 单个方位词裸写仍合法（与 h-align: center 同），且 `|` 两侧带空格会打断整体匹配（需用引号版）。
        let single = parse_layout("Window { BoxLayout { Label { gravity: bottom } } }");
        assert!(
            matches!(&single[0].children[0].children[0].attributes["gravity"],
                crate::tree::tokenizer::AttrValue::String(s) if s == "bottom"),
            "单个方位词裸写应解析为单值 String"
        );
    }

    /// 取「Window → 第一个子容器 → 第一个子件」的布局结果（对齐类用例的公共入口）。
    fn first_child(dsl: &str) -> LayoutResult {
        locate(&parse_layout(dsl))[0].children[0].children[0].clone()
    }

    /// `gravity` 与 `align` 同义，且等价于 `h-align: center` + `v-align: center` 的合写：
    /// 叠放容器（BoxLayout）可用区 200×100、子件 40×20 → 居中落位 (80, 40)。
    /// 两个名字都必须真实生效——它们此前只在 `UNIVERSAL_ATTRS` 里空登记、全仓零消费点，
    /// 写了不报错也完全不响，正是  要修的那类误导用户的缺陷。
    #[test]
    fn gravity_and_align_are_synonymous_two_axis_shorthands() {
        let expected = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 h-align: center v-align: center }
} }"#);
        for key in ["gravity", "align"] {
            let got = first_child(&format!(
                "Window {{ width: 200 height: 200 BoxLayout {{ width: 200 height: 100 \
                 Label {{ width: 40 height: 20 {key}: center }} }} }}"
            ));
            assert!(approx_eq(got.x, expected.x) && approx_eq(got.y, expected.y),
                "{key}: center 应等价于 h-align/v-align 合写: got=({}, {}) expected=({}, {})",
                got.x, got.y, expected.x, expected.y);
        }
        assert!(approx_eq(expected.x, 80.0) && approx_eq(expected.y, 40.0),
            "居中基准本身要成立: got=({}, {})", expected.x, expected.y);
    }

    /// 简写的**单轴**语义：只写一个方位词时另一轴保持「未声明」，继续回落容器默认，
    /// 绝不把另一轴强行拽回 left/top。组合值 `"left|bottom"` 则逐轴各定其一。
    #[test]
    fn gravity_single_token_leaves_other_axis_to_container_default() {
        // 容器定水平（right），子件只定垂直（bottom）→ 水平沿用容器、垂直被子件覆盖。
        let mixed = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100 h-align: right
    Label { width: 40 height: 20 gravity: bottom }
} }"#);
        assert!(approx_eq(mixed.x, 160.0), "水平应沿用容器 h-align: right, got {}", mixed.x);
        assert!(approx_eq(mixed.y, 80.0), "垂直应被子件 gravity: bottom 覆盖, got {}", mixed.y);

        // 容器 gravity: center 定双轴，子件组合值把两轴都改判到左下。
        let composed = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100 gravity: center
    Label { width: 40 height: 20 gravity: "left|bottom" }
} }"#);
        assert!(approx_eq(composed.x, 0.0), "\"left|bottom\" 应把水平钉到 left, got {}", composed.x);
        assert!(approx_eq(composed.y, 80.0), "\"left|bottom\" 应把垂直钉到 bottom, got {}", composed.y);

        // 显式 `h-align` 优先级高于简写：简写不得反向覆盖定形写法。
        let explicit_wins = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 gravity: "left|bottom" h-align: right }
} }"#);
        assert!(approx_eq(explicit_wins.x, 160.0), "显式 h-align 应压过 gravity, got {}", explicit_wins.x);
        assert!(approx_eq(explicit_wins.y, 80.0), "未被子件显式声明的垂直轴仍走简写, got {}", explicit_wins.y);
    }

    /// 零回归：不认识方位词（`Gravity::None`）时按「该轴未声明」逐级回落，不猜方位；
    /// 完全不写对齐时 BoxLayout 仍是历史左上角。
    #[test]
    fn unknown_gravity_token_falls_back_and_default_stays_top_left() {
        let bogus = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 gravity: middle }
} }"#);
        assert!(approx_eq(bogus.x, 0.0) && approx_eq(bogus.y, 0.0),
            "不可识别的词应逐级回落到缺省左上角: got=({}, {})", bogus.x, bogus.y);
        let plain = first_child(r#"
Window { width: 200 height: 200 BoxLayout { width: 200 height: 100
    Label { width: 40 height: 20 }
} }"#);
        assert!(approx_eq(plain.x, 0.0) && approx_eq(plain.y, 0.0),
            "未声明时应逐位保持既有左上角: got=({}, {})", plain.x, plain.y);
    }

    // ----------  `justify-content` 主轴剩余空间分布 ----------

    /// 顺序流容器 200×400、三个 200×100 子件、`space` 缺省 → 已用 300、余量 100。
    /// 逐档核对分布口径（`center` 用裸词、其余带引号，两种写法都要吃得下）。
    #[test]
    fn justify_content_distributes_main_axis_free_space() {
        fn ys(justify: &str) -> Vec<f32> {
            let extra = if justify.is_empty() {
                String::new()
            } else {
                format!(" justify-content: {}", justify)
            };
            let dsl = format!(
                "Window {{ width: 200 height: 600 VLayout {{ width: 200 height: 400{extra} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 100 }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| c.y).collect()
        }

        let start = ys("");
        assert!(approx_eq(start[0], 0.0) && approx_eq(start[1], 100.0) && approx_eq(start[2], 200.0),
            "未声明必须逐位维持既有顺序流: {:?}", start);

        let end = ys("\"end\"");
        assert!(approx_eq(end[0], 100.0) && approx_eq(end[2], 300.0),
            "end 应整体贴主轴末端: {:?}", end);

        let center = ys("center");
        assert!(approx_eq(center[0], 50.0) && approx_eq(center[2], 250.0),
            "center 应整体居中（上下各留 50）: {:?}", center);

        let between = ys("\"space-between\"");
        assert!(approx_eq(between[0], 0.0) && approx_eq(between[1], 150.0) && approx_eq(between[2], 300.0),
            "space-between 首末贴边、缝宽 100/2=50: {:?}", between);

        let around = ys("\"space-around\"");
        assert!(approx_eq(around[0], 100.0 / 3.0 / 2.0)
            && approx_eq(around[1], 150.0)
            && approx_eq(around[2], 300.0 - 100.0 / 3.0 / 2.0),
            "space-around 每侧半缝（缝宽 100/3）: {:?}", around);

        let evenly = ys("\"space-evenly\"");
        assert!(approx_eq(evenly[0], 25.0) && approx_eq(evenly[1], 150.0) && approx_eq(evenly[2], 275.0),
            "space-evenly 含两端 4 缝等宽 100/4=25: {:?}", evenly);
    }

    /// 边界一：内容溢出（`slack` 为负）时钳 0，绝不把内容往回推成重叠。
    #[test]
    fn justify_content_clamps_negative_slack_on_overflow() {
        fn ys(height: &str, justify: &str) -> Vec<f32> {
            let dsl = format!(
                "Window {{ width: 200 height: 600 VLayout {{ width: 200 height: {height}{justify} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 100 }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| c.y).collect()
        }
        // 容器高 150 < 两件合计 200 → slack = -50，钳 0，`end` 与缺省逐位相同。
        let plain = ys("150", "");
        let end = ys("150", " justify-content: \"end\"");
        assert!(approx_eq(end[0], plain[0]) && approx_eq(end[1], plain[1]),
            "内容溢出时不得回推造成重叠: plain={:?} end={:?}", plain, end);
    }

    /// 边界二：主轴 `weight` 已把余量吃满时，`justify-content` 不改变落位。
    ///
    /// 注：此例中 `slack` 本就是 0（权重分配恰好填满可用高），故断言的是**结果**不位移，
    /// 并**不能**区分代码里 `main_weight == 0` 那道守卫与 `slack > 0.0` 钳位谁先短路——
    /// 该守卫是按「权重与分布互斥」的规则加的纵深防御，此处只锁住用户可见的行为。
    #[test]
    fn justify_content_does_not_shift_when_main_axis_weight_fills_space() {
        fn ys(justify: &str) -> Vec<f32> {
            let dsl = format!(
                "Window {{ width: 200 height: 600 VLayout {{ width: 200 height: 400{justify} \
                 Label {{ width: 200 height: 100 }} \
                 Label {{ width: 200 height: 0 weight: 1 }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| c.y).collect()
        }
        let plain = ys("");
        let end = ys(" justify-content: \"end\"");
        assert_eq!(plain.len(), 2, "两个流式子件都应落位");
        assert!(approx_eq(plain[1], 100.0), "weight 子件应紧随其后: {:?}", plain);
        assert!(approx_eq(end[0], plain[0]) && approx_eq(end[1], plain[1]),
            "主轴被权重占满时不得再分布: plain={:?} end={:?}", plain, end);
    }

    /// 平移必须**递归**到子树：`LayoutResult` 存绝对坐标，只动容器会把内容留在原地。
    #[test]
    fn justify_content_translates_the_whole_subtree() {
        let dsl = r#"
Window { width: 200 height: 600 VLayout { width: 200 height: 400 justify-content: center
    BoxLayout { width: 200 height: 100
        Label { width: 40 height: 20 }
    }
} }"#;
        let outer = &locate(&parse_layout(dsl))[0].children[0].children[0];
        // 单件已用 100、可用 400 → slack 300，center 前置 150。
        assert!(approx_eq(outer.y, 150.0), "容器应被整体下移 150, got {}", outer.y);
        let inner = &outer.children[0];
        assert!(approx_eq(inner.y, outer.y), "子件必须随子树一起平移: inner={} outer={}", inner.y, outer.y);
    }

    // ----------  `flex-wrap` 换行 ----------

    /// **判据 3 的联合断言**（一条测试同时钉住行数、每行 y、`wrap_content` 容器高）：
    /// 400 宽容器 + 5 枚 100×40 固定子件 + `space: 10` ⇒ 第 1 行放得下 3 枚（0/110/220）、
    /// 第 2 行 2 枚，行高 40、行间用 `space` 缺省 ⇒ 第二行 y = 50，容器 `wrap_content` 高 = 90。
    ///
    /// 为什么必须三者一起断言：只测排布等于没测 —— 本条立项的根因就是「排布循环拆了行、
    /// 而容器尺寸估算仍按单行」，盒子矮于内容，多出来的行溢出背景压住下一个兄弟件。
    /// 末行底边 `y + height` 恰等于容器高，就是两侧同用一份 [`flow_wrap_plan`] 的证据。
    #[test]
    fn flex_wrap_rows_line_offsets_and_wrap_content_height_agree() {
        let dsl = "Window { width: 400 height: 600 HLayout { width: 400 height: wrap_content \
            flex-wrap: true space: 10 \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } } }";
        let rows = &locate(&parse_layout(dsl))[0].children[0];
        let cells = &rows.children;
        assert_eq!(cells.len(), 5, "五枚子件都应落位");

        // ① 行数 = 2： distinct 的 y 只有两档。
        let mut distinct_y: Vec<f32> = cells.iter().map(|c| c.y).fold(Vec::new(), |mut acc, y| {
            if !acc.iter().any(|&a| approx_eq(a, y)) { acc.push(y); }
            acc
        });
        distinct_y.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(distinct_y.len(), 2, "应拆成 2 行, 实得 y={:?}", distinct_y);
        assert!(approx_eq(distinct_y[0], 0.0) && approx_eq(distinct_y[1], 50.0),
            "第二行 y 应为「行高 40 + 行间 space 10」= 50, 实得 {:?}", distinct_y);

        // ② 每行的主轴起点：行首归零，第二行不是第一行的延续。
        let want = [(0.0, 0.0), (110.0, 0.0), (220.0, 0.0), (0.0, 50.0), (110.0, 50.0)];
        for (i, (wx, wy)) in want.iter().enumerate() {
            assert!(approx_eq(cells[i].x, *wx) && approx_eq(cells[i].y, *wy),
                "第 {i} 件落位漂移: got=({},{}) want=({},{})", cells[i].x, cells[i].y, wx, wy);
        }

        // ③ 容器 `wrap_content` 高必须按行数展开（单行口径只会给 50 的兜底）。
        assert!(approx_eq(rows.height, 90.0),
            "盒高应为两行合计 40+10+40=90, 实得 {}", rows.height);
        let last_row_bottom = cells[4].y + cells[4].height;
        assert!(approx_eq(last_row_bottom, rows.height),
            "末行底边必须等于容器高（估算与摆放同源的直接证据）: 底边={} 盒高={}", last_row_bottom, rows.height);
    }

    /// 换行的三条互斥面（定案）都**静默退回单行**，且退化结果与改造前逐位一致：
    /// ① 子件把尺寸交给权重；② 子件写 `match_parent`；③ 容器主轴本身 `wrap_content`（无参照系）。
    /// 另加第四档：没写 `flex-wrap` ⇒ 同一份声明必须与既有的单行累加完全相同。
    #[test]
    fn flex_wrap_degrades_to_single_row_on_every_conflict() {
        // 公共夹具：400 宽容器 + 4 枚子件，末尾那枚的尺寸写法由 `tail` 决定。
        fn layout(tail: &str, wrap: &str, container_width: &str) -> (Vec<(f32, f32)>, f32) {
            let dsl = format!(
                "Window {{ width: 400 height: 600 HLayout {{ width: {container_width} height: wrap_content \
                 {wrap} space: 10 \
                 Label {{ width: 100 height: 40 }} \
                 Label {{ width: 100 height: 40 }} \
                 Label {{ width: 100 height: 40 }} \
                 Label {{ width: 100 height: 40 }} \
                 {tail} }} }}"
            );
            let rows = &locate(&parse_layout(&dsl))[0].children[0];
            (
                rows.children.iter().map(|c| (c.x, c.y)).collect(),
                rows.height,
            )
        }
        let plain = layout("Label { width: 100 height: 40 }", "", "400");
        // 4 枚 100 + 3 条缝 10 = 430 > 400，但没声明 flex-wrap ⇒ 照旧溢出单行（改造前行为）。
        assert!(plain.0.iter().all(|&(_, y)| approx_eq(y, 0.0)),
            "未声明 flex-wrap 必须逐位保持单行累加: {:?}", plain.0);
        assert!(approx_eq(plain.0[3].0, 330.0), "第四件应仍接在游标上: {:?}", plain.0);

        // ① 末件带权重 ⇒ 整个容器不换行（v1 不做每行二次权重池）。
        let weighted = layout("Label { width: 0 height: 40 weight: 1 }", "flex-wrap: true", "400");
        assert!(weighted.0.iter().all(|&(_, y)| approx_eq(y, 0.0)),
            "子件用 weight 时 flex-wrap 应整体不生效: {:?}", weighted.0);

        // ② 末件 `match_parent` ⇒ 同样互斥。
        let stretched = layout("Label { width: match_parent height: 40 }", "flex-wrap: true", "400");
        assert!(stretched.0.iter().all(|&(_, y)| approx_eq(y, 0.0)),
            "子件用 match_parent 时 flex-wrap 应整体不生效: {:?}", stretched.0);

        // ③ 容器主轴 `wrap_content` ⇒ 主轴无界，无从判定「放不下」。
        //    注：`width: wrap_content` 会让盒宽按单行累加（430），故这里只断言行数未展开。
        let unbounded = layout("Label { width: 100 height: 40 }", "flex-wrap: true", "wrap_content");
        assert!(unbounded.0.iter().all(|&(_, y)| approx_eq(y, 0.0)),
            "容器主轴 wrap_content 时不得换行: {:?}", unbounded.0);
        assert!(approx_eq(unbounded.1, plain.1),
            "不换行时盒高必须与改造前的单行口径同值: wrap={:?} plain={:?}", unbounded.1, plain.1);
    }

    /// `line-spacing` 与 `space` 各管一件事：`space` 是行内相邻两件的缝，`line-spacing` 是行间缝；
    /// 未写 `line-spacing` 才回落 `space`（见 [`line_spacing`]）。同时钉住**逐行** `justify-content`
    /// （CSS 语义：每行用自己的余量、件序从该行 0 起算）。
    #[test]
    fn flex_wrap_line_spacing_is_independent_and_justify_is_per_line() {
        let dsl = "Window { width: 400 height: 600 HLayout { width: 400 height: wrap_content \
            flex-wrap: true space: 10 line-spacing: 20 justify-content: \"space-between\" \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } } }";
        let rows = &locate(&parse_layout(dsl))[0].children[0];
        let cells = &rows.children;

        // 行间距 20 覆盖 `space` 10 ⇒ 第二行 y = 40 + 20 = 60；盒高 = 40 + 20 + 40 = 100。
        assert!(approx_eq(cells[3].y, 60.0), "行间应用 line-spacing: got {}", cells[3].y);
        assert!(approx_eq(rows.height, 100.0), "盒高应按 line-spacing 展开: got {}", rows.height);

        // 第 1 行 3 件：已用 320、余量 80、2 缝 ⇒ x = 0 / 150 / 300。
        assert!(approx_eq(cells[0].x, 0.0) && approx_eq(cells[1].x, 150.0) && approx_eq(cells[2].x, 300.0),
            "第 1 行应按自身余量 space-between: got={:?}", cells.iter().take(3).map(|c| c.x).collect::<Vec<_>>());
        // 第 2 行 2 件：已用 210、余量 190、1 缝 ⇒ x = 0 / 300（两行末件右缘对齐）。
        assert!(approx_eq(cells[3].x, 0.0) && approx_eq(cells[4].x, 300.0),
            "第 2 行必须独立分布（不是接着第 1 行的件序）: got={:?}", cells.iter().skip(3).map(|c| c.x).collect::<Vec<_>>());
    }

    /// 纵向流的换行在视觉上是**分列**：主轴 Y 有界 ⇒ 拆列，交叉轴 X 累加；
    /// 容器 `wrap_content` 宽同样按列数展开（估算侧走 [`calculate_content_size_with_context`]
    /// 新透传的 `available_height`，缺了它就只能按单列估）。
    #[test]
    fn flex_wrap_in_vlayout_flows_into_columns() {
        let dsl = "Window { width: 400 height: 600 VLayout { width: wrap_content height: 200 \
            flex-wrap: true space: 10 \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } \
            Label { width: 100 height: 40 } } }";
        let cols = &locate(&parse_layout(dsl))[0].children[0];
        let cells = &cols.children;

        // 200 高放 4 列量：4×40 + 3×10 = 190 ≤ 200，第 5 件（200+40）放不下 ⇒ 另起一列。
        let want = [(0.0, 0.0), (0.0, 50.0), (0.0, 100.0), (0.0, 150.0), (110.0, 0.0)];
        for (i, (wx, wy)) in want.iter().enumerate() {
            assert!(approx_eq(cells[i].x, *wx) && approx_eq(cells[i].y, *wy),
                "第 {i} 件落位漂移: got=({},{}) want=({},{})", cells[i].x, cells[i].y, wx, wy);
        }
        // 列展开后盒宽 = 100 + 10 + 100 = 210（单列口径只会有 100）。
        assert!(approx_eq(cols.width, 210.0),
            "wrap_content 宽应随列数展开: got {}", cols.width);
        let last_col_right = cells[4].x + cells[4].width;
        assert!(approx_eq(last_col_right, cols.width),
            "末列右缘必须等于容器宽（估算与摆放同源）: 右缘={} 盒宽={}", last_col_right, cols.width);
    }

    /// 纯算式侧的断行规则（定案）：**单项超宽不强行拆** —— 一行只有这件时无论如何都留下
    /// （CSS `min-content` 口径），否则一个比容器还宽的子件会被切成碎片。
    #[test]
    fn flow_wrap_plan_keeps_oversized_item_on_its_own_line() {
        let items = [(120.0, 40.0, 0.0), (500.0, 40.0, 0.0), (100.0, 40.0, 0.0)];
        let plan = flow_wrap_plan(&items, 400.0, 10.0);
        assert_eq!(plan[0].line, 0, "第 1 件正常入第 1 行");
        assert_eq!(plan[1].line, 1, "超宽件另起一行（不拆）");
        assert!(approx_eq(plan[1].main_start, 0.0), "行首主轴起点必须归零: got {}", plan[1].main_start);
        assert_eq!(plan[2].line, 2, "超宽件后面的件另起第三行，不与它同行");
        assert!(approx_eq(plan[2].line_cross_start, 100.0),
            "行起点 = 前两行行高 40+40 + 一条行间距 10: got {}", plan[2].line_cross_start);
        // `main_available <= 0` ⇒ 无从判定，全部单行（估算侧无参照系时的退化档）。
        let flat = flow_wrap_plan(&items, 0.0, 10.0);
        assert!(flat.iter().all(|p| p.line == 0), "无界 ⇒ 恒单行: {:?}", flat.iter().map(|p| p.line).collect::<Vec<_>>());
    }

    // ----------  `GridLayout` 四项增强 ----------
    //
    // 判据 1（零回归主判据）的**无头侧对照**：先把改造前 `calculate_grid_layout` 的等分落位
    // 钉成基线，四项增强落地后本条必须逐位不变——新属性的缺省值就等于当前行为。
    // 容差取 0.01（比全文件通用的 `approx_eq` 紧 50 倍），足以咬住行数列反推的任何漂移。
    #[test]
    fn grid_equal_cell_placement_is_pinned_as_g3_baseline() {
        // ① 3 列 / space 10 / 7 枚 match_parent 子件，无 rows：
        //    cell = (320-20)/3 = 100 宽、(220-20)/ceil(7/3)=200/3 高，步距 110 × 76.667。
        let mut dsl = String::from(
            "Window { width: 320 height: 220 GridLayout { width: 320 height: 220 columns: 3 space: 10",
        );
        for _ in 0..7 {
            dsl.push_str(" Label { width: match_parent height: match_parent }");
        }
        dsl.push_str(" } }");
        let cells = &locate(&parse_layout(&dsl))[0].children[0].children;
        assert_eq!(cells.len(), 7, "七枚子件都应落位");
        let want: [(f32, f32); 7] = [
            (0.0, 0.0), (110.0, 0.0), (220.0, 0.0),
            (0.0, 76.6667), (110.0, 76.6667), (220.0, 76.6667),
            (0.0, 153.3333),
        ];
        for (i, (wx, wy)) in want.iter().enumerate() {
            assert!((cells[i].x - wx).abs() < 0.01 && (cells[i].y - wy).abs() < 0.01,
                "cell {i} 落位漂移: got=({},{}) want=({},{})", cells[i].x, cells[i].y, wx, wy);
            assert!((cells[i].width - 100.0).abs() < 0.01
                && (cells[i].height - 200.0 / 3.0).abs() < 0.01,
                "cell {i} 尺寸漂移: got={}x{}", cells[i].width, cells[i].height);
        }

        // ② 显式 `rows` 是硬规定：2 列 4 行、只 4 枚子件（占满 2 行），行高仍按 4 行等分。
        let dsl_rows = "Window { width: 200 height: 200 GridLayout { width: 200 height: 200 \
            columns: 2 rows: 4 \
            Label { width: match_parent height: match_parent } \
            Label { width: match_parent height: match_parent } \
            Label { width: match_parent height: match_parent } \
            Label { width: match_parent height: match_parent } } }";
        let got = &locate(&parse_layout(dsl_rows))[0].children[0].children;
        assert!((got[0].width - 100.0).abs() < 0.01 && (got[0].height - 50.0).abs() < 0.01,
            "显式 rows 下行高应仍按 rows 等分: got={}x{}", got[0].width, got[0].height);
        assert!((got[2].x - 0.0).abs() < 0.01 && (got[2].y - 50.0).abs() < 0.01,
            "第 3 件应落在第 2 行第 1 列: got=({},{})", got[2].x, got[2].y);
    }

    /// 判据 4（跨格）：`col-span: 2` 的格子宽 == **两列宽 + 1×space**；`row-span: 2` 同理。
    /// 顺带钉住两条本轮定案的语义：占位用**密集 first-fit**（span 让出的空洞会被后续件回填），
    /// 以及**跨格不得越出容器内容区**（行数由占位结果反推，故 cell_height 会自动收窄）——
    /// 这正是本批「越界绘制 ⇒ 全量重绘」判据在布局侧的等价形态。
    #[test]
    fn grid_col_span_merges_cells_by_two_tracks_plus_one_space() {
        let dsl = r#"
Window { width: 320 height: 220
    GridLayout { width: 320 height: 220 columns: 3 space: 10
        Label { width: match_parent height: match_parent col-span: 2 }
        Label { width: match_parent height: match_parent }
        Label { width: match_parent height: match_parent }
        Label { width: match_parent height: match_parent row-span: 2 }
    }
}
"#;
        let cells = &locate(&parse_layout(dsl))[0].children[0].children;
        assert_eq!(cells.len(), 4);

        let cell_w = (320.0 - 2.0 * 10.0) / 3.0; // 100
        let cell_h = (220.0 - 2.0 * 10.0) / 3.0; // 占位实际用了 3 行 ⇒ 66.667
        assert!((cells[0].width - (2.0 * cell_w + 10.0)).abs() < 0.01,
            "col-span: 2 的格宽应为「两列宽 + 1×space」, got {}", cells[0].width);
        assert!((cells[3].height - (2.0 * cell_h + 10.0)).abs() < 0.01,
            "row-span: 2 的格高应为「两行高 + 1×space」, got {}", cells[3].height);

        // 落位：A 占 (0,0..1)，B 回填 (0,2)，C 落 (1,0)，D 落 (1,1) 跨到第 3 行。
        assert!((cells[0].x - 0.0).abs() < 0.01 && (cells[0].y - 0.0).abs() < 0.01, "A: {:?}", (cells[0].x, cells[0].y));
        assert!((cells[1].x - 220.0).abs() < 0.01 && (cells[1].y - 0.0).abs() < 0.01,
            "B 应密集回填到第 1 行第 3 列: {:?}", (cells[1].x, cells[1].y));
        assert!((cells[2].x - 0.0).abs() < 0.01 && (cells[2].y - (cell_h + 10.0)).abs() < 0.01,
            "C 应落在第 2 行第 1 列: {:?}", (cells[2].x, cells[2].y));
        assert!((cells[3].x - 110.0).abs() < 0.01 && (cells[3].y - (cell_h + 10.0)).abs() < 0.01,
            "D 应落在第 2 行第 2 列: {:?}", (cells[3].x, cells[3].y));

        // 越界面：四件的右/下缘都不得越过容器内容区（0..320 × 0..220）。
        for (i, c) in cells.iter().enumerate() {
            assert!(c.x >= -0.01 && c.x + c.width <= 320.0 + 0.01, "cell {i} 横向越界: x={} w={}", c.x, c.width);
            assert!(c.y >= -0.01 && c.y + c.height <= 220.0 + 0.01, "cell {i} 纵向越界: y={} h={}", c.y, c.height);
        }
    }

    /// 判据 4（列优先）：`flow: column` 只改**候选扫描序**——先把一列填满再进下一列，
    /// 用的还是同一批等分格子（占用坐标集合与 row 完全相同），因此行列推导、`space`、
    /// 等分尺寸一概不变。
    #[test]
    fn grid_flow_column_fills_one_lane_before_the_next() {
        fn placed(flow: &str) -> Vec<(f32, f32)> {
            let extra = if flow.is_empty() { String::new() } else { format!(" flow: {}", flow) };
            let mut dsl = format!(
                "Window {{ width: 300 height: 200 GridLayout {{ width: 300 height: 200 columns: 3{extra}"
            );
            for _ in 0..6 {
                dsl.push_str(" Label { width: match_parent height: match_parent }");
            }
            dsl.push_str(" } }");
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| (c.x, c.y)).collect()
        }

        let row = placed("");
        let col = placed("column");
        assert_eq!(row.len(), 6);
        // row-major（缺省）逐位仍是既有的 idx/cols：三列两行。
        assert_eq!(row, vec![
            (0.0, 0.0), (100.0, 0.0), (200.0, 0.0),
            (0.0, 100.0), (100.0, 100.0), (200.0, 100.0),
        ], "缺省流式必须逐位等于既有 row-major");
        // column-major：每件先填满第 0 列（2 行泳道 = ceil(6/3)），再进第 1 列。
        assert_eq!(col, vec![
            (0.0, 0.0), (0.0, 100.0), (100.0, 0.0),
            (100.0, 100.0), (200.0, 0.0), (200.0, 100.0),
        ], "flow: column 应按列自上而下填: {:?}", col);

        // 集合相同 ⇒ 换序没换形状（等分尺寸与轨道数都没被动过）。
        let mut a = row.clone();
        let mut b = col.clone();
        a.sort_by(|x, y| x.partial_cmp(y).unwrap());
        b.sort_by(|x, y| x.partial_cmp(y).unwrap());
        assert_eq!(a, b, "两种 flow 占用同一批格子");
    }

    /// 判据 4（响应式列数）：`auto-fit` + `min-cell-width` 在容器宽三档取值下列数正确，
    /// 且**任何退化都不产生 0 列**（`cell_width` 拿 cols 当除数，0 列即 NaN/Inf）。
    #[test]
    fn grid_auto_fit_derives_column_count_without_zero_division() {
        // 返回「用了几列」+「单格宽」：列数 = 首行去重后的 x 个数。
        fn fit(width: &str, min: &str, auto: &str) -> (usize, f32) {
            let mut dsl = format!(
                "Window {{ width: 900 height: 400 GridLayout {{ width: {width} height: 200 space: 10 \
                 auto-fit: {auto} min-cell-width: {min}"
            );
            for _ in 0..8 {
                dsl.push_str(" Label { width: match_parent height: match_parent }");
            }
            dsl.push_str(" } }");
            let cells = &locate(&parse_layout(&dsl))[0].children[0].children;
            let mut xs: Vec<f32> = cells.iter().map(|c| c.x).collect();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
            (xs.len(), cells[0].width)
        }

        // 三档容器宽（space 10 / min 100）：n ≤ floor((W + 10) / 110)
        let (cols300, w300) = fit("300px", "100px", "true");
        assert_eq!(cols300, 2, "300px 只能塞 2 列: got width={w300}");
        assert!(w300 >= 100.0 - 0.01 && (w300 - (300.0 - 10.0) / 2.0).abs() < 0.01,
            "2 列应等分 300: got {w300}");

        let (cols500, w500) = fit("500px", "100px", "true");
        assert_eq!(cols500, 4, "500px 应 4 列: got width={w500}");
        assert!((w500 - (500.0 - 30.0) / 4.0).abs() < 0.01, "4 列等分: got {w500}");

        let (cols800, w800) = fit("800px", "100px", "true");
        assert_eq!(cols800, 7, "800px 应 7 列（8 件里只用 7 列、余 1 件换行）: got width={w800}");
        assert!((w800 - (800.0 - 60.0) / 7.0).abs() < 0.01, "7 列等分: got {w800}");

        // 退化一：容器窄到塞不下一列 ⇒ 仍取 1 列，除数恒 ≥ 1。
        let (cols50, w50) = fit("50px", "100px", "true");
        assert_eq!(cols50, 1, "窄容器必须退化单列而不是 0 列: got width={w50}");
        // 退化二：min-cell-width 写 0（漏写基准）⇒ 视同未声明 auto-fit，走既有推导。
        let (cols_zero_min, _) = fit("500px", "0px", "true");
        assert_eq!(cols_zero_min, 8, "min 为 0 时应等同未写 auto-fit（8 件排 1 行）");
        // 退化三：auto-fit 关掉时 min-cell-width 必须完全不起作用。
        let (cols_off, _) = fit("500px", "100px", "false");
        assert_eq!(cols_off, 8, "auto-fit: false 时 min-cell-width 应被忽略");
        // 退化四：容器宽 0（可用宽 ≤ 0）⇒ 单列且尺寸有限，绝不出现 NaN/Inf。
        let (cols0, w0) = fit("0px", "100px", "true");
        assert_eq!(cols0, 1, "零宽容器也必须 1 列");
        assert!(w0.is_finite(), "cell_width 不得是 NaN/Inf: {w0}");
    }

    /// 单元格内对齐：复用 BoxLayout 的同一套回落出口，因此「同一块格子」里 grid 与 box
    /// 的落位必须逐位相同；未声明时恒为左上角、`match_parent` 子件的位移恒为 0
    /// （减法与 `calculate_position_and_size` 同序，连浮点尾数都不产生）。
    #[test]
    fn grid_cell_alignment_shares_the_box_fallback_and_defaults_to_top_left() {
        fn cells(decl: &str) -> Vec<(f32, f32, f32, f32)> {
            let dsl = format!(
                "Window {{ width: 300 height: 200 GridLayout {{ width: 300 height: 200 columns: 3 space: 0 \
                 Label {{ width: 40 height: 20 {decl} }} \
                 Label {{ width: 40 height: 20 {decl} }} \
                 Label {{ width: 40 height: 20 {decl} }} }} }}"
            );
            locate(&parse_layout(&dsl))[0].children[0].children
                .iter().map(|c| (c.x, c.y, c.width, c.height)).collect()
        }

        // 格子 100×200，子件 40×20 ⇒ 余量 (60, 180)。
        let plain = cells("");
        assert_eq!(plain[0], (0.0, 0.0, 40.0, 20.0), "未声明必须仍是格子左上角: {:?}", plain[0]);
        assert_eq!(plain[2].0, 200.0, "第 3 件的格起点不得被改造扰动");

        let centered = cells("h-align: center v-align: center");
        assert!((centered[0].0 - 30.0).abs() < 0.01 && (centered[0].1 - 90.0).abs() < 0.01,
            "居中应各补一半余量: {:?}", centered[0]);
        assert!((centered[1].0 - 130.0).abs() < 0.01, "平移量按格起点叠加: {:?}", centered[1]);

        // 同一块 100×200 的区域交给 BoxLayout 居中，落位必须一致（同一出口、不造第二套词汇）。
        let boxed = {
            let dsl = "Window { width: 100 height: 200 BoxLayout { width: 100 height: 200 \
                Label { width: 40 height: 20 h-align: center v-align: center } } }";
            let c = &locate(&parse_layout(dsl))[0].children[0].children[0];
            (c.x, c.y)
        };
        assert!((boxed.0 - centered[0].0).abs() < 0.01 && (boxed.1 - centered[0].1).abs() < 0.01,
            "grid 单元格内对齐应与 box 同口径: box={:?} grid={:?}", boxed, (centered[0].0, centered[0].1));

        // `gravity` 简写与容器级默认都在同一回落链上。
        let br = cells("gravity: \"right|bottom\"");
        assert!((br[0].0 - 60.0).abs() < 0.01 && (br[0].1 - 180.0).abs() < 0.01,
            "gravity 组合值应把子件钉到格子右下: {:?}", br[0]);
        let container_default = {
            let dsl = "Window { width: 300 height: 200 GridLayout { width: 300 height: 200 columns: 3 \
                space: 0 h-align: center \
                Label { width: 40 height: 20 } \
                Label { width: 40 height: 20 h-align: left } } }";
            let c = &locate(&parse_layout(dsl))[0].children[0].children;
            (c[0].x, c[1].x)
        };
        assert!((container_default.0 - 30.0).abs() < 0.01, "容器 h-align 应作整格缺省: {:?}", container_default);
        assert!((container_default.1 - 100.0).abs() < 0.01, "子件显式 h-align 应压过容器默认: {:?}", container_default);

        // `match_parent` 子件：格子被填满 ⇒ 余量恒 0 ⇒ 声明了对齐也不位移（零回归来源）。
        let stretched = {
            let dsl = "Window { width: 300 height: 200 GridLayout { width: 300 height: 200 columns: 3 space: 0 \
                Label { width: match_parent height: match_parent h-align: right v-align: bottom } } }";
            let c = &locate(&parse_layout(dsl))[0].children[0].children[0];
            (c.x, c.y, c.width, c.height)
        };
        assert_eq!(stretched, (0.0, 0.0, 100.0, 200.0), "match_parent 无余量可分，必须逐位不变: {:?}", stretched);
    }

    /// 启动窗内容视图登记的 `ui_name` 必须是来源 `.ui` 名，不是窗口标题。
    /// [`WindowDefinition::view_ui_name`] 是各平台建窗时取这个名字的唯一出口，故在此钉住三条口径。
    #[test]
    fn window_definition_ui_name_prefers_source_over_title() {
        // 一份 DSL 开两窗（多窗根）：两条定义都要能拿到同一个来源名。
        let dsl = "Window { title: \"心电信息管理系统\" width: 400 height: 300 Label { text: \"a\" } } \
                   Window { title: \"关于\" width: 200 height: 120 Label { text: \"b\" } }";
        let mut defs = locate_multi_window(&parse_layout(dsl)).windows;
        assert_eq!(defs.len(), 2, "两个 Window 根应解析出两条窗口定义");
        // 解析侧无从知道「哪个文件」，故产出时恒为空；空时回落标题 = 旧口径，
        // 让尚未被启动链路（各平台 `load_ui`）盖印的调用点行为不变（零回归护栏）。
        assert!(defs[0].ui_name.is_empty(), "locate 侧不得凭空猜测来源名");
        assert_eq!(defs[0].view_ui_name(), "心电信息管理系统");

        for d in &mut defs {
            d.ui_name = "ui/login".to_string();
        }
        // 盖印后：`.ui` 名压过标题（常驻层名单 / get_id_by_ui_name 等均按它比对），标题只留给 view_name。
        assert_eq!(defs[0].view_ui_name(), "ui/login");
        assert_eq!(defs[1].view_ui_name(), "ui/login", "同文件的第二扇窗也应拿到同一个来源名");
        assert_eq!(defs[1].config.title, "关于", "盖印不得改写标题");
    }

    /// `wrap_content` 容器**不得**被子件的 `match_parent` 顶到「写死的可用尺寸」。
    ///
    /// 金标症状（申请单详情窗 520x430）：标题行 `HLayout{ height: wrap_content }` 内含
    /// `Label{ height: match_parent }` ⇒ 测量期拿到随手写死的 800×600，行盒高算成 600、
    /// Label 落位 `h=600`，同列后续数据行全部落到 y=676~837 ⇒ 窗外，窗内只看得见标题与关闭按钮。
    #[test]
    fn wrap_content_box_is_not_blown_up_by_match_parent_child() {
        let dsl = r#"Window {
            width: 520
            height: 430
            VLayout {
                width: match_parent
                height: match_parent
                padding: 16
                space: 8
                HLayout {
                    width: match_parent
                    height: wrap_content
                    Label { id: "m57title" text: "申请单" height: match_parent }
                    Button { id: "m57close" text: "关闭" width: 64px height: 28px }
                }
                Label { id: "m57r1" text: "患者：张三" height: 20px }
                Label { id: "m57r2" text: "住院号：0001" height: 20px }
            }
        }"#;
        let tree = parse_layout(dsl);

        // ① 测量侧：行盒高只能由内容定（此处 = 子件最大高 28 再贴既有 50 下限），绝不能是 600/430。
        let row = &tree[0].children[0].children[0];
        assert_eq!(row.tag, "HLayout");
        let measured = calculate_content_size_with_context(row, "height", 520.0, 430.0);
        assert!(
            (50.0..100.0).contains(&measured),
            "wrap_content 行盒高应贴内容（带 50 下限），实测 {measured}：{row:?}"
        );
        // 满铺子件不贡献可用尺寸 ⇒ 父盒测量结果与可用高大小无关（旧口径下这里会跟着变 600→900）。
        assert_eq!(
            measured,
            calculate_content_size_with_context(row, "height", 1200.0, 900.0),
            "「父靠子撑、子又靠父铺」必须选一边，不得随上下文漂移"
        );

        // ② 落位侧：整列必须落在 430 高窗内（旧口径下第一行数据就到 y=624）。
        let win = &locate(&tree)[0];
        let col = &win.children[0];
        let (row_l, _r1, r2) = (&col.children[0], &col.children[1], &col.children[2]);
        assert!(row_l.height < 100.0, "行盒落位高 {}", row_l.height);
        assert!(r2.y + r2.height <= 430.0, "数据行出窗：r2 y={} h={}", r2.y, r2.height);
        // 行内的 `match_parent` 子件仍按父盒（已由内容定下）铺满 ⇒ 落位语义零回归。
        assert!(
            (row_l.children[0].height - row_l.height).abs() < 0.5,
            "标题 Label 应铺满行盒：盒高 {} 件高 {}",
            row_l.height,
            row_l.children[0].height
        );
    }

    ///  零回归护栏：定高容器内的 `match_parent` 子件照旧铺满；
    /// 而百分比子件在 `wrap_content` 测量期要用**真实**可用宽折算，不再是写死的 800。
    #[test]
    fn wrap_content_measurement_uses_real_available_context() {
        // 定高容器（HLayout 高 100）：子件 `height: match_parent` 仍得 100。
        let fixed = r#"Window { width: 400 height: 300 HLayout { width: match_parent height: 100px Label { text: "x" height: match_parent } } }"#;
        let box_layout = &locate(&parse_layout(fixed))[0].children[0];
        assert!(approx_eq(box_layout.height, 100.0), "容器高应贴声明: {}", box_layout.height);
        assert!(approx_eq(box_layout.children[0].height, 100.0), "定高容器内的满铺子件应铺满: {}", box_layout.children[0].height);

        // 百分比：可用宽 520 ⇒ 50% = 260（旧口径按写死的 800 折成 400）。
        let pct = parse_layout(r#"HLayout { width: wrap_content Label { text: "x" width: 50% } }"#);
        let got = calculate_content_size_with_context(&pct[0], "width", 520.0, 430.0);
        assert!(approx_eq(got, 260.0), "百分比子件应按真实可用宽折算: got {got}");
    }
}

/// `opacity` 解析口径的常驻金标。
///
/// 立这三条的理由与 G0 门禁⑭ 同族：**一把换算尺只能有一处读数**。core 侧运行期写入
/// （`set_widget_attr` / 穿透口 / 补间 tick）与动画侧（`PropertyAnimation`）都转发到这里，
/// 一旦本函数的取数被改动，三处会同时漂移；而「DSL 写 `0.5`」与「动画补间到 `0.5`」必须
/// 折成同一个系数，否则用户在属性面板拖一下滑块，画面就会跳回另一个亮度。
#[cfg(test)]
mod alpha_value_tests {
    use super::*;
    use crate::tree::tokenizer::parse_layout;

    /// 按 DSL 取第一个子件（`Window { Label { … } }` 形态）。
    fn first_child(dsl: &str) -> Component {
        parse_layout(dsl).remove(0).children.remove(0)
    }

    /// 三种值形态 + 边界必须折成同一把尺上的同一个数。
    #[test]
    fn opacity_value_forms_share_one_ruler() {
        // 分数档（≤ 1.0 视为 0..1 比例）
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: 0.5 } }"#)), 128);
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: 0 } }"#)), 0);
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: 1 } }"#)), 255);
        // 字节档（> 1.0 视为 0..255）
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: 128 } }"#)), 128);
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: 255 } }"#)), 255);
        // 百分号档：裸写由词法收成 `Number(50, Some("%"))`（`tokenizer.rs` 的 Unit 规则含 `%`），
        // 引号形态落 `String` ⇒ 两条路径必须折成同一个系数。此处把**值形态**也钉住：
        // 词法一旦改道，本断言先响，免得文档取值表与 `component_alpha` 的分支悄悄分叉。
        let bare = first_child(r#"Window { Label { opacity: 50% } }"#);
        assert!(
            matches!(bare.attributes.get("opacity"),
                Some(AttrValue::Number(v, Some(u))) if (*v - 50.0).abs() < 1e-6 && u == "%"),
            "裸写 `50%` 的词法形态已变 ⇒ 须同步 component_alpha 的分支与本节金标、文档取值表"
        );
        assert_eq!(component_alpha(&bare), 128);
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: "35%" } }"#)), 89);
        // 引号里的分数与不带引号同值（字符串形态与数值形态不得分叉）
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: "0.5" } }"#)), 128);

        // 越界钳位、负数归零、非有限值保守取不透明
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: 300 } }"#)), 255);
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: -1 } }"#)), 0);
        assert_eq!(normalize_alpha(f32::NAN, None), 255);
        assert_eq!(normalize_alpha(f32::INFINITY, None), 255);

        // 同一把尺的两个出口：文本形态与数值形态必须逐个对上
        assert_eq!(alpha_from_text("0.5"), Some(128));
        assert_eq!(alpha_from_text("128"), Some(128));
        assert_eq!(alpha_from_text(" 50% "), Some(128));
        assert_eq!(alpha_from_text("0"), Some(0));
    }

    /// **不猜测、不报错**：未写、不可解析 ⇒ 255（等价于「没写」）；而空文本在运行期口是 `None`
    /// （= 保持现值）。两种兜底语义的分工必须钉住，别让「静态声明」套用运行期口径。
    #[test]
    fn unparsable_opacity_degrades_to_opaque_not_transparent() {
        assert_eq!(component_alpha(&first_child("Window { Label { text: \"x\" } }")), 255);
        assert_eq!(component_alpha(&first_child(r#"Window { Label { opacity: "abc" } }"#)), 255);
        assert_eq!(component_alpha(&first_child("Window { Label { opacity: \"\" } }")), 255);
        // 静态声明折成 255，文本口则报「不可解析」——运行期写入据此保持现值
        assert_eq!(alpha_from_text("abc"), None);
        assert_eq!(alpha_from_text(""), None);
    }

    /// 绑定 / 表达式 / 模板在未烘回组件树之前按「未声明」处理；烘回后立刻可解析。
    /// 这条钉住 `is_layout_attr(opacity)` 的必要性：只有布局通道会把终值写回组件树。
    #[test]
    fn bound_opacity_defers_until_substituted_into_the_tree() {
        let bound = first_child("Window { Label { opacity: {{v}} } }");
        assert!(matches!(bound.attributes.get("opacity"), Some(AttrValue::Interpolation(_))));
        assert_eq!(component_alpha(&bound), 255, "未重放的绑定必须落「未声明」，绝不能用花括号原文猜值");

        // 布局通道重放后的形态（`substitute_layout_attrs` 产出 Number / String）
        let mut done = bound;
        done.attributes.insert("opacity".to_string(), AttrValue::Number(0.25, None));
        assert_eq!(component_alpha(&done), 64);
    }

    /// 本函数只返回**自身声明值**，父链级联归渲染栈（`AlphaStack::push`）。
    /// 若这里改成读父，宿主内层件与嵌套容器就会被乘算两遍。
    #[test]
    fn component_alpha_is_own_value_only_cascading_belongs_to_render_stack() {
        let tree = parse_layout("Window { VLayout { opacity: 0.5 Label { opacity: 0.5 } } }");
        let host = &tree[0].children[0];
        let inner = &host.children[0];
        assert_eq!(component_alpha(host), 128);
        assert_eq!(component_alpha(inner), 128, "子件自身声明与父无关");

        // 父淡、子未声明 ⇒ 子件自身仍是恒等系数（父的 128 由渲染栈在绘制时乘上去）
        let plain = parse_layout("Window { VLayout { opacity: 0.5 Label { text: \"x\" } } }");
        assert_eq!(component_alpha(&plain[0].children[0].children[0]), 255);
    }
}

#[cfg(test)]
mod start_window_tests {
    use super::*;
    use crate::tree::tokenizer::parse_layout;

    #[test]
    fn layout_start_page_becomes_real_window_with_original_content() {
        let tree = parse_layout(r#"VLayout { width: match_parent height: match_parent Button { text: "loaded" width: 90px height: 32px } }"#);
        let result = locate_start_windows(&tree);
        assert_eq!(result.windows.len(), 1);
        let window = &result.windows[0];
        assert_eq!(window.components[0].id, tree[0].id);
        assert_eq!(window.components[0].tag, "VLayout");
        assert_eq!(window.layouts[0].children.len(), 1);
        assert!(window.layouts[0].children[0].width > 0.0);
        assert!(locate_start_windows(&Vec::new()).windows.is_empty());
    }

    #[test]
    fn explicit_windows_keep_their_configuration() {
        let tree = parse_layout("Window { width: 900px height: 700px VLayout {} }");
        let result = locate_start_windows(&tree);
        assert_eq!(result.windows.len(), 1);
        assert_eq!(result.windows[0].config.width, 900);
        assert_eq!(result.windows[0].config.height, 700);
    }
}

#[cfg(test)]
mod grid_content_fit_tests {
    use super::*;
    use crate::tree::tokenizer::parse_layout;
    #[test]
    fn grid_wrap_height_counts_rows_and_only_internal_gaps() {
        let tree = parse_layout("VLayout { width: 400px height: wrap_content GridView { width: match_parent height: wrap_content columns: 4 cell-height: 50px cell-gap: 10px item-count: 9 } Label { text: done width: 80px height: 20px } }");
        let layout = locate_with_size(&tree, 400, 600);
        assert_eq!(layout[0].children[0].height, 170.0);
        assert_eq!(layout[0].children[1].y, 170.0);
    }
}

#[cfg(test)]
mod size_constraint_tests {
    use super::*;
    use crate::tree::tokenizer::parse_layout;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.5
    }

    /// 顺序流（VLayout/HLayout）：子件显式尺寸被 min/max 约束夹取，且游标跟随夹后尺寸。
    #[test]
    fn vlayout_and_hlayout_clamp_child_min_max() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 400
        height: 300
        Label { width: 100 height: 30 min-width: 150 }
        Label { width: 300 height: 40 max-width: 200 }
        Label { width: 100 height: 50 min-height: 80 }
        Label { width: 100 height: 20 }
    }
    HLayout {
        width: 400
        height: 100
        Label { width: 100 height: 20 max-height: 10 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let v = &layouts[0].children[0];
        assert!(approx_eq(v.children[0].width, 150.0), "min-width 应夹到 150，got {}", v.children[0].width);
        assert!(approx_eq(v.children[1].width, 200.0), "max-width 应夹到 200，got {}", v.children[1].width);
        assert!(approx_eq(v.children[2].height, 80.0), "min-height 应夹到 80，got {}", v.children[2].height);
        // 游标跟随夹后高度：第四件 y = 30 + 40 + 80 = 150（第三件若未夹取则是 120）
        assert!(approx_eq(v.children[3].y, 150.0), "后续子件 y 应跟随夹后尺寸，got {}", v.children[3].y);
        let h = &layouts[0].children[1];
        assert!(approx_eq(h.children[0].height, 10.0), "max-height 应夹到 10，got {}", h.children[0].height);
    }

    /// 叠放族（BoxLayout）：子件自身尺寸受 min/max 夹取。
    #[test]
    fn box_layout_clamps_child_min_max() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    BoxLayout {
        width: 400
        height: 300
        Label { width: 100 height: 40 min-width: 220 max-height: 20 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let box_node = &layouts[0].children[0];
        let leaf = &box_node.children[0];
        assert!(approx_eq(leaf.width, 220.0), "min-width 应夹到 220，got {}", leaf.width);
        assert!(approx_eq(leaf.height, 20.0), "max-height 应夹到 20，got {}", leaf.height);
    }

    /// 网格子件的负 margin-top 做整子树微位移（如启动中心卡片悬浮上浮 2px），
    /// 正值仍由通用 get_margins 处理，不产生双重位移。
    #[test]
    fn grid_child_negative_margin_top_shifts_up_without_resizing() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    GridLayout {
        width: 400
        height: 200
        columns: 2
        FrameLayout { width: match_parent height: match_parent margin-top: -2 }
        FrameLayout { width: match_parent height: match_parent margin-top: 4 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let grid = &layouts[0].children[0];
        let lifted = &grid.children[0];
        let inset = &grid.children[1];
        assert!(approx_eq(lifted.y, grid.y - 2.0), "负 margin-top 应上浮 2px，got y={}", lifted.y);
        assert!(approx_eq(lifted.height, grid.height), "负 margin 不应改变尺寸，got {}", lifted.height);
        assert!(approx_eq(inset.y, grid.y + 4.0), "正 margin-top 应内缩 4px且不双重位移，got y={}", inset.y);
    }

    /// `height: wrap_content` 的网格按行数 × 行高展开，不能把多行磁贴压成 10px。
    #[test]
    fn grid_wrap_content_height_expands_by_rows() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 600
        height: wrap_content
        GridLayout {
            width: match_parent
            height: wrap_content
            columns: 3
            space: 10
            Button { width: match_parent height: 42 }
            Button { width: match_parent height: 42 }
            Button { width: match_parent height: 42 }
            Button { width: match_parent height: 42 }
            Button { width: match_parent height: 42 }
            Button { width: match_parent height: 42 }
            Button { width: match_parent height: 42 }
        }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let grid = &layouts[0].children[0].children[0];
        // 3 行 × 42 + 2 条 10px 行间缝 = 146
        assert!(approx_eq(grid.height, 146.0), "网格自高应为 3×42+2×10=146，got {}", grid.height);
        assert!(approx_eq(grid.children[0].height, 42.0), "磁贴高度应为 42，got {}", grid.children[0].height);
    }

    /// 网格（GridLayout）：单元格内的子件同样被约束夹取。
    #[test]
    fn grid_layout_clamps_child_min_max() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    GridLayout {
        width: 400
        height: 200
        columns: 2
        Label { width: 50 height: 40 min-width: 120 max-height: 30 }
        Label { width: 300 height: 40 max-width: 150 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let grid = &layouts[0].children[0];
        let first = &grid.children[0];
        let second = &grid.children[1];
        assert!(approx_eq(first.width, 120.0), "grid 子件 min-width 应夹到 120，got {}", first.width);
        assert!(approx_eq(first.height, 30.0), "grid 子件 max-height 应夹到 30，got {}", first.height);
        assert!(approx_eq(second.width, 150.0), "grid 子件 max-width 应夹到 150，got {}", second.width);
    }

    /// min > max 的非法组合按 max 优先；百分比约束按可用尺寸换算；未声明属性保持原状。
    #[test]
    fn constraint_conflict_prefers_max_and_supports_percent() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    VLayout {
        width: 400
        height: 300
        Label { width: 100 height: 30 min-width: 300 max-width: 180 }
        Label { width: 100 height: 30 min-width: 50% }
        Label { width: 100 height: 30 }
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let v = &layouts[0].children[0];
        assert!(approx_eq(v.children[0].width, 180.0), "min>max 应按 max 优先，got {}", v.children[0].width);
        // 百分比基准 = 容器内容区宽 400 ⇒ min-width: 50% = 200
        assert!(approx_eq(v.children[1].width, 200.0), "百分比 min-width 应按可用宽 400 换算出 200，got {}", v.children[1].width);
        assert!(approx_eq(v.children[2].width, 100.0), "未声明约束不应改变尺寸，got {}", v.children[2].width);
        assert!(approx_eq(v.children[2].height, 30.0), "未声明约束不应改变尺寸，got {}", v.children[2].height);
    }

    /// 浮层组件（如 FloatLayout）：自身尺寸同样受 min/max 约束。
    #[test]
    fn floating_component_clamps_own_size() {
        let dsl = r#"
Window {
    width: 800
    height: 600
    FloatLayout {
        x: 20
        y: 30
        width: 100
        height: 300
        min-width: 260
        max-height: 150
    }
}
"#;
        let layouts = locate(&parse_layout(dsl));
        let floating = &layouts[0].children[0];
        assert!(approx_eq(floating.width, 260.0), "浮层 min-width 应夹到 260，got {}", floating.width);
        assert!(approx_eq(floating.height, 150.0), "浮层 max-height 应夹到 150，got {}", floating.height);
    }

    /// 约束解析纯函数：未声明给缺省值；非法值告警一次并忽略（几何不变、不 panic）。
    #[test]
    fn constraints_parse_defaults_and_bad_value_warns_once() {
        let tree = parse_layout(r#"Label { text: "x" width: 100 height: 20 }"#);
        let leaf = &tree[0];
        let (min_w, min_h, max_w, max_h) = resolve_size_constraints_in(leaf, 400.0, 300.0);
        assert_eq!((min_w, min_h, max_w, max_h), (0.0, 0.0, f32::INFINITY, f32::INFINITY));

        let bad = parse_layout(r#"Label { text: "x" min-width: "abc" max-width: "oops" }"#);
        let bad_leaf = &bad[0];
        let _ = resolve_size_constraints_in(bad_leaf, 400.0, 300.0);
        let _ = resolve_size_constraints_in(bad_leaf, 400.0, 300.0);
        let guard = CONSTRAINT_WARNED.read().unwrap_or_else(|p| p.into_inner());
        assert_eq!(
            guard.iter().filter(|k| k.starts_with("Label:min-width:")).count(),
            1,
            "同一非法约束只应告警一次，当前表项: {:?}",
            *guard
        );
    }
}
