//! Apple macOS Sequoia / Pro App 设计令牌（浅色云雾白 / 深色午夜石墨）。

use gpui::{rgb, rgba, Hsla};

#[derive(Clone, Copy)]
pub struct AppleTheme {
    pub dark: bool,
    pub window_bg: Hsla,
    pub sidebar_bg: Hsla,
    pub sidebar_border: Hsla,
    pub card_bg: Hsla,
    pub card_border: Hsla,
    pub divider: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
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
    pub chip_bg: Hsla,
    pub bar_track: Hsla,
    pub stage_sky_top: Hsla,
}

impl AppleTheme {
    pub fn light() -> Self {
        Self {
            dark: false,
            window_bg: rgb(0xF3F4F8).into(),
            sidebar_bg: rgb(0xEAECEF).into(),
            sidebar_border: rgb(0xD8DCE4).into(),
            card_bg: rgb(0xFFFFFF).into(),
            card_border: rgb(0xE1E4EC).into(),
            divider: rgb(0xECEDF2).into(),
            text_primary: rgb(0x16181D).into(),
            text_secondary: rgb(0x5E6370).into(),
            text_muted: rgb(0x8C919E).into(),
            accent: rgb(0x007AFF).into(),
            accent_soft: rgba(0x007AFF1C).into(),
            green: rgb(0x1E8E3E).into(),
            green_bright: rgb(0x30D158).into(),
            green_soft: rgba(0x30D15824).into(),
            red: rgb(0xD70015).into(),
            red_soft: rgba(0xFF3B301E).into(),
            amber: rgb(0xB25000).into(),
            amber_soft: rgba(0xFF950022).into(),
            toggle_off: rgb(0xCFD3DC).into(),
            segment_bg: rgb(0xE5E7EE).into(),
            segment_active: rgb(0xFFFFFF).into(),
            hover_bg: rgba(0x0000000A).into(),
            nav_active_bg: rgba(0x007AFF1E).into(),
            chip_bg: rgb(0xEEF0F5).into(),
            bar_track: rgb(0xE6E8F0).into(),
            stage_sky_top: rgb(0xD6E4FA).into(),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            window_bg: rgb(0x14161B).into(),
            sidebar_bg: rgb(0x1B1E25).into(),
            sidebar_border: rgb(0x2B2F3B).into(),
            card_bg: rgb(0x20242D).into(),
            card_border: rgb(0x303644).into(),
            divider: rgb(0x2C313E).into(),
            text_primary: rgb(0xF5F7FA).into(),
            text_secondary: rgb(0x9AA1B2).into(),
            text_muted: rgb(0x697082).into(),
            accent: rgb(0x0A84FF).into(),
            accent_soft: rgba(0x0A84FF2B).into(),
            green: rgb(0x30D158).into(),
            green_bright: rgb(0x30D158).into(),
            green_soft: rgba(0x30D15828).into(),
            red: rgb(0xFF453A).into(),
            red_soft: rgba(0xFF453A28).into(),
            amber: rgb(0xFF9F0A).into(),
            amber_soft: rgba(0xFF9F0A28).into(),
            toggle_off: rgb(0x3B404E).into(),
            segment_bg: rgb(0x15181F).into(),
            segment_active: rgb(0x313746).into(),
            hover_bg: rgba(0xFFFFFF10).into(),
            nav_active_bg: rgba(0x0A84FF2E).into(),
            chip_bg: rgb(0x2C313E).into(),
            bar_track: rgb(0x2E3341).into(),
            stage_sky_top: rgb(0x162238).into(),
        }
    }

    pub fn from_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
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
