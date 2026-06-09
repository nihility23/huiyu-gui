use huiyu_gui_ui::style::radius::Radius;
use crate::attr::DrawAttr;

/// 矩形，支持可选圆角半径的矩形图形
#[derive(Clone)]
pub struct Rectangle{
    /// 左上角 X 坐标
    pub x: i32,
    /// 左上角 Y 坐标
    pub y: i32,
    /// 矩形宽度
    pub width: i32,
    /// 矩形高度
    pub height: i32,
    /// 圆角半径（可选）
    pub radius: Option<Radius>,
}
/// 矩形形状包装器，将矩形几何数据与绘制属性组合
pub struct RectangleShape{
    pub rectangle: Rectangle,
    pub draw_attr: DrawAttr
}

impl RectangleShape{
    /// 创建新的矩形形状包装器实例
    pub fn new(rectangle: Rectangle, draw_attr: DrawAttr) -> RectangleShape{
        RectangleShape{
            rectangle,
            draw_attr
        }
    }

    pub fn rectangle(mut self, rectangle: Rectangle) -> Self{
        self.rectangle = rectangle;
        self
    }

    pub fn draw_attr(mut self, draw_attr: DrawAttr) -> Self{
        self.draw_attr = draw_attr;
        self
    }
}

impl Rectangle {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Rectangle{
        Rectangle{
            x,
            y,
            width,
            height,
            radius: None
        }
    }

    /// 创建带圆角的矩形实例
    pub fn new_with_radius(x: i32, y: i32, width: i32, height: i32, radius: Radius) -> Rectangle{
        Rectangle{
            x,
            y,
            width,
            height,
            radius: Some(radius),
        }
    }

    pub fn x(mut self, x: i32) -> Self{
        self.x = x;
        self
    }
    pub fn y(mut self, y: i32) -> Self{
        self.y = y;
        self
    }
    pub fn width(mut self, width: i32) -> Self{
        self.width = width;
        self
    }
    pub fn height(mut self, height: i32) -> Self{
        self.height = height;
        self
    }
    pub fn radius(mut self, radius: Radius) -> Self{
        self.radius = Some(radius);
        self
    }

}