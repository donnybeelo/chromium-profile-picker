use std::time::Duration;

use gpui::{
    div, hsla, img, linear_color_stop, linear_gradient, prelude::*, px, BoxShadow, ClipboardItem,
    Context, Decorations, FocusHandle, FontWeight, Hsla, KeyDownEvent, MouseButton, ObjectFit,
    ScrollHandle, Window,
};

use crate::avatars::ensure_avatar_png;
use crate::browser::BrowserConfig;
use crate::constants::*;
use crate::models::{Profile, ProfileView};
use crate::process::launch;
use crate::profiles::initials;

pub(crate) struct App {
    pub(crate) url: Option<String>,
    pub(crate) profiles: Vec<ProfileView>,
    pub(crate) browser_bin: String,
    pub(crate) title: String,
    pub(crate) error: Option<String>,
    pub(crate) copied: bool,
    pub(crate) focus: FocusHandle,
    pub(crate) url_scroll: ScrollHandle,
}

impl App {
    pub(crate) fn new(
        url: Option<String>,
        profiles: Vec<Profile>,
        browser: BrowserConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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
                let avatar_path = custom.or_else(|| {
                    profile.avatar_url.as_deref().and_then(ensure_avatar_png)
                });
                ProfileView {
                    profile,
                    avatar_path,
                }
            })
            .collect();

        let title = format!("{} — Profile Picker", browser.name);
        window.set_window_title(&title);

        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        cx.on_next_frame(window, |_, _, cx| cx.notify());

        Self {
            url,
            profiles,
            browser_bin: browser.binary,
            title,
            error: None,
            copied: false,
            focus,
            url_scroll: ScrollHandle::new(),
        }
    }

    pub(crate) fn column_count(count: usize) -> usize {
        let rows = count.div_ceil(MAX_COLUMNS).max(1);
        count.div_ceil(rows).max(1)
    }

    pub(crate) fn window_width(count: usize) -> f32 {
        let cols = Self::column_count(count);
        let cards = cols as f32 * CARD_WIDTH + (cols - 1) as f32 * GAP;
        2.0 * (WINDOW_SHADOW + PANEL_PADDING) + cards.max(MIN_CONTENT_WIDTH)
    }

    pub(crate) fn window_height(count: usize) -> f32 {
        let rows = count.div_ceil(Self::column_count(count));
        2.0 * (WINDOW_SHADOW + PANEL_PADDING) + HEADER_HEIGHT + rows as f32 * (CARD_HEIGHT + GAP)
    }

    fn launch_profile(&mut self, profile_dir: &str, cx: &mut Context<Self>) {
        match launch(&self.browser_bin, self.url.as_deref(), profile_dir) {
            Ok(_) => cx.quit(),
            Err(err) => {
                self.error = Some(format!("Could not launch browser: {err:#}"));
                cx.notify();
            }
        }
    }

    fn copy_url(&mut self, cx: &mut Context<Self>) {
        let Some(url) = self.url.clone() else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(url));
        self.copied = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => cx.quit(),
            key => {
                let Ok(n) = key.parse::<usize>() else { return };
                let index = if n == 0 { 9 } else { n - 1 };
                if let Some(view) = self.profiles.get(index) {
                    let dir = view.profile.directory.clone();
                    self.launch_profile(&dir, cx);
                }
            }
        }
    }

    fn header(&self, pal: &Palette, cx: &Context<Self>) -> impl IntoElement {
        let close_hover = pal.surface_active;
        let scrolled = -self.url_scroll.offset().x;
        let max_scroll = self.url_scroll.max_offset().x;
        let drag_area = div()
            .id("drag-area")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move());

        let drag_area = match &self.url {
            Some(url) => drag_area.child(
                div()
                    .id("url")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px_4()
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(pal.surface)
                    .text_sm()
                    .text_color(if self.copied { pal.accent } else { pal.text })
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .id("url-text")
                                    .w_full()
                                    .flex()
                                    .whitespace_nowrap()
                                    .overflow_x_scroll()
                                    .track_scroll(&self.url_scroll)
                                    .child(div().flex_none().child(if self.copied {
                                        "Copied to clipboard".to_string()
                                    } else {
                                        url.clone()
                                    })),
                            )
                            .when(scrolled > px(0.), |d| d.child(fade(pal, true)))
                            .when(scrolled < max_scroll, |d| d.child(fade(pal, false))),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, _, cx| this.copy_url(cx)),
                    ),
            ),
            None => drag_area
                .justify_center()
                .font_weight(FontWeight::SEMIBOLD)
                .child(self.title.clone()),
        };

        div()
            .h(px(HEADER_HEIGHT))
            .flex()
            .items_center()
            .gap_2()
            .when(self.url.is_none(), |header| {
                header.child(div().flex_none().size(px(HEADER_HEIGHT)))
            })
            .child(drag_area)
            .child(
                div()
                    .id("close")
                    .size(px(HEADER_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .bg(pal.surface)
                    .text_color(pal.muted_text)
                    .hover(move |s| s.bg(close_hover))
                    .child("✕")
                    .on_click(|_, _, cx| cx.quit()),
            )
    }

    fn card(
        &self,
        index: usize,
        view: &ProfileView,
        pal: &Palette,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let dir = view.profile.directory.clone();
        let (hover, active) = (pal.surface_hover, pal.surface_active);

        let avatar = match &view.avatar_path {
            Some(path) => img(path.clone())
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => div()
                .text_2xl()
                .text_color(pal.muted_text)
                .child(initials(&view.profile.name))
                .into_any_element(),
        };

        let shortcut = match index {
            0..=8 => Some((index + 1).to_string()),
            9 => Some("0".to_string()),
            _ => None,
        };

        div()
            .id(("profile", index))
            .w(px(CARD_WIDTH))
            .h(px(CARD_HEIGHT))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .px_2()
            .rounded_xl()
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(active))
            .on_click(cx.listener(move |this, _, _, cx| this.launch_profile(&dir, cx)))
            .child(
                div()
                    .relative()
                    .size(px(AVATAR_SIZE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(pal.surface)
                    .child(avatar)
                    .children(shortcut.map(|label| {
                        div()
                            .absolute()
                            .bottom_0()
                            .right_0()
                            .size(px(24.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(pal.panel_bg)
                            .border_1()
                            .border_color(pal.panel_border)
                            .text_xs()
                            .text_color(pal.muted_text)
                            .child(label)
                    })),
            )
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_sm()
                    .truncate()
                    .child(view.profile.name.clone()),
            )
    }
}

fn fade(pal: &Palette, left: bool) -> impl IntoElement {
    let solid = Hsla::from(pal.surface);
    let clear = Hsla { a: 0., ..solid };
    let (from, to) = if left { (solid, clear) } else { (clear, solid) };
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(24.))
        .map(|d| if left { d.left_0() } else { d.right_0() })
        .bg(linear_gradient(
            90.,
            linear_color_stop(from, 0.),
            linear_color_stop(to, 1.),
        ))
}

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = palette(window.appearance());
        let columns = Self::column_count(self.profiles.len());
        let decorations = window.window_decorations();
        let (rounding, shadow) = (px(WINDOW_ROUNDING), px(WINDOW_SHADOW));
        window.set_client_inset(shadow);

        let panel = div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .size_full()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(PANEL_PADDING))
            .bg(pal.panel_bg)
            .text_color(pal.text)
            .child(self.header(&pal, cx))
            .children(self.profiles.chunks(columns).enumerate().map(|(row, chunk)| {
                div()
                    .flex()
                    .justify_center()
                    .gap(px(GAP))
                    .children(chunk.iter().enumerate().map(|(i, view)| {
                        self.card(row * columns + i, view, &pal, cx)
                    }))
            }))
            .children(
                self.error
                    .clone()
                    .map(|err| div().text_sm().text_color(pal.error_text).child(err)),
            );

        div().size_full().map(|root| match decorations {
            Decorations::Server => root.child(panel),
            Decorations::Client { tiling } => root
                .when(!tiling.top, |d| d.pt(shadow))
                .when(!tiling.bottom, |d| d.pb(shadow))
                .when(!tiling.left, |d| d.pl(shadow))
                .when(!tiling.right, |d| d.pr(shadow))
                .child(
                    panel
                        .border_color(pal.panel_border)
                        .when(!(tiling.top || tiling.left), |d| d.rounded_tl(rounding))
                        .when(!(tiling.top || tiling.right), |d| d.rounded_tr(rounding))
                        .when(!(tiling.bottom || tiling.left), |d| d.rounded_bl(rounding))
                        .when(!(tiling.bottom || tiling.right), |d| d.rounded_br(rounding))
                        .when(!tiling.top, |d| d.border_t_1())
                        .when(!tiling.bottom, |d| d.border_b_1())
                        .when(!tiling.left, |d| d.border_l_1())
                        .when(!tiling.right, |d| d.border_r_1())
                        .when(!tiling.is_tiled(), |d| {
                            d.shadow(vec![BoxShadow::new(px(0.), px(0.), hsla(0., 0., 0., 0.4))
                                .blur_radius(shadow / 2.)])
                        }),
                ),
        })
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
