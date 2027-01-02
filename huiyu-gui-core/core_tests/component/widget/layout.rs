#[cfg(test)]
mod layout_set_attr_tests {
    use super::*;
    use crate::component::widget::layout::LayoutType::VLayout;

    /// 回归护栏：容器 `background-color` 的运行期写入必须落到字段（改造前被默认实现吞掉）。
    #[test]
    fn background_color_binding_lands_on_field() {
        let mut l = Layout::new(VLayout, 0.0, 0.0, 100.0, 40.0);
        assert!(l.background.is_none());
        l.set_attr("background-color", "#fef3c7");
        match l.background.clone().expect("运行期写入背景应落到字段") {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(0xfe, 0xf3, 0xc7)),
            other => panic!("预期纯色, 实得 {:?}", other),
        }
        // 同属性换值：绑定重放的第二次写入应覆盖前值（面板轮转取色的取证读数）
        l.set_attr("background-color", "#dbeafe");
        match l.background.clone().unwrap() {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(0xdb, 0xea, 0xfe)),
            other => panic!("预期纯色, 实得 {:?}", other),
        }
        // 渐变串与 `background` 别名同样可用
        l.set_attr("background", "linear-gradient(to right, #ff0000, #0000ff)");
        assert!(matches!(l.background, Some(ColorStyle::Gradient(_))));
        // 非法值不得把已有外观擦成「未设置」
        l.set_attr("background-color", "not-a-color");
        assert!(matches!(l.background, Some(ColorStyle::Gradient(_))));
    }

    /// 边框需宽、色齐备才绘：`border-color` 缺省补 1px，`border-width` 只改宽度不动色。
    #[test]
    fn border_width_and_color_combine_runtimely() {
        let mut l = Layout::new(VLayout, 0.0, 0.0, 100.0, 40.0);
        l.set_attr("border-width", "3px");
        assert_eq!(l.border_width, Some(3.0));
        assert!(l.border_color.is_none(), "只给宽度时不该凭空造出边框颜色");

        l.set_attr("border-color", "#ff0000");
        assert_eq!(l.border_width, Some(3.0), "补色不应把已声明的宽度重置为缺省");
        match l.border_color.clone().unwrap() {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(255, 0, 0)),
            other => panic!("预期纯色, 实得 {:?}", other),
        }

        // 全新容器只写色 → 宽度缺省 1px（与构建期工厂一致）
        let mut fresh = Layout::new(VLayout, 0.0, 0.0, 100.0, 40.0);
        fresh.set_attr("border-color", "#00ff00");
        assert_eq!(fresh.border_width, Some(1.0));

        fresh.set_attr("border-radius", "8");
        assert_eq!(fresh.border_radius, Some(8.0));
    }

    /// 盒阴影走同一解析内核；`"none"` 视为撤销。
    #[test]
    fn box_shadow_parses_and_none_clears() {
        let mut l = Layout::new(VLayout, 0.0, 0.0, 100.0, 40.0);
        l.set_attr("box-shadow", "2px 4px 6px 0px #00000040");
        let sh = l.box_shadow.expect("合法阴影串应解析出值");
        assert_eq!((sh.offset_x, sh.offset_y, sh.blur, sh.spread), (2.0, 4.0, 6.0, 0.0));
        l.set_attr("box-shadow", "none");
        assert!(l.box_shadow.is_none());
    }

    /// 未识别属性回落公共兜底：`width`/`height` 仍然生效（override 不得丢 trait 默认行为）。
    #[test]
    fn unknown_attr_falls_back_to_common_geometry_handling() {
        let mut l = Layout::new(VLayout, 0.0, 0.0, 100.0, 40.0);
        l.set_attr("width", "180px");
        l.set_attr("height", "64");
        assert_eq!(l.get_size(), (180.0, 64.0));
        l.set_attr("opacity", "128");
        assert_eq!(
            l.get_size(),
            (180.0, 64.0),
            "opacity 由 registry 拦截腿落全局唯一真源，控件侧必须是 no-op（接了就会与渲染层相乘双暗）"
        );
    }

    /// advice §67 门禁①：`weight` / `space` 的运行期写入必须落字段并置「待重排」。
    /// 改前落到 `widget_common_attr` 的 `_ => {}`，静默丢弃。
    #[test]
    fn layout_weight_and_space_land_with_dirty_flag() {
        let mut l = Layout::new(VLayout, 0.0, 0.0, 300.0, 40.0);
        assert_eq!(l.layout_overrides(), (None, None, None), "新建容器不应带任何覆盖值");

        l.set_attr("weight", "30");
        l.set_attr("space", "12px");
        assert_eq!(l.layout_overrides(), (Some(30.0), None, Some(12.0)));
        assert!(l.take_layout_dirty(), "写入布局属性后必须置「待重排」");
        assert!(!l.take_layout_dirty(), "take 语义：读过即清，避免反复重排");

        // 负权重钳到 0（CSS/DSL 不接受负值；钳位而不是写坏几何）
        l.set_attr("weight", "-5");
        assert_eq!(l.weight, Some(0.0));
    }

    /// advice §67 门禁②：`padding` 简写按 CSS 语义展开（1/2/3/4 值），单边写入在既有四边
    /// 基础上只改一侧；非法值不落字段（不得静默当 0 写进去）。
    #[test]
    fn layout_padding_shorthand_and_single_edges() {
        let mut l = Layout::new(VLayout, 0.0, 0.0, 300.0, 200.0);

        l.set_attr("padding", "8");
        assert_eq!(l.padding, Some((8.0, 8.0, 8.0, 8.0)), "1 值 ⇒ 四边同值");

        l.set_attr("padding", "8 12");
        assert_eq!(l.padding, Some((12.0, 8.0, 12.0, 8.0)), "2 值 ⇒ 上下 / 左右");

        l.set_attr("padding", "1 2 3");
        assert_eq!(l.padding, Some((2.0, 1.0, 2.0, 3.0)), "3 值 ⇒ 上 / 左右 / 下");

        l.set_attr("padding", "1 2 3 4");
        assert_eq!(l.padding, Some((4.0, 1.0, 2.0, 3.0)), "4 值 ⇒ 上 / 右 / 下 / 左");

        // 单边写入：只改一侧，其余沿用上次的四边
        l.set_attr("padding-left", "20px");
        assert_eq!(l.padding, Some((20.0, 1.0, 2.0, 3.0)));

        // 非法值：字段保持不变（不得把布局静默改成 0）
        let before = l.padding;
        l.set_attr("padding", "abc");
        assert_eq!(l.padding, before, "非法 padding 不应改动既有值");
    }
}
