//! 文本溢出与测量演示页（M35·P2/P4，五处同步的 ⑤）
//!
//! 把 M35 本轮交付、此前只散落在文档与无头单测里的三组语义落到一块可目视对照的页面：
//! - **① elide 三档**（`start` / `middle` / `end`）：单行、固定 300px、同一段长文，只差省略号位置；
//! - **② max-lines**：多行折行后限最多 2 行、末行按 elide 补 `…`（渲染侧与 `wrap_content` 盒高同源）；
//! - **③ measure_text**：命令式测量读数，复用布局侧 `content_size_with_context` 的同一估算出口。
//!
//! `elide` / `max-lines` 六件通用（Label / Text / Button / Tab 页签 / Table 单元格 / List 行），
//! 本页以 Label + Button 代表，其余走同一套 [`text_overflow::wrap_and_elide`]。emoji / 图标 run 切段
//! 靠 cosmic-text 逐 codepoint 字体回退（缺字体不 panic）；逗号回退链作用于**主题级** font_family，
//! 非 per-label 渲染属性，故本页不以单条 `font-family` 误导，只在混排文本里实证 run 回退。
//!
//! 根为 `VLayout`（非 `Window`）：原地进入、「← 返回首页」走
//! `navigate_to_view_in_place("ui/ac/launcher")`，与 `layout_justify` 页同一导航口径。
//! UI 见 `assets/ui/ac/text_overflow.ui`。
//!
//! [`text_overflow::wrap_and_elide`]: ../../huiyu-gui-core/src/component/widget/text_overflow.rs

use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::global_api::{measure_text, MeasureStyle};
use huiyu_gui::huiyu_gui_macros::view;

/// 演示用样本文本（多行 `max-lines` 与 `measure_text` 共用同一段，便于对照口径）。
const SAMPLE: &str = "这是一段较长的说明文字，用来演示 measure_text 与 max-lines 的口径；按固定宽折行后行数由估算给。";

/// 测量读数行（纯函数，便于无头断言）：把 `measure_text` 的 `(w, h)` 拼成一句诚实说明。
/// 明示这是**布局侧启发式估算**（CJK≈1em、其余≈0.75em），非渲染侧真实字形 shaping。
fn measure_line(text: &str, w: f32, h: f32, max_width: f32, line_height: f32) -> String {
    let lines = if line_height > 0.0 { (h / line_height).round() as i32 } else { 1 };
    format!(
        "measure_text(样本文本 {} 字, max_width={max_width:.0}px, 行高={line_height:.0}px) ⇒ 自然宽 w≈{w:.0}px、估高 h≈{h:.0}px（≈{lines} 行）。注：布局侧启发式估算，非像素级真机度量。",
        text.chars().count()
    )
}

/// 文本溢出与测量视图模型（①②④为静态 DSL，⑤的读数由 `on_create` 计算后经 `{{measure_reading}}` 绑定）。
#[view("ui/ac/text_overflow.ui")]
pub struct TextOverflowDemo {
    /// `measure_text` 读数展示行（`{{measure_reading}}`）。
    pub measure_reading: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl TextOverflowDemo {
    /// 「← 返回首页」：本页根为 VLayout，原地替换回启动中心（不新开窗口）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：算一次 `measure_text` 读数并绑定到展示行（与页面里那段多行 Label 的盒高同源）。
    async fn on_create(&mut self) {
        self.refresh_measure();
    }
}

impl TextOverflowDemo {
    /// 用 `measure_text` 门面量一段样本文本，把读数写进绑定字段。
    /// 口径与 `.ui` 里那段 `max-lines`/`multiline` 演示文本一致（12px、行高 16、宽 380px）。
    fn refresh_measure(&mut self) {
        let max_width = 380.0;
        let line_height = 16.0;
        let style = MeasureStyle {
            font_size: 12.0,
            multiline: true,
            line_height,
            ..Default::default()
        };
        let (w, h) = measure_text(SAMPLE, &style, max_width);
        self.measure_reading = measure_line(SAMPLE, w, h, max_width, line_height);
    }
}

#[cfg(test)]
mod tests {
    use super::{measure_line, SAMPLE};
    use huiyu_gui::core::common::global_api::{measure_text, MeasureStyle};

    /// 门禁：本页须真的把「elide 三档 + max-lines + measure_text 绑定 + 返回首页」写进 `.ui`，
    /// 且根为 VLayout（原地导航口径），不退化成纯静态文本。
    #[test]
    fn text_overflow_view_is_registered_and_wires_semantics() {
        let v = huiyu_gui::core::common::global_api::create_view("ui/ac/text_overflow")
            .expect("view 'ac/text_overflow' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "text_overflow empty content");
        assert!(!huiyu_gui::core::common::global_api::check_ui_is_window_root("ui/ac/text_overflow"), "根应为 VLayout");
        // elide 三档 + max-lines 全部落到页面
        for form in ["elide: end", "elide: start", "elide: middle", "max-lines: 2", "multiline: true"] {
            assert!(ui.contains(form), "页面缺少声明: {form}");
        }
        // measure_text 读数绑定 + 返回回调
        assert!(ui.contains("{{measure_reading}}"), "missing measure_text 绑定");
        assert!(ui.contains("goto_examples_home"), "missing 返回首页回调");
    }

    /// `measure_text` 门面在页面口径下给出合理读数（宽≈整段估算宽、高为正且随 max_width 折行放大）。
    #[test]
    fn measure_text_reads_are_sane_for_page_sample() {
        let style = MeasureStyle { font_size: 12.0, multiline: true, line_height: 16.0, ..Default::default() };
        // 窄容器折更多行 ⇒ 高不减；单行高≈font_size。
        let (w_wide, h_wide) = measure_text(SAMPLE, &style, 380.0);
        let (_w_narrow, h_narrow) = measure_text(SAMPLE, &style, 120.0);
        assert!(w_wide > 0.0, "自然宽应为正");
        assert!(h_wide >= 16.0, "多行高至少一行行高");
        assert!(h_narrow > h_wide, "更窄容器折更多行 ⇒ 更高");
    }

    /// 读数行格式化诚实标注口径（含「估算」「非像素级」字样），且把行数换算进文案。
    #[test]
    fn measure_line_formats_honestly() {
        let line = measure_line("abcd", 48.0, 32.0, 200.0, 16.0);
        assert!(line.contains("w≈48"), "应含宽度读数: {line}");
        assert!(line.contains("2 行"), "32/16 应换算成 2 行: {line}");
        assert!(line.contains("估算") && line.contains("非像素级"), "须诚实标注口径边界: {line}");
    }
}
