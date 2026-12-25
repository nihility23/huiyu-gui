//! 自绘容器的模板布局公共口径。
//!
//! List / Tree / Table / Tab / ScrollView / Dialog / Drawer / FloatLayout / Splitter
//! 的子件由宿主自行创建并落位，不经过 `huiyu-gui-ui` 的主布局引擎
//! （`locate.rs::calculate_children_layout`）。历史上这些容器各写一份累加逻辑，
//! `padding` 只认简写、`space` 按含 hidden 的子件数算，导致同一份 .ui 声明在顶层
//! 容器里生效、在行模板/页模板里静默失效。此处收敛为单一实现：
//!
//! - 内边距：`padding-left/top/right/bottom` 优先，回落 `padding` 简写（与主引擎同源）；
//! - 间距：只在**相邻可见**子件之间插入，共 `n - 1` 个 gap；
//! - hidden 子件：不占位、不占 gap（级联）；
//! - 尺寸：显式像素 > `wrap_content` 内容测量（[`size_or`]，与主引擎 `get_dimension` 同源）
//!   > 宿主兜底，三者不可混为一谈；
//! - 对齐：交叉轴 `h-align`/`v-align`/`gravity` 与主轴 `justify-content` **转调主引擎同一出口**
//!   （[`h_shift`] / [`v_shift`] / [`justify`]）——本模块不建第二份方位词表；
//! - 叠放族（`FrameLayout` / `StackLayout`）：子件共占内容盒的落位由 [`stack_child_positions`]
//!   单点实现——历史上各宿主的容器白名单只认 V/H/Box/Grid，叠放族退化成叶子件，
//!   容器背景照画、子件一个都不建。

use huiyu_gui_ui::tree::locate::{
    child_h_align, child_v_align, content_size_with_width, effective_h_align, get_padding,
    h_align_shift, is_hidden_component, justify_lead_gap, justify_mode, v_align_shift,
};
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

/// 读取像素属性：`px` / `dp` / `pt` / `hx` 换算与各容器原 `get_attr_px` 一致。
pub(crate) fn attr_px(c: &Component, key: &str) -> Option<f32> {
    c.attributes.get(key).and_then(|v| match v {
        AttrValue::Number(n, unit) => Some(match unit.as_deref() {
            Some("hx") => *n,
            Some("dp") => n * 96.0 / 160.0,
            Some("pt") => n * 96.0 / 72.0,
            Some("px") => *n,
            _ => *n,
        }),
        _ => None,
    })
}

/// 通用尺寸约束解析唯一出口（转发主布局引擎同源实现）：
/// 返回 `(min_w, min_h, max_w, max_h)`，缺省 `min = 0`、`max = INFINITY`。
///
/// 自绘容器（List/Tree/Table/ScrollView/FloatLayout/Splitter 等）与主布局引擎共用同一份
/// 约束口径，不再各写一份 `min-width` 读取逻辑。
#[allow(dead_code)] // 宿主容器可选的公开查询接口，当前由 `clamp_size` 内部消费
pub fn resolve_size_constraints(c: &Component) -> (f32, f32, f32, f32) {
    huiyu_gui_ui::tree::locate::resolve_size_constraints(c)
}

/// 按组件尺寸约束夹取 `(w, h)`；`available_w`/`available_h` 是百分比约束的参照基准。
pub(crate) fn clamp_size(c: &Component, w: f32, h: f32, available_w: f32, available_h: f32) -> (f32, f32) {
    huiyu_gui_ui::tree::locate::clamp_to_size_constraints(c, w, h, available_w, available_h)
}

/// 单轴约束夹取（宽度轴基准 `available`，高度轴百分比约束因无高度上下文被跳过）。
fn clamp_dim(c: &Component, key: &str, v: f32, available: f32) -> f32 {
    if key == "width" {
        let (w, _) = clamp_size(c, v, 0.0, available, 0.0);
        w
    } else {
        let (_, h) = clamp_size(c, 0.0, v, 0.0, available);
        h
    }
}

/// 子件落位尺寸：显式像素 > `wrap_content` 的内容自然尺寸 > 调用方兜底值。
///
/// 自绘容器不经过主布局引擎，历史上写成 `attr_px(c, "width").unwrap_or(80.0)`：那会把
/// `width: wrap_content` 当成「没写宽度」落到魔法缺省，于是文字类组件（Label / Button /
/// 内联文字 Switch …）在 ScrollView、Tab、Table 等容器内被压成 80×40，胶囊与文字被截断、
/// 兄弟件叠在一起。本函数只接管**显式声明的** `wrap_content`（口径与主引擎 `get_dimension`
/// 同源），未写属性时仍沿用各容器原有兜底，行为零回归；结果统一受通用尺寸约束夹取。
pub(crate) fn size_or(c: &Component, key: &str, fallback: f32) -> f32 {
    let v = attr_px(c, key).or_else(|| wrap_size(c, key)).unwrap_or(fallback);
    clamp_dim(c, key, v, 0.0)
}

/// [`size_or`] 的带宽度上下文版本：调用方已知子件在该轴交叉方向的实际落位宽度时使用。
///
/// 典型场景：竖排容器先算出 `child_w`（match_parent ⇒ 容器内容宽），再量
/// `height: wrap_content` 的多行 Label——无宽度上下文时多行 Label 会因取不到宽度
/// 回退单行高，说明文字按真实宽度软换行后溢出盒外、压到后续兄弟（ecg-mis VIP
/// 密码框说明行压住输入框即此根因，2026-11-25）。口径与主引擎 `get_dimension`
/// 传 available_width 同源。
pub(crate) fn size_or_w(c: &Component, key: &str, available_cross: f32, fallback: f32) -> f32 {
    let v = attr_px(c, key)
        .or_else(|| wrap_size_w(c, key, available_cross))
        .unwrap_or(fallback);
    clamp_dim(c, key, v, if key == "width" { available_cross } else { 0.0 })
}

/// 显式声明了 `wrap_content` 时的内容自然尺寸；其它取值（像素 / match_parent / 未写）返回 `None`。
///
/// 无可用宽度上下文的版本（多行 Label 高度会因取不到宽度回退单行）——仅在调用方本就无从得知
/// 落位宽度时使用。若手头有子件的实际落位宽度，应改调 [`wrap_size_w`] 传入，以免滚动容器内的
/// `width: match_parent` 多行 Label 被按单行测量、渲染时软换行溢出。
pub(crate) fn wrap_size(c: &Component, key: &str) -> Option<f32> {
    wrap_size_w(c, key, 0.0)
}

/// [`wrap_size`] 的带宽度上下文版本：`available_width` 为子件在容器内的实际落位宽度，
/// 用于多行 Label 按宽度估算行数（与主布局 `get_dimension` 传 available_width 同源）。
pub(crate) fn wrap_size_w(c: &Component, key: &str, available_width: f32) -> Option<f32> {
    if matches!(c.attributes.get(key), Some(AttrValue::WrapContent)) {
        Some(content_size_with_width(c, if key == "height" { "height" } else { "width" }, available_width))
    } else {
        None
    }
}

/// 读取权重（`weight: N`）；`width: 0px weight: 1` 的写法走这里。
pub(crate) fn attr_weight(c: &Component, key: &str) -> Option<f32> {
    c.attributes.get(key).and_then(|v| match v {
        AttrValue::Weight(n) => Some(*n as f32),
        _ => None,
    })
}

/// `width: match_parent` / `height: match_parent` 判定。
pub(crate) fn is_match_parent(c: &Component, key: &str) -> bool {
    matches!(c.attributes.get(key), Some(AttrValue::MatchParent))
}

/// hidden 子件（含级联）判定：与主布局引擎同源。
pub(crate) fn is_hidden(c: &Component) -> bool {
    is_hidden_component(c)
}

/// 四边内边距 `(left, top, right, bottom)`，与主引擎 `locate.rs::get_padding` 同源。
pub(crate) fn padding(c: &Component) -> (f32, f32, f32, f32) {
    get_padding(c)
}

/// 可见子件（hidden 级联跳过），保持原有相对顺序。
pub(crate) fn visible_children(c: &Component) -> Vec<&Component> {
    visible_slice(&c.children)
}

/// 同上，接受已取出的子件切片（宿主把子件另存为 `&[Component]` 时用，如 Dialog/Drawer）。
pub(crate) fn visible_slice(kids: &[Component]) -> Vec<&Component> {
    kids.iter().filter(|ch| !is_hidden_component(ch)).collect()
}

/// 相邻可见子件之间的间距合计：`space * (n - 1)`，`n <= 1` 时为 0。
///
/// 必须一次预留、不能逐个子件累加：后者会把弹性（weight / match_parent）子件两侧的
/// gap 也算进可分配空间，行内容比容器宽出一截。
pub(crate) fn gap_total(space: f32, visible_count: usize) -> f32 {
    if visible_count > 1 {
        space * (visible_count as f32 - 1.0)
    } else {
        0.0
    }
}

// ========== 交叉轴对齐与主轴分布 ==========
//
// 这一族的**词表、回落链与算式全在 `huiyu-gui-ui` 的 `locate.rs`**（`gravity_pair` /
// `effective_h_align` / `effective_v_align` / `h_align_shift` / `v_align_shift` /
// `justify_lead_gap`）。本模块只做**参数形态适配**的薄转发：自绘容器历史上各写一份
// `attributes.get("h-align")`，正是  立门禁要堵的「登记了但没人读 / 各读各的」形态。
// 新增容器需要对齐时调这里，**不要**再解析一次属性值。

/// 子件在**容器交叉轴（水平）**上的有效落点位移：`(可用宽, 子件宽)` 折成偏移量。
///
/// 回落链「子件显式 `h-align` > 子件 `gravity`/`align` 简写 > 容器显式 > 容器简写 >
/// `fallback`」由 [`child_h_align`] 定死；`fallback` 传 `"left"` 即与主引擎缺省一致。
/// 子件不比可用宽窄时恒返 `0.0` ⇒ 未写对齐属性的既有页面逐位不变。
pub(crate) fn h_shift(child: &Component, container: &Component, fallback: &str, area_width: f32, child_width: f32) -> f32 {
    h_align_shift(&child_h_align(child, container, fallback), area_width - child_width)
}

/// [`h_shift`] 的垂直轴版本（末侧关键字 `bottom`，`fallback` 通常传 `"top"`）。
pub(crate) fn v_shift(child: &Component, container: &Component, fallback: &str, area_height: f32, child_height: f32) -> f32 {
    v_align_shift(&child_v_align(child, container, fallback), area_height - child_height)
}

/// 叶子件**自身**声明的水平文本对齐取值（子件显式 `h-align` > 子件简写 > `fallback`）。
///
/// 与 [`h_shift`] 的差别是**刻意**的：容器的对齐决定「件落在盒子的哪一侧」，不该顺带决定
/// 「件内的字怎么排」——`Label` / `Button` 一类叶子的文字对齐只看自己的声明。
/// `fallback` 由调用方按**控件语义**给，不由本函数统一：数据类的内容位（表格单元格、
/// 列表行文本、树节点标题）传 `left`（数据表格左对齐是通行规范），表头/标题一类居中位
/// 传 `center`。独立 `Label` 控件不走本函数——它由 `create_widget` 工厂臂读
/// `Label::DEFAULT_H_ALIGN`（缺省 `left`）定档。
pub(crate) fn self_h_align(component: &Component, fallback: &str) -> String {
    effective_h_align(component, fallback)
}

/// 主轴剩余空间分布：返回 `(首件前置余量, 相邻件之间追加的余量)`，第 k 件位移 = `lead + gap×k`。
///
/// `has_weight` 是**互斥开关**：主引擎 G1 定下「主轴方向存在 `weight` 子件时不再分布」（余量
/// 已被权重吃满，再分布等于双重分配）。把这条判据收进参数而不是让八个容器各自记得，
/// 是为了让「漏了互斥」变成编译不过，而不是又一场静默错乱。
/// `justify-content` 未声明或为 `start` ⇒ `(0, 0)` ⇒ 既有落位逐位不变。
pub(crate) fn justify(container: &Component, slack: f32, flow_count: usize, has_weight: bool) -> (f32, f32) {
    if has_weight {
        return (0.0, 0.0);
    }
    justify_lead_gap(&justify_mode(container), slack, flow_count)
}

// ========== 叠放族（FrameLayout / StackLayout） ==========

/// 是否为「子件共占同一区域」的叠放族容器。
///
/// 与主引擎的口径一一对应：`locate.rs` 把 `FrameLayout` 与 `StackLayout` 都路由到
/// `calculate_box_layout`（后者额外的 `current` 属性在构建期已由
/// `WidgetFactory::fold_stack_layouts` 折成子件 `hidden` 并摘除）。宿主的容器白名单
/// **必须**用本判定，不要再各写一份 `tag == "VLayout" || …` 的字面量串——漏了叠放族的
/// 表现是「容器背景照画、里面一个子件都不建」，静默到截图才能发现（桌面腿实测）。
pub(crate) fn is_stack_family(tag: &str) -> bool {
    matches!(tag, "FrameLayout" | "StackLayout")
}

/// 叠放族子件落位：返回 `(x, y, width, height, child)`，与主引擎
/// `locate::calculate_box_layout` 同源。
///
/// - 内容盒 = 容器框按 [`padding`] 四边收缩后的矩形（主引擎另扣边框宽度，本处与各宿主
///   既有口径一致，只看 padding——滚动容器/对话框的内层布局历来不计边框）；
/// - 子件尺寸：`match_parent` ⇒ 内容盒；否则 `width` 走 [`size_or`]，`height` 交给宿主的
///   `natural_height` 闭包（ScrollView 传它自己的 `compute_natural_height`，Dialog 传
///   `size_or(kid,"height", 盒高)`）——只有把「未写高度」的兜底留给宿主，才不改各容器存量几何；
/// - 落点：交叉轴经 [`h_shift`] / [`v_shift`] 走主引擎的三级回落词表（子件显式 > 子件简写 >
///   容器声明 > 左/上），未声明时恒返 0 ⇒ 存量页面逐位不变；
/// - hidden 子件不入列（[`visible_children`] 已级联过滤）——StackLayout 的「非当前页」正是
///   靠这条实现懒渲染：不建件、不占位、不进命中；
/// - 浮层子件（Popup/Dialog 等）不做特殊处理：它们在主引擎里走自身九宫格定位，在本处只按
///   叠放位落矩形并照常建件，与改造前「退化到叶子分支时也被建出来」的行为不倒退。
pub(crate) fn stack_child_positions<'a, F>(
    container: &'a Component,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    natural_height: F,
) -> Vec<(f32, f32, f32, f32, &'a Component)>
where
    F: Fn(&'a Component, f32) -> f32,
{
    let (pl, pt, pr, pb) = padding(container);
    let content_w = (w - pl - pr).max(0.0);
    let content_h = (h - pt - pb).max(0.0);
    let start_x = x + pl;
    let start_y = y + pt;
    let children = visible_children(container);
    let mut out = Vec::with_capacity(children.len());
    for child in children {
        let cw = if is_match_parent(child, "width") {
            content_w
        } else {
            size_or(child, "width", content_w)
        };
        let ch = if is_match_parent(child, "height") {
            content_h
        } else {
            natural_height(child, cw).max(0.0)
        };
        // 通用尺寸约束：叠放族子件测量结果同样按 min/max 夹取（百分比约束以内容盒为基准）。
        let (cw, ch) = clamp_size(child, cw, ch, content_w, content_h);
        let cx = start_x + h_shift(child, container, "left", content_w, cw);
        let cy = start_y + v_shift(child, container, "top", content_h, ch);
        // 负 margin-left / margin-top：与主引擎 `locate::calculate_box_layout` 同源，
        // 叠放族子件可借负 margin 越过容器内边距（如把选中态 3px 竖条贴到侧栏最左缘）。
        // 正值仍由通用 margin 通道处理，避免双重位移。
        let shift_x = attr_px(child, "margin-left").unwrap_or(0.0).min(0.0);
        let shift_y = attr_px(child, "margin-top").unwrap_or(0.0).min(0.0);
        out.push((cx + shift_x, cy + shift_y, cw, ch, child));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comp(tag: &str) -> Component {
        Component::new(tag.to_string())
    }

    fn num(c: &mut Component, key: &str, v: f32) {
        c.attributes.insert(key.to_string(), AttrValue::Number(v, Some("px".to_string())));
    }

    /// 四边声明的优先级高于简写；只声明简写时四边同值。
    #[test]
    fn padding_prefers_sides_over_shorthand() {
        let mut c = comp("VLayout");
        num(&mut c, "padding-left", 16.0);
        num(&mut c, "padding-right", 4.0);
        assert_eq!(padding(&c), (16.0, 0.0, 4.0, 0.0), "四边声明优先，未声明的边为 0");

        let mut shorthand = comp("VLayout");
        num(&mut shorthand, "padding", 12.0);
        assert_eq!(padding(&shorthand), (12.0, 12.0, 12.0, 12.0));
    }

    /// dp 单位按 96/160 折算，与各容器原 `get_attr_px` 一致。
    #[test]
    fn attr_px_converts_units() {
        let mut c = comp("Label");
        c.attributes.insert("width".to_string(), AttrValue::Number(16.0, Some("dp".to_string())));
        c.attributes.insert("height".to_string(), AttrValue::Weight(1));
        assert_eq!(attr_px(&c, "width"), Some(9.6));
        assert_eq!(attr_px(&c, "height"), None, "Weight 不是像素值");
        assert_eq!(attr_weight(&c, "height"), Some(1.0));
    }

    /// 容器内的 `wrap_content` 必须由内容测量接管（内联文字 Switch 的胶囊盒按文字撑开），
    /// 而「未写该属性」仍落到调用方兜底值——否则所有历史声明的落位几何都会被改写。
    #[test]
    fn size_or_measures_wrap_content_but_keeps_legacy_fallback_when_absent() {
        let mut c = comp("Switch");
        c.attributes.insert("inline-text".to_string(), AttrValue::Bool(true));
        c.attributes.insert("active-text".to_string(), AttrValue::String("完整展示多个内容".to_string()));
        c.attributes.insert("width".to_string(), AttrValue::WrapContent);
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        assert!(size_or(&c, "width", 80.0) > 150.0, "wrap_content 必须按文字撑开, got {}", size_or(&c, "width", 80.0));
        assert!((size_or(&c, "height", 40.0) - 22.0).abs() < 0.5, "盒高应为胶囊高 14+8");

        // 未写该属性：保持调用方兜底，不被内容测量接管（零回归）。
        let bare = comp("Switch");
        assert_eq!(size_or(&bare, "width", 80.0), 80.0);
        // 显式像素优先于一切。
        let mut fixed = comp("Switch");
        num(&mut fixed, "width", 76.0);
        assert_eq!(size_or(&fixed, "width", 80.0), 76.0);
    }

    /// gap 只在可见子件之间插入：hidden 子件不占位也不占 gap。
    #[test]
    fn gap_and_visible_children_skip_hidden() {
        let mut c = comp("VLayout");
        num(&mut c, "space", 10.0);

        let mut a = comp("Label");
        a.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        c.children.push(a);
        c.children.push(comp("Label"));
        c.children.push(comp("Label"));

        assert_eq!(visible_children(&c).len(), 2, "hidden 子件不参与布局");
        assert_eq!(gap_total(10.0, visible_children(&c).len()), 10.0, "两个可见子件 = 1 个 gap");
        assert_eq!(gap_total(10.0, 0), 0.0);
        assert_eq!(gap_total(10.0, 1), 0.0);
    }

    /// 叠放族落位（全宿主共用的单一实现）：
    /// ① hidden 页不入列（StackLayout 的懒渲染靠这条，不建件也不进命中）；
    /// ② 容器级 `h-align`/`v-align` 决定落点、子件自身声明覆盖容器、都没写时贴内容盒左上角
    ///    （缺省档逐位等于改造前）；
    /// ③ `match_parent` 铺满 padding 收缩后的内容盒，显式像素优先于 `natural_height` 兜底。
    #[test]
    fn stack_child_positions_skip_hidden_and_honor_align_and_match_parent() {
        // 未写高度交给宿主闭包：这里按声明的 height 取值，缺省 40。
        let natural = |kid: &Component, _cw: f32| attr_px(kid, "height").unwrap_or(40.0);

        let mut stack = comp("StackLayout");
        num(&mut stack, "padding", 10.0);
        stack.attributes.insert("h-align".to_string(), AttrValue::String("center".to_string()));
        stack.attributes.insert("v-align".to_string(), AttrValue::String("center".to_string()));

        let mut off = comp("Label");
        off.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        stack.children.push(off);

        let mut page = comp("Label");
        num(&mut page, "width", 200.0);
        num(&mut page, "height", 56.0);
        stack.children.push(page.clone());

        // 内容盒 = (10,10) 起、300×100（320×120 减四边 padding 10）。
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        assert_eq!(placed.len(), 1, "hidden 页不得进入叠放落位");
        assert_eq!(
            (placed[0].0, placed[0].1, placed[0].2, placed[0].3),
            (60.0, 32.0, 200.0, 56.0),
            "容器 center ⇒ x = 10 + (300-200)/2, y = 10 + (100-56)/2"
        );

        // 子件自身声明覆盖容器声明：贴右下。
        let mut pinned = comp("Label");
        num(&mut pinned, "width", 200.0);
        num(&mut pinned, "height", 56.0);
        pinned.attributes.insert("h-align".to_string(), AttrValue::String("right".to_string()));
        pinned.attributes.insert("v-align".to_string(), AttrValue::String("bottom".to_string()));
        stack.children[1] = pinned.clone();
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        assert_eq!((placed[0].0, placed[0].1), (110.0, 54.0), "子件 h-align/v-align 覆盖容器：right/bottom 贴内容盒右下");

        // match_parent 铺满内容盒，且不受宿主闭包影响。
        let mut fill = comp("Label");
        fill.attributes.insert("width".to_string(), AttrValue::MatchParent);
        fill.attributes.insert("height".to_string(), AttrValue::MatchParent);
        stack.children[1] = fill;
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        assert_eq!((placed[0].0, placed[0].1, placed[0].2, placed[0].3), (10.0, 10.0, 300.0, 100.0));

        // 零回归：容器与子件都不写对齐 ⇒ 贴内容盒左上角。
        let mut bare = comp("FrameLayout");
        bare.children.push(pinned);
        let bare = {
            let mut b = bare;
            b.children[0].attributes.remove("h-align");
            b.children[0].attributes.remove("v-align");
            b
        };
        let placed = stack_child_positions(&bare, 8.0, 8.0, 320.0, 120.0, natural);
        assert_eq!((placed[0].0, placed[0].1), (8.0, 8.0), "未声明对齐时贴左上（逐位等于改造前的落点）");
    }

    /// 通用尺寸约束（min/max）在自绘容器出口生效：
    /// ① `size_or` 的结果被 min/max 夹取，min > max 按 max 优先，未声明保持原值；
    /// ② `stack_child_positions` 落位尺寸按内容盒基准解百分比约束并夹取。
    #[test]
    fn size_or_and_stack_positions_clamp_to_min_max() {
        let mut c = comp("Label");
        num(&mut c, "width", 100.0);
        num(&mut c, "min-width", 150.0);
        assert_eq!(size_or(&c, "width", 80.0), 150.0, "min-width 应把 100 夹到 150");

        let mut capped = comp("Label");
        num(&mut capped, "width", 300.0);
        num(&mut capped, "max-width", 200.0);
        assert_eq!(size_or(&capped, "width", 80.0), 200.0, "max-width 应把 300 夹到 200");

        let mut conflicted = comp("Label");
        num(&mut conflicted, "width", 100.0);
        num(&mut conflicted, "min-width", 300.0);
        num(&mut conflicted, "max-width", 180.0);
        assert_eq!(size_or(&conflicted, "width", 80.0), 180.0, "min>max 应按 max 优先");

        let bare = comp("Label");
        assert_eq!(size_or(&bare, "width", 80.0), 80.0, "未声明约束不改变兜底值");

        let mut stack = comp("BoxLayout");
        num(&mut stack, "padding", 10.0);
        let mut child = comp("Label");
        num(&mut child, "width", 100.0);
        num(&mut child, "height", 40.0);
        num(&mut child, "max-height", 20.0);
        child.attributes.insert("min-width".to_string(), AttrValue::Number(50.0, Some("%".to_string())));
        stack.children.push(child);
        let natural = |kid: &Component, _cw: f32| attr_px(kid, "height").unwrap_or(40.0);
        let placed = stack_child_positions(&stack, 0.0, 0.0, 320.0, 120.0, natural);
        // 内容盒 300×100：min-width 50% = 150，max-height 20
        assert_eq!((placed[0].2, placed[0].3), (150.0, 20.0), "叠放族子件尺寸应按内容盒基准夹取");
    }

    /// 约束解析结果与主引擎同源：min>max 的非法组合同样按 max 优先。
    #[test]
    fn resolve_size_constraints_reads_min_max_and_falls_back_on_conflict() {
        let mut c = comp("Label");
        num(&mut c, "min-width", 300.0);
        num(&mut c, "max-width", 180.0);
        num(&mut c, "min-height", 40.0);
        let (min_w, min_h, max_w, max_h) = resolve_size_constraints(&c);
        assert_eq!((min_w, min_h, max_w, max_h), (300.0, 40.0, 180.0, f32::INFINITY));
        let (w, h) = clamp_size(&c, 250.0, 10.0, 0.0, 0.0);
        assert_eq!((w, h), (180.0, 40.0), "非法组合按 max 优先；min-height 生效");
    }

    /// 叠放族负 margin 与主引擎 `locate::calculate_box_layout` 同源：
    /// 用于把选中态 3px 竖条从行内推到侧栏最左缘，正值不参与以免双重位移。
    #[test]
    fn stack_child_positions_applies_negative_margin_shift() {
        let mut stack = comp("FrameLayout");
        num(&mut stack, "padding-left", 10.0);
        let mut bar = comp("BoxLayout");
        num(&mut bar, "width", 3.0);
        num(&mut bar, "height", 19.0);
        num(&mut bar, "margin-left", -10.0);
        num(&mut bar, "margin-top", -3.0);
        stack.children.push(bar);
        let natural = |kid: &Component, _cw: f32| attr_px(kid, "height").unwrap_or(40.0);
        let placed = stack_child_positions(&stack, 0.0, 100.0, 200.0, 33.0, natural);
        assert_eq!((placed[0].0, placed[0].1), (0.0, 97.0));
        assert_eq!((placed[0].2, placed[0].3), (3.0, 19.0));
    }
}
