use anyhow::Result;

pub(crate) mod app;
pub(crate) mod avatars;
pub(crate) mod browser;
pub(crate) mod config;
pub(crate) mod constants;
pub(crate) mod models;
pub(crate) mod process;
pub(crate) mod profiles;
#[cfg(target_os = "windows")]
pub(crate) mod register;

pub fn run() -> Result<()> {
    use std::env;

    use gpui::{
        px, size, AppContext, Bounds, WindowBackgroundAppearance, WindowBounds,
        WindowDecorations, WindowOptions,
    };

    use crate::app::App;
    use crate::config::{load_browser_config, normalize_url};
    use crate::profiles::load_profiles;

    let args: Vec<String> = env::args().skip(1).collect();

    #[cfg(target_os = "windows")]
    {
        if args.iter().any(|a| a == "--set-default") {
            if let Err(e) = register::register() {
                eprintln!("Warning: could not register app: {e}");
            }
            register::open_default_apps_settings();
            return Ok(());
        }
        if let Err(e) = register::register() {
            eprintln!("Warning: could not register app: {e}");
        }
    }

    let browser_config = load_browser_config().unwrap_or_else(|e| {
        eprintln!("Error: {e}");
        std::process::exit(1);
    });

    let url = normalize_url(&args.join(" "));
    let profiles = load_profiles(browser_config.config_dir_path());

    if profiles.is_empty() {
        eprintln!("No profiles found in {}.", browser_config.config_dir);
        std::process::exit(1);
    }

    let app_id = browser_config
        .wm_class
        .clone()
        .unwrap_or_else(|| "chromium-profile-picker".into());
    let count = profiles.len();

    gpui_platform::application().run(move |cx: &mut gpui::App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();

        let window_size = size(px(App::window_width(count)), px(App::window_height(count)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, window_size, cx))),
            titlebar: None,
            window_decorations: Some(WindowDecorations::Client),
            window_background: WindowBackgroundAppearance::Transparent,
            app_id: Some(app_id),
            is_resizable: false,
            ..Default::default()
        };

        let opened = cx.open_window(options, move |window, cx| {
            cx.new(|cx| App::new(url, profiles, browser_config, window, cx))
        });
        cx.spawn(async move |cx| {
            if let Err(err) = opened.await {
                eprintln!("Error: could not open window: {err:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });

    Ok(())
}
