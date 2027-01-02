#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    #[test]
    fn center_horizontal_is_backward_compatible() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.text_position = "center".to_string();
        let (x, y) = p.compute_text_pos(10.0, 30.0);
        assert_eq!(x, (200.0 - 30.0) / 2.0); // 85，与旧渲染一致
        assert_eq!(y, (20.0 - 10.0) / 2.0);   // 5
    }

    #[test]
    fn start_horizontal_uses_pad() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.text_position = "start".to_string();
        let (x, _) = p.compute_text_pos(10.0, 30.0);
        assert_eq!(x, 4.0);
    }

    #[test]
    fn end_horizontal_uses_track_right_minus_pad() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.text_position = "end".to_string();
        let (x, _) = p.compute_text_pos(10.0, 30.0);
        assert_eq!(x, 200.0 - 30.0 - 4.0); // 166
    }

    #[test]
    fn end_vertical_is_at_top() {
        let mut p = Progress::new(0.0, 0.0, 20.0, 200.0);
        p.orientation = LayoutDirection::Vertical;
        p.text_position = "end".to_string();
        let (_, y) = p.compute_text_pos(10.0, 8.0);
        assert_eq!(y, 4.0); // 顶部（垂直填充自底向上，end=顶）
    }

    #[test]
    fn start_vertical_is_at_bottom() {
        let mut p = Progress::new(0.0, 0.0, 20.0, 200.0);
        p.orientation = LayoutDirection::Vertical;
        p.text_position = "start".to_string();
        let (_, y) = p.compute_text_pos(10.0, 8.0);
        assert_eq!(y, 200.0 - 10.0 - 4.0); // 底部
    }

    #[test]
    fn set_attr_binds_text_position() {
        let mut p = Progress::new(0.0, 0.0, 200.0, 20.0);
        p.set_attr("text-position", "end");
        assert_eq!(p.text_position, "end");
    }
}
