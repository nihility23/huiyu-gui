//! Word 文档预览渲染器（docboss）。
//!
//! docboss 的库 crate 尚未上架 crates.io，故 core 不直接依赖它，改由应用侧在启动装配期
//! 调用 [`register_word_renderer`] 注入本模块实现（仅桌面 + `preview` feature 编译）。

#![cfg(all(feature = "preview", any(windows, target_os = "macos", target_os = "linux")))]

use std::sync::Arc;

use huiyu_gui::core::component::widget::preview_backend::{
    RenderedPage, fit_scale, register_word_renderer,
};

/// 向 core 的预览后端注册 Word 渲染器（进程内幂等，重复注册忽略）。
pub fn register() {
    let _ = register_word_renderer(render_word);
}

fn render_word(bytes: &[u8], page: u32, box_w: u32, box_h: u32, _dpi: f32) -> Option<RenderedPage> {
    let doc = docboss_core::read(bytes).ok()?;
    let layout = docboss_layout::layout_document(&doc);
    let count = layout.pages.len();
    if count == 0 {
        return None;
    }
    let idx = (page as usize).min(count - 1);
    let scale = fit_scale(layout.pages[idx].width, layout.pages[idx].height, box_w, box_h);
    let pm = docboss_render::render_page(&layout, idx, scale).ok()?;
    Some(RenderedPage {
        rgba: Arc::new(pm.data),
        w: pm.width,
        h: pm.height,
        total_pages: count as u32,
        premultiplied: false,
    })
}
