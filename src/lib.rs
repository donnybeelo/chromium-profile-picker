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
pub(crate) mod system;

pub fn run() -> Result<()> {
    use std::env;

    use eframe::egui;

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

    let system = std::thread::spawn(|| (system::ui_font(), system::prefers_dark()));
    let app_id = browser_config
        .wm_class
        .clone()
        .unwrap_or_else(|| "chromium-profile-picker".into());
    let count = profiles.len();
    let app = App::new(url, profiles, browser_config);
    let title = app.title.clone();
    let size = [App::window_width(count), App::window_height(count)];

    let viewport = egui::ViewportBuilder::default()
        .with_app_id(app_id)
        .with_title(&title)
        .with_decorations(false)
        .with_transparent(cfg!(not(target_os = "windows")))
        .with_resizable(false)
        .with_inner_size(size)
        .with_min_inner_size(size)
        .with_max_inner_size(size);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        &title,
        options,
        Box::new(move |cc| {
            let (font, prefers_dark) = system.join().unwrap_or((None, None));
            Ok(Box::new(app.into_running(cc, font, prefers_dark)))
        }),
    )
    .map_err(|err| anyhow::anyhow!("failed to start GUI: {err}"))
}
