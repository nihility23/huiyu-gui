use huiyu_gui_ui::style::font::Font;

/// 文本形状，用于在画布上绘制文字内容
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Text {
    /// 文本左上角 X 坐标
    pub x: i32,
    /// 文本左上角 Y 坐标
    pub y: i32,
    /// 文本内容字符串
    pub content: String,
    /// 字体样式
    pub font: Font,
    /// 最大宽度限制（可选）
    pub max_width: Option<i32>,
    /// 最大高度限制（可选）
    pub max_height: Option<i32>,
}

impl Text {
    /// 创建新的文本实例
    pub fn new(x: i32, y: i32, content: String) -> Self {
        Self {
            x,
            y,
            content,
            font: Font::default(),
            max_width: None,
            max_height: None,
        }
    }

    /// 设置字体样式（链式调用）
    pub fn with_font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    /// 设置最大宽度限制（链式调用）
    pub fn with_max_width(mut self, width: i32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// 设置最大高度限制（链式调用）
    pub fn with_max_height(mut self, height: i32) -> Self {
        self.max_height = Some(height);
        self
    }
}
