#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    /// orientation 经派生宏被跳过（枚举类型不解析），须由 set_attr 动态绑定路径手动解析；
    /// 本测试锁定「双路径铁律」：`set_attr("orientation", ...)` 能真的切换方向，
    /// 而非恒为水平（仅 create_widget 静态字面量路径生效）。
    #[test]
    fn set_attr_orientation_binds_vertical_and_horizontal() {
        let mut s = Slider::new(0.0, 0.0, 40.0, 160.0);
        assert_eq!(s.orientation, LayoutDirection::Horizontal, "默认应为水平");

        s.set_attr("orientation", "vertical");
        assert_eq!(s.orientation, LayoutDirection::Vertical, "vertical 应切到竖直");

        s.set_attr("orientation", "V");
        assert_eq!(s.orientation, LayoutDirection::Vertical, "大写 V 别名亦应识别为竖直");

        s.set_attr("orientation", "horizontal");
        assert_eq!(s.orientation, LayoutDirection::Horizontal, "horizontal 应切回水平");

        // direction 作为别名同样走同一分支；非法值兜底为水平。
        s.set_attr("direction", "vertical");
        assert_eq!(s.orientation, LayoutDirection::Vertical, "direction 别名应生效");
        s.set_attr("orientation", "diagonal");
        assert_eq!(s.orientation, LayoutDirection::Horizontal, "未知值应兜底为水平");
    }

    /// 区间模式：开启后事件载荷为 Array([下界, 上界])，且上界初值拉到 max
    #[test]
    fn range_mode_event_value_is_array_of_bounds() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        s.set_attr("range", "true");
        assert!(s.range, "range=true 应进入区间模式");
        assert_eq!(s.end_value, s.max_value, "开启区间时上界应默认拉到 max");

        match s.event_value() {
            Value::Array(v) => {
                assert_eq!(v.len(), 2, "区间事件载荷应含两个值");
                assert_eq!(v[0].as_f32(), Some(s.value));
                assert_eq!(v[1].as_f32(), Some(s.end_value));
            }
            _ => panic!("区间模式事件载荷应为 Array"),
        }
    }

    /// 单值模式事件载荷仍是标量 F32（不回归）
    #[test]
    fn single_mode_event_value_is_scalar() {
        let s = Slider::new(0.0, 0.0, 200.0, 20.0);
        assert!(!s.range);
        match s.event_value() {
            Value::F32(v) => assert_eq!(v, s.value),
            _ => panic!("单值模式事件载荷应为 F32"),
        }
    }

    /// end-value 需夹取到 [value, max]，且不得越过下界
    #[test]
    fn set_attr_end_value_clamps_between_value_and_max() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        s.set_attr("min", "0");
        s.set_attr("max", "100");
        s.set_attr("value", "40");
        s.set_attr("range", "true");
        s.set_attr("end-value", "999");
        assert_eq!(s.end_value, 100.0, "上界超过 max 应夹到 max");
        s.set_attr("end-value", "10");
        assert_eq!(s.end_value, 40.0, "上界低于下界应回夹到 value");
    }

    /// handle-shape / show-marks / range-color 走派生宏绑定（kebab-case）
    #[test]
    fn style_attrs_are_bindable() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        s.set_attr("handle-shape", "circle");
        assert!(s.handle_is_circle(), "circle 应识别为圆形手柄");
        s.set_attr("handle-shape", "rect");
        assert!(!s.handle_is_circle(), "rect 应为矩形手柄");

        s.set_attr("show-marks", "true");
        assert!(s.show_marks, "show-marks 布尔应绑定生效");

        s.set_attr("range-color", "#ff0000");
        assert_eq!(s.range_color, Some(Color::rgb(255, 0, 0)), "range-color 应解析为红色");
    }

    /// 区间模式拖拽比较键：仅下界或上界变化都应视为改变，且单值模式不因子哨兵恒变
    #[test]
    fn drag_key_detects_bound_change_only() {
        let mut s = Slider::new(0.0, 0.0, 200.0, 20.0);
        let before = s.drag_key();
        s.set_value(s.value);
        assert_eq!(s.drag_key(), before, "单值模式重复设同值不应判定为变化");

        s.set_attr("range", "true");
        s.set_end_value(70.0);
        let before_r = s.drag_key();
        s.set_end_value(80.0);
        assert_ne!(s.drag_key(), before_r, "区间上界变化应判定为变化");
    }
}
