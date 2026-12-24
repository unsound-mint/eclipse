use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eclipse_protocol::Profile;
use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

use crate::model::{Link, State};
use crate::settings::APP_ID;
use crate::updater::Update;

pub type Slot = Arc<Mutex<Option<Tray>>>;

pub const TRAY: &str = if cfg!(target_os = "macos") {
    "menu bar"
} else {
    "system tray"
};

const ICON_NAME: &str = "dev.eclipse-panel.app-symbolic";

fn icon_is_installed() -> bool {
    let file = format!("icons/hicolor/symbolic/apps/{ICON_NAME}.svg");
    let own = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".local/share")));
    let shared = std::env::var_os("XDG_DATA_DIRS")
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    own.into_iter()
        .chain(std::env::split_paths(&shared))
        .any(|dir| dir.join(&file).is_file())
}

pub fn install(app: AppHandle<State>) -> Slot {
    let slot: Slot = Arc::new(Mutex::new(None));
    let spec = TraySpec::new(APP_ID, "Eclipse", icon())
        .tooltip("Eclipse")
        .menu(menu(None, &[], false, &Update::Off));
    let spec = if cfg!(target_os = "linux") && icon_is_installed() {
        spec.icon_name(ICON_NAME)
    } else {
        spec
    };
    let on_event = move |event: TrayEvent| match event {
        TrayEvent::Activate { token: Some(token) } => app.activate(token),
        TrayEvent::Activate { token: None } => app.open(),
        TrayEvent::Menu(id) => match id.as_str() {
            "open" => app.open(),
            "quit" => app.quit(),
            "check-update" => app.update(|s, _| s.check_for_updates()),
            "install-update" => app.update(|s, _| s.install_update()),
            other => {
                if let Some(profile) = other
                    .strip_prefix("profile-")
                    .and_then(|n| n.parse().ok())
                    .and_then(Profile::new)
                {
                    app.update(move |s, _| s.use_profile(profile));
                }
            }
        },
        _ => {}
    };
    match Tray::new(spec, on_event) {
        Ok(tray) => *lock(&slot) = Some(tray),
        Err(e) => crate::log::line(&format!("No {TRAY} icon: {e}")),
    }
    slot
}

fn lock(slot: &Slot) -> std::sync::MutexGuard<'_, Option<Tray>> {
    slot.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn refresh(s: &State) {
    let guard = lock(&s.tray);
    let Some(tray) = guard.as_ref() else { return };
    let profiles: Vec<(Profile, String)> = s
        .profiles_in_use()
        .into_iter()
        .map(|p| (p, s.settings.profile_name(p)))
        .collect();
    let connected = s.link == Link::Connected && s.snapshot.is_some();
    let active = s.active();
    tray.set_menu(menu(active, &profiles, connected, s.updater.status()));
    tray.set_tooltip(match active {
        Some(profile) if connected => format!("Eclipse · {}", s.settings.profile_name(profile)),
        _ => "Eclipse · keyboard not connected".to_owned(),
    });
}

fn menu(
    active: Option<Profile>,
    profiles: &[(Profile, String)],
    connected: bool,
    update: &Update,
) -> Vec<TrayItem> {
    let mut items = vec![TrayItem::action("open", "Open Eclipse…"), TrayItem::Separator];
    if connected {
        for (profile, name) in profiles {
            items.push(TrayItem::check(
                format!("profile-{}", profile.number()),
                name.clone(),
                active == Some(*profile),
            ));
        }
    } else {
        items.push(TrayItem::action("searching", "Keyboard not connected"));
    }
    items.push(TrayItem::Separator);
    if let Some(item) = update_item(update) {
        items.push(item);
    }
    items.push(TrayItem::action("quit", "Quit Eclipse"));
    items
}

fn update_item(update: &Update) -> Option<TrayItem> {
    Some(match update {
        Update::Off => return None,
        Update::Ready(version) => {
            TrayItem::action("install-update", format!("Restart to Update to {version}"))
        }
        Update::Manual(version) => TrayItem::action("install-update", format!("Download Eclipse {version}…")),
        Update::Checking => TrayItem::action("check-update", "Checking for Updates…").enabled(false),
        Update::Downloading { .. } | Update::Installing(_) => {
            TrayItem::action("check-update", "Updating Eclipse…").enabled(false)
        }
        Update::Idle | Update::UpToDate | Update::Failed(_) => {
            TrayItem::action("check-update", "Check for Updates…")
        }
    })
}

fn icon() -> TrayIcon {
    const SIZE: u32 = 44;
    const INK: u8 = if cfg!(target_os = "linux") { 170 } else { 0 };
    let mut pixels = vec![0u8; (SIZE * SIZE * 4) as usize];
    let body = |x: f32, y: f32| rounded_box(x - 22.0, y - 22.0, 18.0, 11.0, 4.0);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let outline = (1.6 - body(fx, fy).abs()).clamp(0.0, 1.0);
            let keys = key_dots(fx, fy);
            let alpha = (outline.max(keys) * 255.0).round() as u8;
            let i = ((y * SIZE + x) * 4) as usize;
            pixels[i..i + 4].copy_from_slice(&[INK, INK, INK, alpha]);
        }
    }
    TrayIcon::rgba(SIZE, SIZE, pixels).template(true)
}

fn rounded_box(x: f32, y: f32, half_w: f32, half_h: f32, r: f32) -> f32 {
    let qx = x.abs() - half_w + r;
    let qy = y.abs() - half_h + r;
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}

fn key_dots(x: f32, y: f32) -> f32 {
    let mut best: f32 = 0.0;
    for row in 0..2 {
        for col in 0..6 {
            let cx = 9.5 + col as f32 * 5.0;
            let cy = 17.5 + row as f32 * 5.0;
            best = best.max((1.0 - rounded_box(x - cx, y - cy, 1.6, 1.6, 0.6)).clamp(0.0, 1.0));
        }
    }
    let space = (1.0 - rounded_box(x - 22.0, y - 28.0, 8.0, 1.4, 1.0)).clamp(0.0, 1.0);
    best.max(space)
}
