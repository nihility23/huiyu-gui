//! 布局属性绑定示例（改造阶段2 · Phase 2）
//!
//! 演示两类属性都能用 `{{}}` 绑定模型字段并实时生效：
//!
//! 1. **布局类绑定**（`width / height / padding`）：这类属性由 `locate.rs` 在组件【构建之前】
//!    消费以决定各组件矩形，绑定值一旦变化必须【整树重排】。框架侧走
//!    `widget_factory.rs::apply_layout_bindings`：把各布局绑定按模型当前值解析为具体量
//!    （`220px`/`match_parent`/`weight` 等），写回组件属性树克隆，以当前窗口尺寸重跑 `locate`，
//!    再复用与窗口 resize 相同的整树重建管线重排并重绘——因而最大化、滚动偏移等状态不丢。
//!    - **内边距的可见化**：外层绑定盒为蓝色实底容器，`padding` 使其内部白色块内缩，
//!      `padding` 越大四周蓝色环越厚，效果一眼可见（单个实心 Label 上 padding 无从观察）。
//!
//! 2. **普通属性绑定**（`background-color / color`）：经 `apply_attr_bindings → set_widget_attr`
//!    → `Label::set_bound_attr`（[`BindableWidget`] 派生宏按 kebab 名 `background-color`/`color`
//!    解析颜色回填）。注意：容器 `Layout` 的 `set_attr` 只兜底 `width/height`，不认背景色，
//!    故颜色绑定演示挂在 `Label` 上。
//!
//! 本视图字段均为 `String`（`#[view]` 宏支持基元/String）：尺寸/内边距既作布局绑定源又作展示文本；
//! 颜色字段既作颜色绑定源又作展示文本。相邻 `weight:1` 弹性区随绑定盒变宽被压缩，体现“重排兄弟”。

use tracing::debug;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_macros::view;

/// 布局属性绑定演示视图模型
#[view("ac/layout_bind.ui")]
pub struct LayoutBindDemo {
    /// 绑定盒宽度（布局绑定源，形如 `"220px"`），驱动外层 `width: {{box_w}}`
    pub box_w: String,
    /// 绑定盒高度（布局绑定源，形如 `"160px"`），驱动外层 `height: {{box_h}}`
    pub box_h: String,
    /// 绑定盒内边距（布局绑定源，形如 `"24px"`），驱动外层 `padding: {{box_pad}}`
    pub box_pad: String,
    /// 内部色块背景色（普通属性绑定源，形如 `"#409EFF"`），驱动 `background-color: {{box_bg}}`
    pub box_bg: String,
    /// 内部色块文字色（普通属性绑定源，形如 `"#ffffff"`），驱动 `color: {{box_fg}}`
    pub box_fg: String,
}

/// 背景色轮换调色板（十六进制字符串，与初值一致）
const BG_PALETTE: [&str; 5] = ["#409EFF", "#67C23A", "#E6A23C", "#F56C6C", "#9254de"];
/// 文字色调换调色板
const FG_PALETTE: [&str; 4] = ["#ffffff", "#1f2329", "#409EFF", "#e91e63"];

#[huiyu_gui_macros::view_impl]
impl LayoutBindDemo {
    /// 视图创建：初始化各绑定字段（注册流程随后应用初值完成首帧重排）
    async fn on_create(&mut self) {
        debug!("[LayoutBindDemo] View created");
        self.box_w = "220px".to_string();
        self.box_h = "160px".to_string();
        self.box_pad = "24px".to_string();
        self.box_bg = BG_PALETTE[0].to_string();
        self.box_fg = FG_PALETTE[0].to_string();
    }

    /// 返回首页（当前窗口内原地替换，不新建窗口）
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[LayoutBindDemo] back to launcher");
        Application::get_instance().navigate_to_view_in_place("ac/launcher");
    }

    // ===== 布局类绑定：宽 / 高 / 内边距 =====

    /// 加宽 40px（clamp 到 120..420）
    #[callback]
    async fn widen(&mut self) {
        self.box_w = px(self.num(&self.box_w) + 40.0, 120.0, 420.0);
    }

    /// 变窄 40px
    #[callback]
    async fn narrow(&mut self) {
        self.box_w = px(self.num(&self.box_w) - 40.0, 120.0, 420.0);
    }

    /// 增高 30px（clamp 到 90..300）
    #[callback]
    async fn taller(&mut self) {
        self.box_h = px(self.num(&self.box_h) + 30.0, 90.0, 300.0);
    }

    /// 减高 30px
    #[callback]
    async fn shorter(&mut self) {
        self.box_h = px(self.num(&self.box_h) - 30.0, 90.0, 300.0);
    }

    /// 内边距 +8px（clamp 到 0..48）
    #[callback]
    async fn more_pad(&mut self) {
        self.box_pad = px(self.num(&self.box_pad) + 8.0, 0.0, 48.0);
    }

    /// 内边距 −8px
    #[callback]
    async fn less_pad(&mut self) {
        self.box_pad = px(self.num(&self.box_pad) - 8.0, 0.0, 48.0);
    }

    // ===== 普通属性绑定：背景色 / 文字色 =====

    /// 轮换内部色块背景色
    #[callback]
    async fn cycle_bg(&mut self) {
        self.box_bg = next_in(&BG_PALETTE, &self.box_bg).to_string();
    }

    /// 轮换内部色块文字色
    #[callback]
    async fn cycle_fg(&mut self) {
        self.box_fg = next_in(&FG_PALETTE, &self.box_fg).to_string();
    }

    /// 恢复初值
    #[callback]
    async fn reset(&mut self) {
        self.box_w = "220px".to_string();
        self.box_h = "160px".to_string();
        self.box_pad = "24px".to_string();
        self.box_bg = BG_PALETTE[0].to_string();
        self.box_fg = FG_PALETTE[0].to_string();
    }
}

/// 辅助：从 `"220px"` 取数值。
impl LayoutBindDemo {
    fn num(&self, s: &str) -> f32 {
        s.trim().trim_end_matches("px").trim().parse().unwrap_or(0.0)
    }
}

/// 数值 → clamp → `"Npx"` 字符串。
fn px(v: f32, lo: f32, hi: f32) -> String {
    format!("{}px", v.clamp(lo, hi) as i32)
}

/// 在调色板内取当前值的下一个（找不到则从头开始，实现循环轮换）。
fn next_in<'a>(palette: &'a [&'a str], current: &str) -> &'a str {
    let cur = current.trim();
    match palette.iter().position(|c| c.eq_ignore_ascii_case(cur)) {
        Some(i) => palette[(i + 1) % palette.len()],
        None => palette[0],
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui_core::ui::widget_factory::WidgetFactory;

    #[test]
    fn layout_bind_view_is_registered_and_window_root() {
        let v = WidgetFactory::create_view("ac/layout_bind")
            .expect("view 'ac/layout_bind' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "layout_bind empty content");
        assert!(WidgetFactory::check_ui_is_window_root("ac/layout_bind"));
        // 布局绑定源字段以未加引号的整体插值出现在 width/height/padding 上
        assert!(ui.contains("width: {{box_w}}"), "missing width layout binding");
        assert!(ui.contains("height: {{box_h}}"), "missing height layout binding");
        assert!(ui.contains("padding: {{box_pad}}"), "missing padding layout binding");
        // 普通属性绑定（颜色）
        assert!(ui.contains("background-color: {{box_bg}}"), "missing bg binding");
        assert!(ui.contains("color: {{box_fg}}"), "missing fg binding");
        // 控制回调齐备
        for h in ["widen", "narrow", "taller", "shorter", "more_pad", "less_pad", "cycle_bg", "cycle_fg", "reset"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }
}
