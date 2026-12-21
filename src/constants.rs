use gpui::{rgb, Rgba, WindowAppearance};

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
pub(crate) const WINDOW_ROUNDING: f32 = 10.0;
pub(crate) const WINDOW_SHADOW: f32 = 10.0;

pub(crate) struct Palette {
    pub(crate) panel_bg: Rgba,
    pub(crate) panel_border: Rgba,
    pub(crate) surface: Rgba,
    pub(crate) surface_hover: Rgba,
    pub(crate) surface_active: Rgba,
    pub(crate) text: Rgba,
    pub(crate) muted_text: Rgba,
    pub(crate) accent: Rgba,
    pub(crate) error_text: Rgba,
}

pub(crate) fn palette(appearance: WindowAppearance) -> Palette {
    match appearance {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Palette {
            panel_bg: rgb(0x1c1c1e),
            panel_border: rgb(0x2e2e31),
            surface: rgb(0x2a2a2d),
            surface_hover: rgb(0x262629),
            surface_active: rgb(0x303034),
            text: rgb(0xf2f2f2),
            muted_text: rgb(0x9a9a9f),
            accent: rgb(0x8ab4f8),
            error_text: rgb(0xff9595),
        },
        WindowAppearance::Light | WindowAppearance::VibrantLight => Palette {
            panel_bg: rgb(0xfafafa),
            panel_border: rgb(0xdedede),
            surface: rgb(0xececee),
            surface_hover: rgb(0xf0f0f2),
            surface_active: rgb(0xe4e4e7),
            text: rgb(0x1f1f1f),
            muted_text: rgb(0x6b6b70),
            accent: rgb(0x1a73e8),
            error_text: rgb(0xc62828),
        },
    }
}
