use huiyu_gui_ui::tree::tokenizer::{parse_layout, Component, AttrValue};
use huiyu_gui_ui::tree::locate::{locate, locate_with_window_config, locate_with_window_config_and_size, LayoutResult, LocateResult};
use huiyu_gui_ui::style::color::Color;
use std::path::Path;
use std::fs;

pub struct UiBuilder;

impl UiBuilder {
    pub fn parse_file(path: &Path) -> Result<Vec<Component>, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        Self::parse(&content)
    }

    pub fn parse(content: &str) -> Result<Vec<Component>, String> {
        Ok(parse_layout(content))
    }

    pub fn locate(tree: &Vec<Component>) -> Vec<LayoutResult> {
        locate(tree)
    }

    pub fn locate_with_window_config(tree: &Vec<Component>) -> LocateResult {
        locate_with_window_config(tree)
    }

    pub fn locate_with_window_config_and_size(tree: &Vec<Component>, width: u32, height: u32) -> LocateResult {
        locate_with_window_config_and_size(tree, width, height)
    }

    pub fn build_from_file(path: &Path) -> Result<Vec<LayoutResult>, String> {
        let components = Self::parse_file(path)?;
        Ok(Self::locate(&components))
    }

    pub fn build_from_content(content: &str) -> Vec<LayoutResult> {
        let components = Self::parse(content).unwrap_or_default();
        Self::locate(&components)
    }
}

pub fn parse_color(value: &str) -> Option<Color> {
    let value = value.trim();
    if value.starts_with('#') {
        let hex = value.trim_start_matches('#');
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Color::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Color::rgba(r, g, b, a))
            }
            _ => None,
        }
    } else {
        match value {
            "red" => Some(Color::rgb(255, 0, 0)),
            "green" => Some(Color::rgb(0, 255, 0)),
            "blue" => Some(Color::rgb(0, 0, 255)),
            "white" => Some(Color::rgb(255, 255, 255)),
            "black" => Some(Color::rgb(0, 0, 0)),
            _ => None,
        }
    }
}

pub fn get_attr_string(component: &Component, key: &str) -> Option<String> {
    match component.attributes.get(key) {
        Some(AttrValue::String(s)) => Some(s.clone()),
        Some(AttrValue::Color(c)) => Some(c.clone()),
        Some(AttrValue::Url(u)) => Some(u.clone()),
        Some(AttrValue::Interpolation(s)) => Some(format!("{{{{{}}}}}", s)),
        _ => None,
    }
}

pub fn get_attr_float(component: &Component, key: &str) -> Option<f32> {
    match component.attributes.get(key) {
        Some(AttrValue::Number(v, _)) => Some(*v),
        _ => None,
    }
}

pub fn get_attr_color(component: &Component, key: &str) -> Option<Color> {
    match component.attributes.get(key) {
        Some(AttrValue::Color(c)) => parse_color(c),
        _ => None,
    }
}
