//! 布局容器控件模块
//! 提供通用的布局容器组件，支持垂直布局、水平布局、盒式布局、网格布局和叠放布局

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::Widget;

/// 布局类型枚举
/// 定义容器支持的三种布局模式
pub enum LayoutType {
    /// 垂直布局：子组件从上到下排列
    VLayout,
    /// 水平布局：子组件从左到右排列
    HLayout,
    /// 盒式布局：灵活的盒子模型布局
    BoxLayout,
    /// 网格布局：子组件按等宽等高单元格行列排布
    GridLayout,
    /// 叠放布局（帧布局）：所有子组件叠放于容器同一区域，按 .ui 声明顺序绘制（后声明者覆盖于上层）；
    /// 子组件可通过自身 h-align/v-align 在框内对齐，默认左上角
    FrameLayout,
    /// 叠放容器（M29·G4 StackLayout）：与 BoxLayout/FrameLayout 同族叠放语义，但「只渲染当前页」——
    /// 非当前页由构建期 `fold_stack_layouts` 折叠成 `hidden`，不建控件、不进渲染（懒渲染）。
    /// 渲染口径与 BoxLayout 一致（仅背景/边框/阴影，子件独立成 widget），故本类型仅作语义标识、不参与渲染分支。
    StackLayout,
}

/// 盒阴影（CSS `box-shadow` 近似）。软渲管线无模糊原语，渲染时按 `blur` 切成
/// 多层同心圆角矩形叠加、由外向内逐层累加透明度，逼近高斯衰减的柔和投影。
#[derive(Clone, Copy, Debug)]
pub struct BoxShadow {
    /// 水平偏移（px，正向右）
    pub offset_x: f32,
    /// 垂直偏移（px，正向下）
    pub offset_y: f32,
    /// 模糊半径（px，0 = 硬边投影）
    pub blur: f32,
    /// 扩散半径（px，正向外扩张、负向内收缩）
    pub spread: f32,
    /// 阴影颜色（其 alpha 决定投影浓度）
    pub color: Color,
}

/// 布局容器结构体
/// 一个通用容器组件，用于组织和排列其他UI元素
pub struct Layout {
    /// 容器的x坐标位置
    pub x: f32,
    /// 容器的y坐标位置
    pub y: f32,
    /// 容器的宽度
    pub width: f32,
    /// 容器的高度
    pub height: f32,
    /// 布局类型（垂直/水平/盒式/网格/叠放）
    pub layout_type: LayoutType,
    /// 背景颜色（可选，支持纯色与 linear-gradient 渐变）
    pub background: Option<ColorStyle>,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持纯色与 linear-gradient 渐变）
    pub border_color: Option<ColorStyle>,
    /// 边框圆角半径（可选）
    pub border_radius: Option<f32>,
    /// 盒阴影（可选，DSL `box-shadow: "偏移X 偏移Y 模糊 扩散 颜色"`，绘制于背景之下）
    pub box_shadow: Option<BoxShadow>,
}

impl Layout {
    pub fn new(layout_type: LayoutType, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            layout_type,
            background: None,
            border_width: None,
            border_color: None,
            border_radius: None,
            box_shadow: None,
        }
    }

    pub fn set_background(&mut self, color: Color) {
        self.background = Some(ColorStyle::Color(color));
    }

    /// 设置背景样式（纯色或渐变）。
    pub fn set_background_style(&mut self, style: ColorStyle) {
        self.background = Some(style);
    }

    pub fn set_border(&mut self, width: f32, color: Color) {
        self.border_width = Some(width);
        self.border_color = Some(ColorStyle::Color(color));
    }

    /// 设置边框样式（纯色或渐变）。
    pub fn set_border_style(&mut self, width: f32, style: ColorStyle) {
        self.border_width = Some(width);
        self.border_color = Some(style);
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = Some(radius);
    }

    /// 以填充（可选圆角）绘制一个矩形。
    fn fill_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, radius: f32, style: ColorStyle) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rect = if radius > 0.0 {
            let r = Radius::new_with_same(Unit::Px(radius.max(0.0) as i32));
            Rectangle::new_with_radius(x as i32, y as i32, w as i32, h as i32, r)
        } else {
            Rectangle::new(x as i32, y as i32, w as i32, h as i32)
        };
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    /// 绘制盒阴影：按 `blur` 切成 `n`（1~6）层同心圆角矩形，由外向内逐层填充。
    /// 每层取相同低透明度 `per`，靠重叠累加在靠近本体处叠到目标浓度、向外自然衰减，
    /// 在无模糊原语的软渲管线上近似柔和投影。层间 alpha 由 `1-(1-A)^(1/n)` 反解，
    /// 使 `n` 层叠加后浓度恰等于 `color` 的 alpha，避免层数越多阴影越黑。
    fn render_box_shadow(&self, render: &mut dyn Render, sh: BoxShadow, base_radius: f32) {
        let blur = sh.blur.max(0.0);
        // 层数：硬边 1 层；否则按模糊半径每 2px 一层，封顶 6 层控开销。
        let layers = if blur <= 0.5 { 1usize } else { ((blur / 2.0).round() as usize).clamp(2, 6) };
        let target_a = sh.color.alpha as f32 / 255.0;
        let per_a = if layers == 1 {
            target_a
        } else {
            1.0 - (1.0 - target_a).powf(1.0 / layers as f32)
        };
        let per_alpha = (per_a * 255.0).round().clamp(1.0, 255.0) as u8;

        for i in 0..layers {
            // i=0 最外（grow≈blur）、i 越大越靠内（grow→spread）。
            let frac = (i + 1) as f32 / layers as f32;
            let grow = sh.spread + blur * (1.0 - frac);
            let x = self.x + sh.offset_x - grow;
            let y = self.y + sh.offset_y - grow;
            let w = self.width + grow * 2.0;
            let h = self.height + grow * 2.0;
            let r = (base_radius + grow.max(0.0)).max(0.0);
            let style = ColorStyle::Color(Color::rgba(sh.color.red, sh.color.green, sh.color.blue, per_alpha));
            Layout::fill_rect(render, x, y, w, h, r, style);
        }
    }
}

impl Widget for Layout {
    fn render(&self, render: &mut dyn Render) {
        let radius = self.border_radius.unwrap_or(0.0).min(self.width.min(self.height) / 2.0);

        // 阴影先绘于背景之下：本体矩形会被不透明背景覆盖，只余向外偏移/模糊的投影晕环可见。
        if let Some(sh) = self.box_shadow {
            self.render_box_shadow(render, sh, radius);
        }

        if let Some(bg_style) = self.background.clone() {
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            }
        }

        if let (Some(width), Some(border_style)) = (self.border_width, self.border_color.clone()) {
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                let draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(border_style));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                match border_style {
                    // 纯色：四矩形填充（保持既有像素观感、规避 stroke 截断毛边）。
                    ColorStyle::Color(color) => {
                        let draw_attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));

                        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, width as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));

                        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - width) as i32, self.width as i32, width as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));

                        let left = Rectangle::new(self.x as i32, self.y as i32, width as i32, self.height as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));

                        let right = Rectangle::new((self.x + self.width - width) as i32, self.y as i32, width as i32, self.height as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
                    }
                    // 渐变：改走一次描边（四矩形各自渐变会割裂）。
                    ColorStyle::Gradient(_) => {
                        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                        let draw_attr = DrawAttr::new()
                            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(border_style));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
                    }
                    ColorStyle::None => {}
                }
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    /// 运行期属性写入（`{{}}` 绑定重放 / VisualState 覆盖 / 隐式动画终值）。
    ///
    /// 改造前本类型**不覆写** `set_attr`，落到 trait 默认实现——默认只认 `width`/`height`，
    /// 于是容器外观类属性的运行期写入被静默丢弃：绑定切 `background-color` 不变色、
    /// VisualState 的 hover/active 边框不生效、隐式动画跑到终值仍是初值（桌面腿复测登记为缺口 B）。
    /// 本覆写补齐「背景 / 边框 / 圆角 / 盒阴影」，解析口径与构建期工厂
    /// （`widget_trait::create_widget` 的各布局臂）逐条对齐。
    ///
    /// ⚠ `opacity` **刻意不实现**（M29·G6 改口）：透明度不是控件字段，而是**渲染层作用域**——
    /// 由 `widget_trait.rs` 的写入拦截腿落进全局唯一真源 `ALPHA_OWN`，主递归 / 脏路径 / Overlay
    /// 三条腿读取同一个系数。控件侧若再接一遍（本类型曾按「父链乘算」自存一份），就会与渲染层
    /// 的 `push_alpha` 相乘 ⇒ **双暗**。故这里保持不识别，`set_attr("opacity")` 必须是 no-op。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "background" | "background-color" => {
                if let Some(style) = crate::ui::gradient_util::parse_color_style(value) {
                    self.set_background_style(style);
                }
                return;
            }
            "border-color" => {
                if let Some(style) = crate::ui::gradient_util::parse_color_style(value) {
                    // `render` 要求宽与色同时 `Some` 才画边框：宽度缺省 1px（同工厂臂口径）。
                    self.set_border_style(self.border_width.unwrap_or(1.0), style);
                }
                return;
            }
            "border-width" => {
                if let Some(w) = crate::ui::attr_parse::parse_f32(value) {
                    // 只改宽度、颜色沿用既有；无色时边框本就不绘，待 `border-color` 到达再补齐。
                    self.border_width = Some(w);
                }
                return;
            }
            "border-radius" => {
                if let Some(r) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_border_radius(r);
                }
                return;
            }
            "box-shadow" => {
                // `"none"` / 空串 → `None`（撤掉阴影），与构建期同一解析内核。
                self.box_shadow =
                    crate::component::widget::widget_trait::parse_box_shadow_str(value);
                return;
            }
            _ => {}
        }
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
mod layout_set_attr_tests {
    use super::*;
    use crate::component::widget::layout::LayoutType::VLayout;

    /// 缺口 B 回归：容器 `background-color` 的运行期写入必须落到字段（改造前被默认实现吞掉）。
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
            "M29·G6：opacity 由 registry 拦截腿落全局唯一真源，控件侧必须是 no-op（接了就会与渲染层相乘双暗）"
        );
    }
}
