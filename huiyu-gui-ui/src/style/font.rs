//! 字体模块
//! 
/// 定义字体相关的数据结构，包括字体族、大小、粗细和样式等属性。

use std::sync::Arc;

/// 字体结构体
/// 
/// 定义文本渲染所需的字体属性。
#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    /// 字体族名称（如 "Microsoft YaHei"）
    pub family: String,
    /// 字体大小（像素）
    pub size: f32,
    /// 字体粗细
    pub weight: FontWeight,
    /// 字体样式
    pub style: FontStyle,
    /// 自定义字体数据（可选）
    pub data: Option<Arc<Vec<u8>>>,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            family: "Microsoft YaHei".to_string(),
            size: 14.0,
            weight: FontWeight::Normal,
            style: FontStyle::Normal,
            data: None,
        }
    }
}

impl Font {
    pub fn new(family: String, size: f32) -> Self {
        Self {
            family,
            size,
            ..Default::default()
        }
    }

    pub fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = Some(Arc::new(data));
        self
    }

    /// 创建宋体字体（正常非加粗）
    ///
    /// # 参数
    /// - `size`: 字号（像素），如 16.0 对应"宋体16号"
    ///
    /// # 示例
    /// ```ignore
    /// let font = Font::simsun(16.0);
    /// ```
    pub fn simsun(size: f32) -> Self {
        Self {
            family: "SimSun".to_string(),
            size,
            weight: FontWeight::Normal,
            style: FontStyle::Normal,
            data: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontWeight {
    Thin,
    ExtraLight,
    Light,
    #[default]
    Normal,
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontStyle {
    #[default]
    Normal,
    Italic,
    Oblique,
}
