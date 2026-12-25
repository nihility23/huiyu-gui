//! 启动中心（Launcher）
//!
//! 应用起始页，视觉参照 `huiy-gui-launcher.html`：品牌徽标头 + 主题条 + 六列圆角卡片网格。
//! 界面结构完全数据驱动，不再逐卡片手写堆叠：
//!
//! - `GridLayout { columns: 6 }` + `Repeater { model: {{cards}} }`：一份委托模板按
//!   [`LauncherCard`] 列表展开 30 张卡片，自动排成 5 行；卡片内 glyph / 标题 / 描述 /「进入 →」
//!   均由项字段烘值，点击经 `global_api::repeater_item_field(event.widget_id, "target")` 反查目标视图。
//! - `Repeater { model: {{themes}} }`：三套皮肤按钮同样由数据展开，点击反查 `skin` 字段切换主题，
//!   当前皮肤在按钮文案前显示 `✓`。
//!
//! 导航约定：统一走 `navigate_to_view`，由**目标视图的根类型**决定导航方式：
//! 目标是 `Window` 根 → 新开一个顶层窗口；目标是非 `Window` 根（如 `ac/all_components` 的 `VLayout`）
//! 在当前启动窗口内原地替换。除无边框窗口（borderless 只在建窗时生效，必须新开窗）外，
//! 所有组件示例页根都是 `VLayout`，进入/返回均在同一窗口内原地切换。
//! Android 单窗口（winit 后端只支持一个窗口）：`Window` 根同样原地替换——根是否为 `Window` 没有区别。
//!
//! 返回方向：各组件示例页顶栏均有「← 返回首页」按钮（`goto_examples_home`），
//! 走 `navigate_to_view_in_place("ui/ac/launcher")` 复用当前窗口返回，不因目标是 `Window` 根而再弹一个启动中心窗口；
//! 无边框窗口示例不放返回按钮（它本身就是独立新窗，关掉即回）。

use tracing::debug;
use crate::skin_store::{self, Skin};
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::{FieldAccessor, view};

/// 卡片字形色板（对应参考 HTML 的 PALETTE，固定色不随主题换肤）。
const GLYPH_PALETTE: [(&str, &str); 7] = [
    ("#eef5ff", "#2f6fed"), // 0 blue
    ("#eef0ff", "#5b61d6"), // 1 indigo
    ("#e8f8f7", "#0f948c"), // 2 teal
    ("#fff5e6", "#c97a16"), // 3 amber
    ("#fff0f3", "#d14b6a"), // 4 rose
    ("#eaf8ee", "#23945b"), // 5 green
    ("#f0f3f8", "#54657e"), // 6 slate
];
const BLUE: usize = 0;
const INDIGO: usize = 1;
const TEAL: usize = 2;
const AMBER: usize = 3;
const ROSE: usize = 4;
const GREEN: usize = 5;
const SLATE: usize = 6;

/// 示例入口卡片项：字段对应 launcher.ui 委托模板中的 `{{glyph}}` / `{{title}}` /
/// `{{desc}}` / `{{glyph_bg}}` / `{{glyph_fg}}` / `{{target}}` / `{{idx}}`。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct LauncherCard {
    #[key]
    pub id: u64,
    /// 行下标（0 起），与视图级 `hovered_index` 比较以驱动整卡悬浮反馈
    pub idx: i32,
    pub glyph: String,
    pub title: String,
    pub desc: String,
    pub glyph_bg: String,
    pub glyph_fg: String,
    pub target: String,
}

/// 主题按钮项：字段对应主题条 Repeater 委托中的 `{{label}}` / `{{bg}}` / `{{skin}}` /
/// `{{active}}` / `{{ring}}`（激活态白色内环 + 主题色外隔离环）。
#[derive(Clone, Debug, Default, FieldAccessor)]
pub struct ThemeItem {
    #[key]
    pub id: u64,
    pub label: String,
    pub bg: String,
    pub skin: String,
    pub active: i32,
    pub ring: String,
}

/// 全部示例入口的静态清单：`(字形, 标题, 描述, 色板索引, 目标视图)`。
/// 顺序与参考 HTML 的六列网格一致，并保留框架全部 30 个示例入口。
pub(crate) const CARD_SEEDS: [(&str, &str, &str, usize, &str); 30] = [
    ("件", "组件示例库", "全部 DSL 组件导航与演示", BLUE, "ui/ac/all_components"),
    ("压", "回调压力夹具", "等/隔 两类慢回调 · 线程抢读 · 顺序断言（验收用）", GREEN, "ui/ac/callback_stress"),
    ("表", "表达式绑定", "算术/比较/三元/模板混排", BLUE, "ui/ac/binding_expression"),
    ("轨", "rail+叠层合成", "rail 门控保留 · 全窗遮罩压暗对照", INDIGO, "ui/ac/rail_overlay_demo"),
    ("径", "布局口径对比", "一份模板落四类容器 · 口径对照", GREEN, "ui/ac/layout_parity"),
    ("模", "窗模形态", "Window modal/owner · 只挡父窗 · 结果回抛", BLUE, "ui/ac/modal_window"),

    ("位", "浮层落位", "单轴词 / custom / offset / 非法规避", GREEN, "ui/ac/floating_position"),
    ("蒙", "奇偶填充蒙版", "Canvas 偶填充亮光蒙版", GREEN, "ui/ac/evenodd_mask"),
    ("富", "富文本编辑器", "加粗/斜体/列表/链接/内嵌图片", ROSE, "ui/ac/richtext"),
    ("布", "布局属性绑定", "width/padding 随模型实时重排", BLUE, "ui/ac/layout_bind"),
    ("摄", "摄像头实时预览", "Camera 采集 · Surface 帧上屏", INDIGO, "ui/ac/camera"),
    ("标", "MouseArea 鼠标", "覆盖层拖拽 · 滚轮 · 双击 · 悬停", BLUE, "ui/ac/mouse_area"),

    ("检", "健康体检系统", "体检医生与检员工工作台", AMBER, "ui/exam/exam_home"),
    ("网", "Html 网页嵌入", "wry/iframe 叠加原生页 · JS 联动", BLUE, "ui/ac/html"),
    ("框", "无边框窗口", "borderless 自绘标题栏 · ✕关窗 · 拖动", TEAL, "ui/ac/borderless_window"),
    ("麦", "麦克风采集", "设备枚举 · 实时电平 · WAV 录音", AMBER, "ui/ac/microphone"),
    ("卡", "网卡与网络状态", "接口枚举 · 地址/状态 · 首选 IP", BLUE, "ui/ac/network"),
    ("U", "USB 设备", "枚举 · 打开句柄 · 端点读写（仅权限内）", AMBER, "ui/ac/usb"),

    ("权", "运行期权限", "网络 · 摄像头 · 麦克风授权（Android）", ROSE, "ui/ac/permissions"),
    ("件", "自定义组件", "DSL Component 模板 · Rust 渲染工厂双通道", AMBER, "ui/ac/custom_component"),
    ("泡", "事件冒泡与阻断", "内层按钮 @click 冒泡与阻断", BLUE, "ui/ac/bubble_stop"),
    ("重", "Repeater 重复器", "model 绑定 Vec · 委托项沿父布局", INDIGO, "ui/ac/repeater"),
    ("分", "条件分支组件", "Case / When / Else 互斥显隐 · Repeater 作用域", ROSE, "ui/ac/conditional_branch"),
    ("译", "国际化 i18n", "源串即 key · 中英切换不重建 · tr/tr_fmt", GREEN, "ui/ac/i18n"),

    ("设", "设置持久化 Settings", "配置读写 · 变更监听 · 重启恢复", TEAL, "ui/ac/settings"),
    ("键", "键盘导航 · 动作", "焦点链 · 快捷键 · 动作分发", GREEN, "ui/ac/focus_accessibility"),
    ("预", "文档预览 Preview", "Markdown 渲染 · 目录联动 · 滚动同步", AMBER, "ui/ac/preview"),
    ("动", "动态装载 Loader", "按需构建子树 · 条件切换 · 资源释放", GREEN, "ui/ac/loader"),
    ("通", "通用透明度 opacity", "图层混合 · 命中穿透 · 动画过渡", SLATE, "ui/ac/opacity"),
    ("验", "Tree 搜索 / Table 多行单元格验收", "Tree 搜索四属性 + 可见行读数 · Table 多行格三档与浮层", ROSE, "ui/ac/verify_59_62"),
];

/// 由静态清单生成 Repeater 的卡片数据源。
fn seed_cards() -> Vec<LauncherCard> {
    CARD_SEEDS.iter().enumerate().map(|(i, (glyph, title, desc, palette, target))| {
        let (glyph_bg, glyph_fg) = GLYPH_PALETTE[*palette];
        LauncherCard {
            id: i as u64 + 1,
            idx: i as i32,
            glyph: (*glyph).into(),
            title: (*title).into(),
            desc: (*desc).into(),
            glyph_bg: glyph_bg.into(),
            glyph_fg: glyph_fg.into(),
            target: (*target).into(),
        }
    }).collect()
}

/// 皮肤序号，供视图级 `active_skin == index` 表达式驱动主题按钮激活环。
fn skin_index(skin: Skin) -> i32 {
    match skin {
        Skin::Blue => 0,
        Skin::Green => 1,
        Skin::Purple => 2,
    }
}

/// 主题按钮数据源；当前皮肤在文案后加 `✓` 并带激活隔离环，与参考 HTML 的激活态一致。
fn seed_themes(active: Skin) -> Vec<ThemeItem> {
    [Skin::Blue, Skin::Green, Skin::Purple].iter().enumerate().map(|(i, skin)| {
        // ring 作为表达式分支的字面量参与行烘值，故自带双引号（表达式不接受裸 `#`）。
        let (bg, ring) = match skin {
            Skin::Blue => ("#2f6fed", "\"#b9d2ff\""),
            Skin::Green => ("#0f9d6e", "\"#a6e3c8\""),
            Skin::Purple => ("#7a4fe8", "\"#d3c0fc\""),
        };
        let is_active = *skin == active;
        let tick = if is_active { " ✓" } else { "" };
        ThemeItem {
            id: i as u64 + 1,
            label: format!("{}{tick}", skin.label()),
            bg: bg.into(),
            skin: skin.name().into(),
            active: if is_active { 1 } else { 0 },
            ring: ring.into(),
        }
    }).collect()
}

/// 进入目标 home 页：目标根为 `Window` 则新开窗口，否则在当前窗口内原地替换
///（Android 单窗口恒为原地替换，不区分根类型）。
fn enter(ui_name: &str) {
    debug!("launcher enter: {}", ui_name);
    global_api::get_instance().navigate_to_view(ui_name);
}

/// 切换皮肤：由 `skin_store::apply` 同时安装命名 Theme 与 `set_style_tokens`，
/// 对已建视图重放 Style 规则并请求全量重绘，不重建 widget、不丢输入/滚动/分页状态。
fn switch_theme(name: &str) {
    debug!("launcher switch skin: {}", name);
    skin_store::apply(Skin::from_name(name));
}

/// 启动中心视图模型
#[view("ui/ac/launcher.ui")]
pub struct Launcher {
    /// 六列卡片网格的 Repeater 数据源
    pub cards: Vec<LauncherCard>,
    /// 主题条 Repeater 数据源（含当前皮肤 ✓ 标记）
    pub themes: Vec<ThemeItem>,
    /// 当前皮肤序号（0=默认蓝 / 1=护眼绿 / 2=典雅紫），驱动主题按钮激活隔离环
    pub active_skin: i32,
    /// 当前悬浮卡片行下标（-1 = 无悬浮）：驱动整卡上浮 2px、边框变色与「进入」按钮加深
    pub hovered_index: i32,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl Launcher {
    /// 视图创建：填充卡片与主题数据，首帧 Repeater 展开即得全部入口。
    async fn on_create(&mut self) {
        self.cards = seed_cards();
        self.themes = seed_themes(skin_store::current());
        self.active_skin = skin_index(skin_store::current());
        self.hovered_index = -1;
    }

    /// 卡片「进入 →」`@click`：反查被点项的目标视图名，单一回调驱动全部示例入口。
    #[callback]
    async fn goto_card(&mut self, event: &Event) {
        let widget_id = event.widget_id;
        match global_api::repeater_item_field(widget_id, "target") {
            Some(target) => enter(&target),
            None => debug!("launcher goto_card: 未反查到 Repeater 项 widget_id={}", widget_id),
        }
    }

    /// 整卡 `@mouseenter`：反查行下标，触发悬浮态重放（上浮 2px + 边框/按钮变色）。
    #[callback]
    async fn card_enter(&mut self, event: &Event) {
        if let Some(idx) = global_api::repeater_item_field(event.widget_id, "idx")
            && let Ok(i) = idx.parse::<i32>() {
                self.hovered_index = i;
            }
    }

    /// 整卡 `@mouseleave`：离开时清除悬浮态。
    #[callback]
    async fn card_leave(&mut self, _event: &Event) {
        self.hovered_index = -1;
    }

    /// 主题条按钮 `@click`：反查 `skin` 字段并切换皮肤，同时刷新 ✓ 激活标记。
    #[callback]
    async fn switch_theme_item(&mut self, event: &Event) {
        if let Some(skin) = global_api::repeater_item_field(event.widget_id, "skin") {
            switch_theme(&skin);
            self.active_skin = skin_index(skin_store::current());
            self.themes = seed_themes(skin_store::current());
        }
    }

    // 换肤演示兼容回调（供 Include common/theme_switch_bar.ui 的页面沿用同一入口）
    #[callback] pub async fn skin_blue(&mut self) { switch_theme("blue"); self.active_skin = 0; self.themes = seed_themes(Skin::Blue); }
    #[callback] pub async fn skin_green(&mut self) { switch_theme("green"); self.active_skin = 1; self.themes = seed_themes(Skin::Green); }
    #[callback] pub async fn skin_purple(&mut self) { switch_theme("purple"); self.active_skin = 2; self.themes = seed_themes(Skin::Purple); }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;
    use super::{CARD_SEEDS, seed_cards, seed_themes, Skin};

    #[test]
    fn launcher_is_registered_and_window_root() {
        let v = global_api::create_view("ui/ac/launcher")
            .expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "launcher empty content");
        // 启动页根为 Window，可作为独立起始窗口。
        assert!(global_api::check_ui_is_window_root("ui/ac/launcher"));
        // 网格 + Repeater 数据驱动，不再逐卡片堆叠。
        assert!(ui.contains("GridLayout {"), "missing GridLayout");
        assert!(ui.contains("columns: 6"), "missing 6-column grid");
        assert!(ui.contains("model: {{cards}}"), "missing cards Repeater");
        assert!(ui.contains("model: {{themes}}"), "missing themes Repeater");
        assert!(ui.contains("@click: \"goto_card\""), "missing unified card callback");
        assert!(ui.contains("@click: \"switch_theme_item\""), "missing unified theme callback");
    }

    #[test]
    fn card_seed_targets_cover_all_examples_without_duplicates() {
        assert_eq!(CARD_SEEDS.len(), 30, "应保留全部 30 个示例入口");
        let cards = seed_cards();
        let mut targets = std::collections::HashSet::new();
        for card in &cards {
            assert!(targets.insert(card.target.as_str()), "重复目标视图：{}", card.target);
            assert!(!card.glyph.is_empty() && !card.title.is_empty() && !card.desc.is_empty());
            assert_eq!(card.glyph_bg.len(), 7, "字形底色应为 #rrggbb");
            assert_eq!(card.glyph_fg.len(), 7, "字形文字色应为 #rrggbb");
        }
        assert!(targets.contains("ui/ac/all_components"));
        assert!(targets.contains("ui/exam/exam_home"));
        assert!(targets.contains("ui/ac/verify_59_62"));
        assert!(targets.contains("ui/ac/borderless_window"));
    }

    #[test]
    fn theme_seed_marks_only_active_skin() {
        let themes = seed_themes(Skin::Blue);
        assert_eq!(themes.len(), 3);
        assert_eq!(themes[0].label, "默认蓝 ✓");
        assert_eq!(themes[0].active, 1);
        assert_eq!(themes[1].label, "护眼绿");
        assert_eq!(themes[1].active, 0);
        assert_eq!(themes[2].label, "典雅紫");
        assert_eq!(themes[2].active, 0);
        assert_eq!(themes[0].skin, "blue");
    }

    fn grid_component_mut(
        comps: &mut [huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component],
    ) -> Option<&mut huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component> {
        for c in comps.iter_mut() {
            if c.tag == "GridLayout" { return Some(c); }
            if let Some(found) = grid_component_mut(&mut c.children) { return Some(found); }
        }
        None
    }

    fn grid_layout_result<'a>(
        results: &'a [huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult],
    ) -> Option<&'a huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult> {
        for r in results {
            if r.name == "GridLayout" { return Some(r); }
            if let Some(found) = grid_layout_result(&r.children) { return Some(found); }
        }
        None
    }

    /// 模拟 Repeater 把 30 份委托卡片注入 GridLayout 后，布局引擎应给出 6 列 × 5 行等宽网格。
    #[test]
    fn card_grid_layout_places_thirty_cards_in_six_by_five() {
        use huiyu_gui::huiyu_gui_ui::tree::{locate::locate, tokenizer::parse_layout};

        let v = global_api::create_view("ui/ac/launcher").expect("launcher not registered");
        let mut tree = parse_layout(&v.get_ui_content());
        let grid = grid_component_mut(&mut tree).expect("missing GridLayout");
        let rep_idx = grid.children.iter().position(|c| c.tag == "Repeater").expect("missing Repeater");
        let delegate = grid.children[rep_idx].children[0].clone();
        grid.children.remove(rep_idx);
        for i in 0..30 {
            let mut card = delegate.clone();
            card.id = 100_000 + i as u64;
            grid.children.push(card);
        }

        let layouts = locate(&tree);
        let grid_r = grid_layout_result(&layouts).expect("missing GridLayout layout");
        assert_eq!(grid_r.children.len(), 30, "应展开 30 张卡片");
        let xs: std::collections::BTreeSet<i32> = grid_r.children.iter().map(|c| c.x.round() as i32).collect();
        let ys: std::collections::BTreeSet<i32> = grid_r.children.iter().map(|c| c.y.round() as i32).collect();
        assert_eq!(xs.len(), 6, "应有 6 列：{xs:?}");
        assert_eq!(ys.len(), 5, "应有 5 行：{ys:?}");
        let first = &grid_r.children[0];
        assert!((first.x - grid_r.x).abs() < 1.0, "首卡应贴网格左缘");
        assert!((first.y - grid_r.y).abs() < 1.0, "首卡应贴网格上缘");
        assert!((first.width - 192.67).abs() < 1.0, "单卡宽应约 192.67（外边距 32px），实得 {}", first.width);
        assert!((first.height - 154.0).abs() < 1.0, "单卡高应约 154，实得 {}", first.height);
        // 6 列 × 5 行无越界：最右下卡片仍落在网格盒内
        let last = &grid_r.children[29];
        assert!(last.x + last.width <= grid_r.x + grid_r.width + 1.0, "末列越界");
        assert!(last.y + last.height <= grid_r.y + grid_r.height + 1.0, "末行越界");
    }
}
