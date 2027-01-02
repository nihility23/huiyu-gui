#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    fn divider_with_text() -> Divider {
        // x=0, y=0, width=100, height=20
        let mut d = Divider::with_text(0.0, 0.0, 100.0, 20.0, "标题");
        d.text_align = "center".to_string();
        d
    }

    #[test]
    fn compute_text_x_center_is_backward_compatible() {
        let d = divider_with_text();
        // 居中：x + (width - text_width)/2 = 0 + (100-20)/2 = 40
        assert_eq!(d.compute_text_x(20.0, 0.0, 100.0), 40.0);
    }

    #[test]
    fn compute_text_x_left_uses_offset_from_start() {
        let mut d = divider_with_text();
        d.set_text_align("left");
        d.set_text_offset(10.0);
        // 左：line_start(0) + offset(10) = 10
        assert_eq!(d.compute_text_x(20.0, 0.0, 100.0), 10.0);
    }

    #[test]
    fn compute_text_x_right_uses_offset_from_end() {
        let mut d = divider_with_text();
        d.set_text_align("RIGHT"); // 大小写归一
        d.set_text_offset(10.0);
        // 右：line_end(100) - offset(10) - text_width(20) = 70
        assert_eq!(d.compute_text_x(20.0, 0.0, 100.0), 70.0);
    }

    #[test]
    fn compute_text_x_respects_margin() {
        let mut d = divider_with_text();
        d.set_margin(5.0);
        d.set_text_align("left");
        d.set_text_offset(0.0);
        // line_start = x + margin = 5；左：5 + 0 = 5
        assert_eq!(d.compute_text_x(20.0, 5.0, 95.0), 5.0);
    }

    #[test]
    fn set_text_offset_clamps_negative() {
        let mut d = divider_with_text();
        d.set_text_offset(-30.0);
        assert_eq!(d.text_offset, 0.0);
    }

    #[test]
    fn set_attr_routes_new_attrs() {
        let mut d = divider_with_text();
        d.set_attr("text-align", "left");
        d.set_attr("text-offset", "24px");
        assert_eq!(d.text_align, "left");
        assert_eq!(d.text_offset, 24.0);
    }

    #[test]
    fn compute_text_y_centers_glyph_midline_on_the_line() {
        let mut d = divider_with_text();
        d.set_font_size(20.0);
        // 线中点 20：文字顶端 = 20 − 20 × 0.575 = 8.5，墨迹中心正好落回 20（线上）；
        // 旧实现取 20 + 20/2 = 30，相当于把文字顶边贴在线上、整段沉到线下方。
        assert!((d.compute_text_y(20.0) - 8.5).abs() < 1e-4);
    }

    #[test]
    fn effective_thickness_never_collapses_to_zero() {
        let mut d = divider_with_text();
        // 0.5px 若直接截断成 0，整条线会消失
        d.set_thickness(0.5);
        assert_eq!(d.effective_thickness(), 1);
        d.set_thickness(0.0);
        assert_eq!(d.effective_thickness(), 1);
        d.set_thickness(2.4);
        assert_eq!(d.effective_thickness(), 2);
        d.set_thickness(3.0);
        assert_eq!(d.effective_thickness(), 3);
    }

    #[test]
    fn set_attr_routes_text_font_size_and_color() {
        let mut d = divider_with_text();
        d.set_attr("font-size", "18px");
        d.set_attr("text-color", "#ff0000");
        assert_eq!(d.font_size, 18.0);
        assert_eq!((d.text_color.red, d.text_color.green, d.text_color.blue), (255, 0, 0));
        // 与线条颜色互不影响
        assert_eq!((d.color.red, d.color.green, d.color.blue), (80, 80, 90));
    }

    #[test]
    fn set_font_size_clamps_non_positive() {
        let mut d = divider_with_text();
        d.set_font_size(0.0);
        assert_eq!(d.font_size, 1.0);
    }
}
