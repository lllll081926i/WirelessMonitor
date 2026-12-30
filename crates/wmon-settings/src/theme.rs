//! Apple macOS Sequoia / Pro App 设计令牌（浅色云雾白 / 深色午夜石墨）与丝滑明暗插值。

use gpui::{rgb, rgba, Hsla, Rgba};

/// 在线性 RGBA 空间插值两个 Hsla 颜色，彻底避免明暗切换时色相绕圈闪烁。
pub fn mix_hsla(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.001 {
        return a;
    }
    if t >= 0.999 {
        return b;
    }
    let ra: Rgba = a.into();
    let rb: Rgba = b.into();
    Rgba {
        r: ra.r + (rb.r - ra.r) * t,
        g: ra.g + (rb.g - ra.g) * t,
        b: ra.b + (rb.b - ra.b) * t,
        a: ra.a + (rb.a - ra.a) * t,
    }
    .into()
}

#[derive(Clone, Copy)]
pub struct AppleTheme {
    pub dark: bool,
    pub dark_blend: f32,
    pub window_bg: Hsla,
    pub sidebar_bg: Hsla,
    pub sidebar_border: Hsla,
    pub card_bg: Hsla,
    pub card_border: Hsla,
    pub card_hover_border: Hsla,
    pub card_specular: Hsla,
    pub divider: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
    pub accent_glow: Hsla,
    pub green: Hsla,
    pub green_bright: Hsla,
    pub green_soft: Hsla,
    pub red: Hsla,
    pub red_soft: Hsla,
    pub amber: Hsla,
    pub amber_soft: Hsla,
    pub toggle_off: Hsla,
    pub segment_bg: Hsla,
    pub segment_active: Hsla,
    pub hover_bg: Hsla,
    pub nav_active_bg: Hsla,
    pub nav_active_border: Hsla,
    pub chip_bg: Hsla,
    pub bar_track: Hsla,
}

impl AppleTheme {
    pub fn light() -> Self {
        Self {
            dark: false,
            dark_blend: 0.0,
            window_bg: rgb(0xF4F6FA).into(),
            sidebar_bg: rgb(0xEBF0F6).into(),
            sidebar_border: rgb(0xD8DFEA).into(),
            card_bg: rgb(0xFFFFFF).into(),
            card_border: rgb(0xE2E7F0).into(),
            card_hover_border: rgb(0xC5CFE2).into(),
            card_specular: rgba(0xFFFFFFCC).into(),
            divider: rgb(0xEDF0F6).into(),
            text_primary: rgb(0x14171F).into(),
            text_secondary: rgb(0x5C6475).into(),
            text_muted: rgb(0x8A93A5).into(),
            accent: rgb(0x007AFF).into(),
            accent_soft: rgba(0x007AFF1A).into(),
            accent_glow: rgba(0x007AFF38).into(),
            green: rgb(0x1E8E3E).into(),
            green_bright: rgb(0x30D158).into(),
            green_soft: rgba(0x30D15822).into(),
            red: rgb(0xD70015).into(),
            red_soft: rgba(0xFF3B301E).into(),
            amber: rgb(0xB25000).into(),
            amber_soft: rgba(0xFF950020).into(),
            toggle_off: rgb(0xCDD3DF).into(),
            segment_bg: rgb(0xE6E9F2).into(),
            segment_active: rgb(0xFFFFFF).into(),
            hover_bg: rgba(0x0F172A0B).into(),
            nav_active_bg: rgba(0x007AFF1A).into(),
            nav_active_border: rgba(0x007AFF32).into(),
            chip_bg: rgb(0xEEF1F7).into(),
            bar_track: rgb(0xE6EAF3).into(),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            dark_blend: 1.0,
            window_bg: rgb(0x12141A).into(),
            sidebar_bg: rgb(0x171A22).into(),
            sidebar_border: rgb(0x272C3A).into(),
            card_bg: rgb(0x1D212B).into(),
            card_border: rgb(0x2C3242).into(),
            card_hover_border: rgb(0x414B63).into(),
            card_specular: rgba(0xFFFFFF10).into(),
            divider: rgb(0x282D3B).into(),
            text_primary: rgb(0xF4F6FB).into(),
            text_secondary: rgb(0x98A0B3).into(),
            text_muted: rgb(0x677084).into(),
            accent: rgb(0x0A84FF).into(),
            accent_soft: rgba(0x0A84FF28).into(),
            accent_glow: rgba(0x0A84FF48).into(),
            green: rgb(0x30D158).into(),
            green_bright: rgb(0x30D158).into(),
            green_soft: rgba(0x30D15826).into(),
            red: rgb(0xFF453A).into(),
            red_soft: rgba(0xFF453A26).into(),
            amber: rgb(0xFF9F0A).into(),
            amber_soft: rgba(0xFF9F0A26).into(),
            toggle_off: rgb(0x383E4E).into(),
            segment_bg: rgb(0x14171F).into(),
            segment_active: rgb(0x2F3647).into(),
            hover_bg: rgba(0xFFFFFF10).into(),
            nav_active_bg: rgba(0x0A84FF2A).into(),
            nav_active_border: rgba(0x0A84FF46).into(),
            chip_bg: rgb(0x292E3C).into(),
            bar_track: rgb(0x2B303F).into(),
        }
    }

    /// 0.0 = 完整浅色，1.0 = 完整深色；供明暗主题切换时 120fps 丝滑渐变。
    pub fn blended(t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.001 {
            return Self::light();
        }
        if t >= 0.999 {
            return Self::dark();
        }
        let l = Self::light();
        let d = Self::dark();
        Self {
            dark: t >= 0.5,
            dark_blend: t,
            window_bg: mix_hsla(l.window_bg, d.window_bg, t),
            sidebar_bg: mix_hsla(l.sidebar_bg, d.sidebar_bg, t),
            sidebar_border: mix_hsla(l.sidebar_border, d.sidebar_border, t),
            card_bg: mix_hsla(l.card_bg, d.card_bg, t),
            card_border: mix_hsla(l.card_border, d.card_border, t),
            card_hover_border: mix_hsla(l.card_hover_border, d.card_hover_border, t),
            card_specular: mix_hsla(l.card_specular, d.card_specular, t),
            divider: mix_hsla(l.divider, d.divider, t),
            text_primary: mix_hsla(l.text_primary, d.text_primary, t),
            text_secondary: mix_hsla(l.text_secondary, d.text_secondary, t),
            text_muted: mix_hsla(l.text_muted, d.text_muted, t),
            accent: mix_hsla(l.accent, d.accent, t),
            accent_soft: mix_hsla(l.accent_soft, d.accent_soft, t),
            accent_glow: mix_hsla(l.accent_glow, d.accent_glow, t),
            green: mix_hsla(l.green, d.green, t),
            green_bright: mix_hsla(l.green_bright, d.green_bright, t),
            green_soft: mix_hsla(l.green_soft, d.green_soft, t),
            red: mix_hsla(l.red, d.red, t),
            red_soft: mix_hsla(l.red_soft, d.red_soft, t),
            amber: mix_hsla(l.amber, d.amber, t),
            amber_soft: mix_hsla(l.amber_soft, d.amber_soft, t),
            toggle_off: mix_hsla(l.toggle_off, d.toggle_off, t),
            segment_bg: mix_hsla(l.segment_bg, d.segment_bg, t),
            segment_active: mix_hsla(l.segment_active, d.segment_active, t),
            hover_bg: mix_hsla(l.hover_bg, d.hover_bg, t),
            nav_active_bg: mix_hsla(l.nav_active_bg, d.nav_active_bg, t),
            nav_active_border: mix_hsla(l.nav_active_border, d.nav_active_border, t),
            chip_bg: mix_hsla(l.chip_bg, d.chip_bg, t),
            bar_track: mix_hsla(l.bar_track, d.bar_track, t),
        }
    }

    /// 设备健康度语义色（用于 Bento 卡片圆环与电量条）：充电绿 / 低电红 / 中低琥珀 / 健康翠绿。
    pub fn battery_tint(&self, pct: Option<u8>, charging: bool, low_thresh: u8, online: bool) -> Hsla {
        if charging {
            return self.green_bright;
        }
        if !online {
            return self.text_muted;
        }
        match pct {
            Some(p) if p <= low_thresh => self.red,
            Some(p) if p <= 35 => self.amber,
            Some(_) => self.green_bright,
            None => self.text_muted,
        }
    }
}
