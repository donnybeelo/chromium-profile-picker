use std::time::{Duration, Instant};

use eframe::egui;
use egui::{
    Align2, Color32, CornerRadius, FontId, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    TextureHandle, Vec2,
};

use crate::avatars::{ensure_avatar_png, load_avatar_texture};
use crate::browser::BrowserConfig;
use crate::constants::*;
use crate::models::{Profile, ProfileView};
use crate::process::launch;
use crate::profiles::initials;

const COPIED_FOR: Duration = Duration::from_secs(1);

pub(crate) struct App {
    pub(crate) url: Option<String>,
    pub(crate) profiles: Vec<ProfileView>,
    pub(crate) avatars: Vec<Option<TextureHandle>>,
    pub(crate) browser_bin: String,
    pub(crate) title: String,
    pub(crate) error: Option<String>,
    pub(crate) copied_at: Option<Instant>,
    pub(crate) dark: bool,
}

impl App {
    pub(crate) fn new(url: Option<String>, profiles: Vec<Profile>, browser: BrowserConfig) -> Self {
        let config_dir = browser.config_dir_path();
        let profiles = profiles
            .into_iter()
            .map(|profile| {
                let custom = profile
                    .custom_avatar_picture_file_name
                    .as_ref()
                    .filter(|_| profile.is_using_custom_avatar)
                    .map(|name| config_dir.join(&profile.directory).join(name))
                    .filter(|path| path.is_file());
                let avatar_path = custom
                    .or_else(|| profile.avatar_url.as_deref().and_then(ensure_avatar_png));
                ProfileView {
                    profile,
                    avatar_path,
                }
            })
            .collect();

        Self {
            url,
            profiles,
            avatars: Vec::new(),
            title: format!("{} — Profile Picker", browser.name),
            browser_bin: browser.binary,
            error: None,
            copied_at: None,
            dark: false,
        }
    }

    pub(crate) fn into_running(
        mut self,
        cc: &eframe::CreationContext<'_>,
        font: Option<Vec<u8>>,
        prefers_dark: Option<bool>,
    ) -> Self {
        let ctx = &cc.egui_ctx;
        if let Some(font) = font {
            let mut fonts = egui::FontDefinitions::empty();
            fonts
                .font_data
                .insert("ui".into(), egui::FontData::from_owned(font).into());
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.insert(family, vec!["ui".into()]);
            }
            ctx.set_fonts(fonts);
        }

        self.dark = prefers_dark.unwrap_or(ctx.theme() == egui::Theme::Dark);
        self.avatars = self
            .profiles
            .iter()
            .map(|view| {
                let path = view.avatar_path.as_ref()?;
                load_avatar_texture(ctx, path).ok()
            })
            .collect();
        self
    }

    pub(crate) fn column_count(count: usize) -> usize {
        let rows = count.div_ceil(MAX_COLUMNS).max(1);
        count.div_ceil(rows).max(1)
    }

    pub(crate) fn window_width(count: usize) -> f32 {
        let cols = Self::column_count(count);
        let cards = cols as f32 * CARD_WIDTH + (cols - 1) as f32 * GAP;
        2.0 * PANEL_PADDING + cards.max(MIN_CONTENT_WIDTH)
    }

    pub(crate) fn window_height(count: usize) -> f32 {
        let rows = count.div_ceil(Self::column_count(count));
        2.0 * PANEL_PADDING + HEADER_HEIGHT + rows as f32 * (CARD_HEIGHT + GAP)
    }

    fn launch_profile(&mut self, index: usize, ctx: &egui::Context) {
        let Some(view) = self.profiles.get(index) else { return };
        match launch(&self.browser_bin, self.url.as_deref(), &view.profile.directory) {
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(err) => self.error = Some(format!("Could not launch browser: {err:#}")),
        }
    }

    fn header(&mut self, ui: &mut egui::Ui, rect: Rect, pal: &Palette) {
        let close_rect = Rect::from_min_size(
            Pos2::new(rect.right() - HEADER_HEIGHT, rect.top()),
            Vec2::splat(HEADER_HEIGHT),
        );
        let drag_rect = Rect::from_min_max(rect.min, Pos2::new(close_rect.left() - 8.0, rect.bottom()));

        let drag = ui.interact(drag_rect, ui.id().with("drag"), Sense::click());
        if drag.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        match self.url.clone() {
            Some(url) => {
                if drag.secondary_clicked() {
                    ui.ctx().copy_text(url.clone());
                    self.copied_at = Some(Instant::now());
                }
                self.url_pill(ui, drag_rect, &url, pal);
            }
            None => {
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    &self.title,
                    FontId::proportional(15.0),
                    pal.text,
                );
            }
        }

        let close = ui.interact(close_rect, ui.id().with("close"), Sense::click());
        let center = close_rect.center();
        let fill = if close.hovered() { pal.surface_active } else { pal.surface };
        ui.painter().circle_filled(center, HEADER_HEIGHT / 2.0, fill);
        let stroke = Stroke::new(1.5_f32, pal.muted_text);
        let d = 4.5;
        ui.painter().line_segment([center + Vec2::new(-d, -d), center + Vec2::new(d, d)], stroke);
        ui.painter().line_segment([center + Vec2::new(-d, d), center + Vec2::new(d, -d)], stroke);
        if close.clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn url_pill(&mut self, ui: &mut egui::Ui, rect: Rect, url: &str, pal: &Palette) {
        ui.painter()
            .rect_filled(rect, CornerRadius::same((rect.height() / 2.0) as u8), pal.surface);

        let copied = self
            .copied_at
            .is_some_and(|at| at.elapsed() < COPIED_FOR);
        if copied {
            ui.ctx().request_repaint_after(COPIED_FOR);
        }
        let (text, color) = if copied {
            ("Copied to clipboard", pal.accent)
        } else {
            (url, pal.text)
        };

        let text_rect = rect.shrink2(Vec2::new(16.0, 0.0));
        let output = ui
            .scope_builder(egui::UiBuilder::new().max_rect(text_rect), |ui| {
                ui.visuals_mut().clip_rect_margin = 0.0;
                egui::ScrollArea::horizontal()
                    .id_salt("url")
                    .auto_shrink([false; 2])
                    .scroll_source(egui::scroll_area::ScrollSource::MOUSE_WHEEL)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.set_height(text_rect.height());
                        ui.horizontal_centered(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(text).size(14.0).color(color),
                                )
                                .selectable(false)
                                .sense(Sense::hover())
                                .extend(),
                            );
                        });
                    })
            })
            .inner;

        let offset = output.state.offset.x;
        let max = output.content_size.x - output.inner_rect.width();
        if offset > 0.5 {
            fade(ui, text_rect, pal.surface, true);
        }
        if offset < max - 0.5 {
            fade(ui, text_rect, pal.surface, false);
        }
    }

    fn card(&mut self, ui: &mut egui::Ui, rect: Rect, index: usize, pal: &Palette) {
        let response = ui.interact(rect, ui.id().with(("card", index)), Sense::click());
        let painter = ui.painter();
        let bg = if response.is_pointer_button_down_on() {
            pal.surface_active
        } else if response.hovered() {
            pal.surface_hover
        } else {
            Color32::TRANSPARENT
        };
        painter.rect_filled(rect, CornerRadius::same(12), bg);

        let radius = AVATAR_SIZE / 2.0;
        let avatar = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 16.0 + radius),
            Vec2::splat(AVATAR_SIZE),
        );
        let profile = &self.profiles[index].profile;
        painter.circle_filled(avatar.center(), radius, pal.surface);
        match &self.avatars[index] {
            Some(texture) => {
                let [w, h] = texture.size().map(|v| v as f32);
                let side = w.min(h);
                let uv = Rect::from_center_size(
                    Pos2::new(0.5, 0.5),
                    Vec2::new(side / w, side / h),
                );
                painter.add(
                    egui::epaint::RectShape::filled(avatar, CornerRadius::same(radius as u8), Color32::WHITE)
                        .with_texture(texture.id(), uv),
                );
            }
            None => {
                painter.text(
                    avatar.center(),
                    Align2::CENTER_CENTER,
                    initials(&profile.name),
                    FontId::proportional(28.0),
                    pal.muted_text,
                );
            }
        }

        let shortcut = match index {
            0..=8 => Some((index + 1).to_string()),
            9 => Some("0".to_string()),
            _ => None,
        };
        if let Some(label) = shortcut {
            let badge = avatar.center() + Vec2::splat(radius * std::f32::consts::FRAC_1_SQRT_2);
            painter.circle(badge, 12.0, pal.panel_bg, Stroke::new(1.0_f32, pal.panel_border));
            painter.text(badge, Align2::CENTER_CENTER, label, FontId::proportional(12.0), pal.muted_text);
        }

        let mut job = egui::text::LayoutJob::simple_singleline(
            profile.name.clone(),
            FontId::proportional(14.0),
            pal.text,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 16.0);
        let galley = painter.layout_job(job);
        let name_pos = Pos2::new(
            rect.center().x - galley.size().x / 2.0,
            avatar.bottom() + 12.0,
        );
        painter.galley(name_pos, galley, pal.text);

        if response.clicked() {
            self.launch_profile(index, ui.ctx());
        }
    }
}

fn fade(ui: &egui::Ui, rect: Rect, color: Color32, left: bool) {
    let x = if left { rect.left() } else { rect.right() - FADE_WIDTH };
    let fade = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(FADE_WIDTH, rect.height()));
    let (l, r) = if left {
        (color, Color32::TRANSPARENT)
    } else {
        (Color32::TRANSPARENT, color)
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(fade.left_top(), l);
    mesh.colored_vertex(fade.right_top(), r);
    mesh.colored_vertex(fade.right_bottom(), r);
    mesh.colored_vertex(fade.left_bottom(), l);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pal = if self.dark { &DARK } else { &LIGHT };

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        use egui::Key::*;
        let keys = [Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9];
        let digit = ctx.input(|i| (0..10).find(|&n| i.key_pressed(keys[n])));
        if let Some(n) = digit {
            self.launch_profile(if n == 0 { 9 } else { n - 1 }, ctx);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let panel = ui.max_rect();
                let rounding = if cfg!(windows) { 0 } else { WINDOW_ROUNDING };
                ui.painter().rect(
                    panel,
                    CornerRadius::same(rounding),
                    pal.panel_bg,
                    Stroke::new(1.0_f32, pal.panel_border),
                    StrokeKind::Inside,
                );

                let inner = panel.shrink(PANEL_PADDING);
                let header = Rect::from_min_size(inner.min, Vec2::new(inner.width(), HEADER_HEIGHT));
                self.header(ui, header, pal);

                let columns = Self::column_count(self.profiles.len());
                let count = self.profiles.len();
                for start in (0..count).step_by(columns) {
                    let in_row = columns.min(count - start);
                    let row_width = in_row as f32 * CARD_WIDTH + (in_row - 1) as f32 * GAP;
                    let row = start / columns;
                    let top = header.bottom() + GAP + row as f32 * (CARD_HEIGHT + GAP);
                    for i in 0..in_row {
                        let left = inner.center().x - row_width / 2.0 + i as f32 * (CARD_WIDTH + GAP);
                        let rect = Rect::from_min_size(Pos2::new(left, top), Vec2::new(CARD_WIDTH, CARD_HEIGHT));
                        self.card(ui, rect, start + i, pal);
                    }
                }

                if let Some(err) = &self.error {
                    ui.painter().text(
                        Pos2::new(inner.left(), panel.bottom() - PANEL_PADDING / 2.0),
                        Align2::LEFT_CENTER,
                        err,
                        FontId::proportional(12.0),
                        pal.error_text,
                    );
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::App;

    #[test]
    fn columns_balance_rows() {
        let cols = [1, 2, 4, 5, 6, 7, 8, 9].map(App::column_count);
        assert_eq!(cols, [1, 2, 4, 3, 3, 4, 4, 3]);
    }
}
