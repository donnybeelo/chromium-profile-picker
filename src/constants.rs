use egui::Color32;

pub(crate) const APP_ID: &str = "net.donnybeelo.chromium-profile-picker";
pub(crate) const APP_NAME: &str = "chromium-profile-picker";
pub(crate) const CARD_WIDTH: f32 = 140.0;
pub(crate) const CARD_HEIGHT: f32 = 150.0;
pub(crate) const AVATAR_SIZE: f32 = 88.0;
pub(crate) const GAP: f32 = 12.0;
pub(crate) const PANEL_PADDING: f32 = 16.0;
pub(crate) const HEADER_HEIGHT: f32 = 36.0;
pub(crate) const MAX_COLUMNS: usize = 4;
pub(crate) const MIN_CONTENT_WIDTH: f32 = 320.0;
pub(crate) const WINDOW_ROUNDING: u8 = 10;
pub(crate) const FADE_WIDTH: f32 = 24.0;

pub(crate) struct Palette {
    pub(crate) panel_bg: Color32,
    pub(crate) panel_border: Color32,
    pub(crate) surface: Color32,
    pub(crate) surface_hover: Color32,
    pub(crate) surface_active: Color32,
    pub(crate) text: Color32,
    pub(crate) muted_text: Color32,
    pub(crate) accent: Color32,
    pub(crate) error_text: Color32,
}

pub(crate) const DARK: Palette = Palette {
    panel_bg: Color32::from_rgb(0x1f, 0x1f, 0x1f),
    panel_border: Color32::from_rgb(0x3c, 0x3c, 0x3c),
    surface: Color32::from_rgb(0x28, 0x2a, 0x2c),
    surface_hover: Color32::from_rgb(0x2a, 0x2a, 0x2a),
    surface_active: Color32::from_rgb(0x33, 0x35, 0x37),
    text: Color32::from_rgb(0xe3, 0xe3, 0xe3),
    muted_text: Color32::from_rgb(0xc4, 0xc7, 0xc5),
    accent: Color32::from_rgb(0xa8, 0xc7, 0xfa),
    error_text: Color32::from_rgb(0xf2, 0xb8, 0xb5),
};

pub(crate) const LIGHT: Palette = Palette {
    panel_bg: Color32::from_rgb(0xff, 0xff, 0xff),
    panel_border: Color32::from_rgb(0xc7, 0xc7, 0xc7),
    surface: Color32::from_rgb(0xe9, 0xee, 0xf6),
    surface_hover: Color32::from_rgb(0xf0, 0xf2, 0xf5),
    surface_active: Color32::from_rgb(0xdd, 0xe3, 0xea),
    text: Color32::from_rgb(0x1f, 0x1f, 0x1f),
    muted_text: Color32::from_rgb(0x47, 0x47, 0x47),
    accent: Color32::from_rgb(0x0b, 0x57, 0xd0),
    error_text: Color32::from_rgb(0xb3, 0x26, 0x1e),
};
