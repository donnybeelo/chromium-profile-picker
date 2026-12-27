#[cfg(all(unix, not(target_os = "macos")))]
use std::process::Command;

#[cfg(all(unix, not(target_os = "macos")))]
fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn font_paths() -> Vec<String> {
    let family = run("gsettings", &["get", "org.gnome.desktop.interface", "font-name"])
        .map(|name| {
            let name = name.trim_matches('\'');
            name.rsplit_once(' ')
                .filter(|(_, size)| size.parse::<f32>().is_ok())
                .map_or(name, |(family, _)| family)
                .to_string()
        })
        .unwrap_or_else(|| "sans-serif".into());

    [family.as_str(), "sans-serif"]
        .iter()
        .filter_map(|pattern| run("fc-match", &["-f", "%{file}", pattern]))
        .collect()
}

#[cfg(target_os = "macos")]
fn font_paths() -> Vec<String> {
    ["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"]
        .map(String::from)
        .to_vec()
}

#[cfg(windows)]
fn font_paths() -> Vec<String> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    vec![format!("{dir}\\Fonts\\segoeui.ttf"), format!("{dir}\\Fonts\\arial.ttf")]
}

pub(crate) fn ui_font() -> Option<Vec<u8>> {
    font_paths().iter().find_map(|path| std::fs::read(path).ok())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn prefers_dark() -> Option<bool> {
    let reply = run(
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Settings.ReadOne",
            "org.freedesktop.appearance",
            "color-scheme",
        ],
    )?;
    Some(reply.contains("uint32 1"))
}

#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn prefers_dark() -> Option<bool> {
    None
}
