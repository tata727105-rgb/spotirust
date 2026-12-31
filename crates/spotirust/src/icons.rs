//! The icon of the app. The system shows it wherever it shows Spotirust: on the window, in the tray,
//! and on what starts it. A Mac has a setting of its own for the look of all icons, which
//! `assets/macos/Spotirust.icon` follows.
use super::*;
use rust_glass::WindowIcon;
use std::cell::Cell;

/// A file with pictures of 16 to 256 pixels.
fn ico() -> &'static [u8] {
    include_bytes!("../../../assets/spotirust.ico")
}

/// The pictures in its file, the smallest first, with their sizes.
fn pictures() -> impl Iterator<Item = (u32, &'static [u8])> {
    let ico = ico();
    let int = move |at: usize, bytes: usize| ico[at..at + bytes].iter().rev().fold(0, |n, b| n << 8 | *b as usize);
    (0..int(4, 2)).map(move |n| {
        let entry = 6 + n * 16;
        let from = int(entry + 12, 4);
        // 256 does not fit into the byte.
        ((ico[entry] as u32 + 255) % 256 + 1, &ico[from..from + int(entry + 8, 4)])
    })
}

/// The smallest picture with at least `size` pixels.
pub fn picture(size: u32) -> WindowIcon {
    let (_, png) = pictures().find(|p| p.0 >= size).or_else(|| pictures().last()).expect("pictures in the icon");
    let image = image::load_from_memory(png).expect("a picture in the icon").into_rgba8();
    WindowIcon { width: image.width(), height: image.height(), rgba: image.into_raw() }
}

/// Gives the window the icon, and again when the scale of the display changes.
pub fn follow(window: &Window) {
    type Shown = (rust_glass::winit::window::WindowId, u32);
    thread_local! {
        static SHOWN: Cell<Option<Shown>> = const { Cell::new(None) };
    }
    let now = (window.id(), (window.scale_factor() * 100.) as u32);
    if SHOWN.replace(Some(now)) != Some(now) {
        show(window)
    }
}

#[cfg(not(target_os = "macos"))]
fn window_icon(size: f64) -> Option<rust_glass::winit::window::Icon> {
    let p = picture(size.round() as u32);
    rust_glass::winit::window::Icon::from_rgba(p.rgba, p.width, p.height).ok()
}

#[cfg(windows)]
fn show(window: &Window) {
    use rust_glass::winit::platform::windows::WindowExtWindows;
    let scale = window.scale_factor();
    window.set_window_icon(window_icon(16. * scale));
    // The taskbar shows this one, in 24 points.
    window.set_taskbar_icon(window_icon(24. * scale));
    tray::refresh_icon()
}

/// X11 only. Wayland takes the icon of the desktop entry.
#[cfg(not(any(windows, target_os = "macos")))]
fn show(window: &Window) {
    window.set_window_icon(window_icon(64.))
}

#[cfg(target_os = "macos")]
fn show(_window: &Window) {}

/// Restores the icon of the app where an older version left one of its other icons.
pub fn restore() {
    #[cfg(any(windows, target_os = "linux"))]
    let _ = std::thread::Builder::new().name("spotirust-icon".into()).spawn(everywhere);
}

/// Whether the folders of the desktop are out of reach.
#[cfg(target_os = "linux")]
fn is_enclosed() -> bool {
    // A terminal in a snap passes its variables on to other programs.
    let snap = || std::env::var_os("SNAP").is_some_and(|dir| std::env::current_exe().is_ok_and(|exe| exe.starts_with(dir)));
    std::path::Path::new("/.flatpak-info").exists() || snap()
}

/// Shortcuts have their icon from the executable now.
#[cfg(windows)]
fn everywhere() {
    let Ok(exe) = std::env::current_exe() else { return };
    let dir = user_data::data_dir().join("icons");
    let _ = setup::install::restore_icon(&exe, &dir);
    for name in ["classic.ico", "dark.ico", "graphite.ico", "midnight.ico", "silver.ico"] {
        let _ = std::fs::remove_file(dir.join(name));
    }
    let _ = std::fs::remove_dir(&dir);
}

/// The menu of apps, and the window on Wayland.
#[cfg(target_os = "linux")]
fn everywhere() {
    let data = user_data::data_dir();
    if let Some(base) = data.parent().filter(|p| p.is_absolute() && !is_enclosed()) {
        restore_theme(&base.join("icons/hicolor"));
    }
}

/// The pictures of the old icon choices, all of which were made by us. The menu of apps keeps a
/// picture the listener put there by hand.
#[cfg(all(unix, any(target_os = "linux", test)))]
const LEGACY_GENERATED: [u64; 40] = [
    0x37ae6211b484f5c6, 0x214e4d62d524d571, 0x9504ba295231a8d6, 0x4c19739319b33e4d,
    0xefa8e6535cd1d7b3, 0x6b06e1e01f5b7e21, 0xef0d92634d057342, 0x72eef4e701a2021b,
    0x63d3e8dc0a54676e, 0xf020f29460b46349, 0xcddd265031e428a2, 0x84bbc423d53b468b,
    0xde63eda06ce92019, 0xe4af6887ef256203, 0x8c6e0549b3eb7fef, 0xfe13a73b7eea7540,
    0xf82939a7758848f7, 0xe0e353b02defc4e3, 0xdff0ff95ab2128c7, 0x2a699a18ae6447fe,
    0x65597a01c66389e9, 0xdfc93aca7a3d9dd7, 0x77fd9cf6a2283378, 0x67e7493e762c49a7,
    0x7bb7d84c5cf5b912, 0xab7800fb8f354c9a, 0xf83672bd3adbe89a, 0x03bffdc173482b95,
    0xbb87c08034c7545c, 0x35e3297901c66e7b, 0x360316b7396f6845, 0x3b0e2d0dc14002d1,
    0x7d1956063a050a3f, 0x2821e1ad98e2bfc3, 0x157436eb4658fe0f, 0x0af2c989bdd39d1c,
    0x9ded3df5177cbebe, 0x9e3f42e1a58897a2, 0x1cf227e06b375eb6, 0xab6fc2f23219b752,
];

#[cfg(all(unix, any(target_os = "linux", test)))]
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// The 512-pixel logo that older versions wrote to the theme.
#[cfg(all(unix, any(target_os = "linux", test)))]
const OLD_LOGO_512: u64 = 0xa2519c4d17710e39;

#[cfg(all(unix, any(target_os = "linux", test)))]
fn legacy_generated(png: &[u8]) -> bool {
    const MARK: &[u8] = b"Spotirust icon";
    let hash = fnv1a(png);
    png.windows(MARK.len()).any(|w| w == MARK) || LEGACY_GENERATED.contains(&hash) || hash == OLD_LOGO_512
}

/// Takes the old choices out of the menu of apps without a package of its own, so the icon of the
/// app shows. A picture somebody put there by hand stays.
#[cfg(all(unix, any(target_os = "linux", test)))]
fn restore_theme(theme: &std::path::Path) -> bool {
    let mut changed = false;
    for size in pictures().map(|p| p.0).chain([512]) {
        // The theme has no such folders.
        if size == 20 || size == 40 {
            continue;
        }
        let dir = theme.join(format!("{size}x{size}/apps"));
        let file = dir.join(format!("{APP_ID}.png"));
        let Some(old) = std::fs::read(&file).ok() else { continue };
        if legacy_generated(&old) {
            changed |= std::fs::remove_file(&file).is_ok();
        }
    }
    if changed {
        // Desktops look at the time of the folder.
        let _ = std::fs::File::open(theme).and_then(|dir| dir.set_modified(std::time::SystemTime::now()));
    }
    changed
}

#[cfg(not(any(windows, target_os = "linux")))]
fn everywhere() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_icon_has_a_picture_for_every_size() {
        assert_eq!(pictures().map(|p| p.0).collect::<Vec<_>>(), [16, 20, 24, 32, 40, 48, 64, 128, 256]);
        for (wanted, got) in [(16, 16), (18, 20), (36, 40), (64, 64), (300, 256)] {
            let p = picture(wanted);
            assert_eq!((p.width, p.height, p.rgba.len()), (got, got, (got * got * 4) as usize));
            assert!(p.rgba[3] < 30 && p.rgba[((got / 2 * got + got / 2) * 4 + 3) as usize] == 255, "round corners");
        }
    }

    #[test]
    fn an_old_icon_setting_costs_no_settings() {
        let zoom = |icon: &str| serde_json::from_str::<Extras>(&format!(r#"{{"icon":{icon},"zoom":2}}"#)).map(|e| e.zoom).ok();
        assert_eq!(zoom("\"Midnight\""), Some(2));
        assert_eq!(zoom("\"Aurora\""), Some(2));
        assert_eq!(serde_json::from_str::<Extras>(r#"{"zoom":2}"#).unwrap().zoom, 2);
    }

    #[cfg(unix)]
    #[test]
    fn the_menu_of_apps_keeps_only_the_icon_of_the_app() {
        let theme = std::env::temp_dir().join(format!("spotirust-icons-{}", uuid::Uuid::new_v4()));
        let file = |size: u32| theme.join(format!("{size}x{size}/apps/{APP_ID}.png"));
        assert!(!restore_theme(&theme) && !theme.exists());
        let old = b"\x89PNG\r\n\x1a\nComment\0Spotirust icon";
        std::fs::create_dir_all(file(48).parent().unwrap()).unwrap();
        std::fs::create_dir_all(file(512).parent().unwrap()).unwrap();
        std::fs::write(file(48), old).unwrap();
        std::fs::write(file(512), old).unwrap();
        assert!(restore_theme(&theme));
        assert!(!file(48).exists() && !file(512).exists());
        assert!(!restore_theme(&theme));
        // Setup without a package has put the old one there, and the listener may have their own.
        let mine = b"a picture of the listener";
        std::fs::write(file(48), mine).unwrap();
        std::fs::write(file(512), mine).unwrap();
        assert!(!restore_theme(&theme));
        assert_eq!(std::fs::read(file(48)).unwrap(), mine);
        assert_eq!(std::fs::read(file(512)).unwrap(), mine);
        std::fs::remove_dir_all(theme).unwrap()
    }
}
