//! 简约视图的语义色派生（欢迎页 / 新建项目向导 / 工作台按钮层级）。
//!
//! 与工作台 `WorkbenchView::refresh_theme_colors` 同口径，从全局 `Theme` 派生 `#rrggbb`
//! 绑定字段，确保 5 套护眼主题在首屏、向导与工作台一致生效（不再出现硬编码深色板或
//! `:hover { background-color: {{c_accent}} }` 这类与默认态同色的假悬停）。

use huiyu_gui::core::theme::{get_theme, Color};

#[derive(Debug, Clone)]
pub struct UiColors {
    pub bg: String,
    pub panel: String,
    pub panel2: String,
    pub panel3: String,
    pub border: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub accent_hover: String,
    pub on_accent: String,
    pub btn: String,
    pub btn_hover: String,
    pub danger: String,
    pub danger_hover: String,
    pub console: String,
    pub tab_on: String,
    pub tab_off: String,
}

pub fn hex(c: &Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red, c.green, c.blue)
}

pub fn mix(a: &Color, b: &Color, wa: f32) -> Color {
    let w = wa.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 * w + y as f32 * (1.0 - w)).round() as u8;
    Color::rgb(m(a.red, b.red), m(a.green, b.green), m(a.blue, b.blue))
}

pub fn is_dark_theme(t: &huiyu_gui::core::theme::Theme) -> bool {
    (t.on_surface_color.red as u16 + t.on_surface_color.green as u16 + t.on_surface_color.blue as u16)
        > (t.background_color.red as u16 + t.background_color.green as u16 + t.background_color.blue as u16)
}

/// 统一的按钮/表面语义色 token（5 套护眼主题各有独立对比度，不写死色值）。
pub fn current() -> UiColors {
    derive(&get_theme())
}

/// 从任意 Theme 派生按钮/表面语义色（拆出便于 5 套皮肤离线对比度门禁）。
pub fn derive(t: &huiyu_gui::core::theme::Theme) -> UiColors {
    let dark = is_dark_theme(t);
    // mix(a, b, wa) 实际按 wa*a + (1-wa)*b 混合，深色主题下让 surface 占 90%、浅色文字只占 10%，
    // 得到略亮于面板的深灰层次（而非浅灰）；浅色主题同理让 surface 占 55%。
    let panel2 = if dark {
        mix(&t.surface_color, &t.on_surface_color, 0.90)
    } else {
        mix(&t.surface_color, &t.background_color, 0.55)
    };
    let panel3 = if dark {
        mix(&t.surface_color, &t.on_surface_color, 0.80)
    } else {
        mix(&t.surface_color, &t.on_surface_color, 0.90)
    };
    // 次级按钮底：比 panel2 略抬一层，hover 再抬向文字色一档（明暗主题自然反向）。
    // 注意权重是第一个参数的占比：0.88 = 88% panel2 + 12% 文字色。
    let btn = if dark {
        mix(&panel2, &t.on_surface_color, 0.88)
    } else {
        mix(&panel2, &t.background_color, 0.55)
    };
    let btn_hover = if dark {
        mix(&btn, &t.on_surface_color, 0.82)
    } else {
        mix(&btn, &t.on_surface_color, 0.90)
    };
    // 主按钮 hover：82% 强调色 + 18% 对侧前景色，肉眼可见而不刺眼。
    let accent_hover = mix(&t.primary_color, &t.on_primary_color, 0.82);
    // 危险按钮：低饱和砖红与当前表面混合（78% 红 + 22% 表面），避免纯红破坏护眼基调。
    let base_err = if dark {
        Color::rgb(196, 86, 100)
    } else {
        Color::rgb(174, 66, 82)
    };
    let danger = mix(&base_err, &t.surface_color, 0.78);
    let danger_hover = mix(&base_err, &t.surface_color, 0.94);
    // 控制台/运行输出底色：与面板形成轻微凹陷层次（更靠近背景色）。
    let console = if dark {
        mix(&t.background_color, &t.surface_color, 0.70)
    } else {
        mix(&t.background_color, &t.surface_color, 0.75)
    };
    // 页签选中态：45% 强调色 + 表面色，保证 5 套护眼主题下前景文字都有足够对比度。
    let tab_on = mix(&t.primary_color, &t.surface_color, 0.45);
    UiColors {
        bg: hex(&t.background_color),
        panel: hex(&t.surface_color),
        panel2: hex(&panel2),
        panel3: hex(&panel3),
        border: hex(&t.border_color),
        text: hex(&t.on_surface_color),
        muted: hex(&mix(&t.on_surface_color, &t.background_color, 0.62)),
        accent: hex(&t.primary_color),
        accent_hover: hex(&accent_hover),
        on_accent: hex(&t.on_primary_color),
        btn: hex(&btn),
        btn_hover: hex(&btn_hover),
        danger: hex(&danger),
        danger_hover: hex(&danger_hover),
        console: hex(&console),
        tab_on: hex(&tab_on),
        tab_off: hex(&panel2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme_skins::{theme_for, PALETTES};

    fn lum(hex: &str) -> f32 {
        let h = hex.trim_start_matches('#');
        let channel = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f32 / 255.0;
        0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
    }

    /// 门禁：5 套护眼主题下按钮常态/悬停/主按钮悬停都不得撞色，且次级按钮与文字有可读对比。
    #[test]
    fn five_eye_care_skins_have_distinct_readable_button_states() {
        for p in PALETTES {
            let u = derive(&theme_for(p));
            assert_ne!(u.btn, u.btn_hover, "{} 次级按钮 hover 不得与常态同色", p.name);
            assert_ne!(u.accent, u.accent_hover, "{} 主按钮 hover 不得与常态同色", p.name);
            assert_ne!(u.danger, u.danger_hover, "{} 危险按钮 hover 不得与常态同色", p.name);
            let gap = (lum(&u.btn) - lum(&u.text)).abs();
            assert!(gap > 0.25, "{} 次级按钮与前景文字对比不足（gap={gap:.2}）", p.name);
        }
    }
}
