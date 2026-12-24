mod access;
mod command;
mod device;
mod labels;
mod log;
mod login;
mod model;
mod presets;
mod settings;
mod status;
mod tester;
mod theme;
mod tray;
#[cfg_attr(
    not(target_os = "macos"),
    allow(
        dead_code,
        reason = "updates install only on macOS; other builds keep the states the Settings view and the menu read"
    )
)]
mod updater;
mod view;

use std::process::{Command, ExitCode, Stdio};

use eclipse_protocol::{
    ColourSlot, Direction, Effect, KEYS, Layer, Lighting, MODELS, PerKeyColours, Recording, Rgb, key_by_id,
};
use rune::{App, AppSpec, Key, KeyEvent, LaunchArgs, LocalTime, Mods, TextEdit, Tx};

use crate::command::Launch;
use crate::model::{Link, Lost, PerKey, Reveal, State, Tab};
use crate::settings::Settings;
use crate::status::StatusFile;

const BACKGROUND: &str = "--background";

const HEADLESS_FLAGS: [&str; 10] = [
    "--snap",
    "--tree",
    "--script",
    "--list-scenes",
    "--list-windows",
    "--trace",
    "--strip",
    "--video",
    "--html",
    "--desktop",
];

const FONTS: [&[u8]; 6] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Bold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
];

const FIXTURE: &str =
    include_str!("../../../crates/eclipse-protocol/tests/fixtures/onionite-87-ansi-bl.replies");

const FIXTURE_MODEL: &str = "DPKB_ONIONITE_87_ANSI_BL";

fn fixture_snapshot(hardware_name: &str) -> Option<model::Snapshot> {
    let model = MODELS.iter().find(|m| m.hardware_name == hardware_name);
    let recording = Recording::parse(FIXTURE).ok()?;
    model::Snapshot::from_recording(model::Identity::of(model, hardware_name), &recording)
}

fn headless() -> bool {
    std::env::args().any(|a| HEADLESS_FLAGS.contains(&a.as_str()))
}

fn init() -> State {
    let mut s = State::new(if headless() {
        Settings::memory()
    } else {
        Settings::load()
    });
    s.tester.listening = headless();
    s
}

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match ev.key {
        Key::Command('w') => tx.close_window(),
        Key::Command('q') => tx.quit(),
        Key::Command('f') if s.tab == Tab::Keys && s.selected.is_some() => tx.focus(view::keys::SEARCH, true),
        _ => return false,
    }
    true
}

fn on_focus(s: &mut State, focused: bool, tx: &mut Tx) {
    if focused && s.dialog == Some(model::Dialog::Settings) {
        login::refresh(s);
    }
    focus_the_tester(s, focused, tx);
}

fn focus_the_tester(s: &mut State, focused: bool, tx: &mut Tx) {
    s.tester.listening = focused;
    if focused && !tx.text_focused() {
        tx.focus(view::widgets::ROOT, false);
    }
}

fn hand_over() -> ExitCode {
    let mut eclipse = match std::env::current_exe() {
        Ok(program) => Command::new(program),
        Err(e) => {
            eprintln!("eclipse: {e}");
            return ExitCode::FAILURE;
        }
    };
    eclipse
        .arg(BACKGROUND)
        .args(std::env::args_os().skip(1))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut eclipse, 0);
    match eclipse.spawn() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("eclipse: {e}");
            ExitCode::FAILURE
        }
    }
}

fn opened_again(s: &mut State, launch: LaunchArgs, _: &mut Tx) {
    let launch = match Launch::parse(launch.args().iter().cloned()) {
        Ok(launch) => launch,
        Err(problem) => {
            log::line(&format!("Ignored a command: {problem}"));
            return;
        }
    };
    let opens_window = launch.opens_window();
    if !launch.change.is_empty() {
        s.obey(launch.change);
    }
    if opens_window && let Some(app) = &s.app {
        app.open();
    }
}

fn connected_to(s: &mut State, hardware_name: &str) {
    s.link = Link::Connected;
    s.snapshot = fixture_snapshot(hardware_name);
    s.editing = s.active().unwrap_or(model::FIRST_PROFILE);
}

fn connected(s: &mut State) {
    connected_to(s, FIXTURE_MODEL);
}

fn scene_keys(s: &mut State) {
    connected(s);
    let profile = s.editing;
    if let Some(snapshot) = s.snapshot.as_mut() {
        let state = snapshot.profile(profile);
        let (base, fn_layer) =
            presets::with_mac_function_row(&presets::with_mac_layout(&state.base), &state.fn_layer);
        let state = snapshot.profile_mut(profile);
        state.base = base;
        state.fn_layer = fn_layer;
    }
    s.selected = key_by_id("AltLeft").map(|k| k.slot);
    s.group = model::Group::Modifiers;
}

fn scene_live_test(s: &mut State) {
    scene_keys(s);
    s.open_live_test();
    let option = Mods {
        alt: true,
        ..Mods::NONE
    };
    for (code, text, mods) in [
        ("KeyA", "a", Mods::NONE),
        ("AltRight", "", option),
        ("KeyA", "ą", option),
        ("KeyL", "ł", option),
    ] {
        s.tester.record(code.into(), Some(text.into()), mods, true, false);
        s.tester.record(code.into(), None, mods, false, false);
    }
    s.tester.record(
        "AltRight".into(),
        None,
        Mods {
            alt: true,
            ..Mods::NONE
        },
        true,
        false,
    );
}

fn scene_key_search(s: &mut State) {
    scene_keys(s);
    s.search = TextEdit::new("up");
    s.search.focused = true;
}

fn scene_fn_layer(s: &mut State) {
    connected(s);
    s.layer = Layer::Fn;
    s.selected = key_by_id("KeyM").map(|k| k.slot);
    s.group = model::Group::Special;
}

fn scene_lighting(s: &mut State) {
    connected(s);
    s.tab = Tab::Lighting;
    let profile = s.editing;
    if let Some(snapshot) = s.snapshot.as_mut() {
        let lighting = Lighting {
            effect: Effect::WAVE,
            brightness: 3,
            speed: 1,
            direction: Some(Direction::Right),
            rainbow: true,
            color: Rgb::new(255, 190, 0),
        };
        let debounce = snapshot.timing.debounce_ms;
        let settings = snapshot
            .profile(profile)
            .settings
            .with_lighting(&lighting, debounce);
        snapshot.profile_mut(profile).settings = settings;
    }
}

fn scene_per_key(s: &mut State) {
    connected(s);
    s.tab = Tab::Lighting;
    let profile = s.editing;
    let slot = ColourSlot::ALL[1];
    if let Some(snapshot) = s.snapshot.as_mut() {
        let settings = snapshot.profile(profile).settings.with_per_key(slot);
        snapshot.profile_mut(profile).settings = settings;
    }
    s.per_key
        .insert((profile, slot), PerKey::Read(Box::new(movement_keys_lit())));
}

fn movement_keys_lit() -> PerKeyColours {
    let mut colours = PerKeyColours::default();
    let groups: [(&[&str], Rgb); 4] = [
        (
            &[
                "KeyW",
                "KeyA",
                "KeyS",
                "KeyD",
                "ArrowUp",
                "ArrowLeft",
                "ArrowDown",
                "ArrowRight",
            ],
            Rgb::new(255, 96, 0),
        ),
        (
            &[
                "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
            ],
            Rgb::new(0, 200, 255),
        ),
        (&["Escape"], Rgb::new(255, 0, 40)),
        (&["PrintScreen", "ScrollLock", "Pause"], Rgb::new(0, 0, 0)),
    ];
    for key in KEYS {
        colours.set(key.slot, Rgb::new(110, 40, 255));
    }
    for (ids, colour) in groups {
        for key in ids.iter().filter_map(|id| key_by_id(id)) {
            colours.set(key.slot, colour);
        }
    }
    colours
}

fn scene_profile(s: &mut State) {
    connected(s);
    let profile = s.editing;
    if let Some(snapshot) = s.snapshot.as_mut() {
        let base = presets::with_mac_layout(&snapshot.profile(profile).base);
        snapshot.profile_mut(profile).base = base;
    }
    s.settings.set_name(profile, "Mac");
    s.edit_profile(profile);
}

fn scene_profile_menu(s: &mut State) {
    scene_keys(s);
    s.open_profile_menu();
}

fn scene_settings(s: &mut State) {
    connected(s);
    s.settings.set_auto_switch(true);
    s.open_settings();
}

fn scene_unchecked(s: &mut State) {
    connected_to(s, "ALU87A Onionite V2 Stealth");
}

fn scene_searching(_: &mut State) {}

fn scene_lost(s: &mut State) {
    s.lost = Some(Lost {
        at: LocalTime::at_offset(1_797_863_520_000, 0),
        reason: "HID: hidapi error: Device is disconnected".to_owned(),
    });
    s.toggle(Reveal::Details);
}

fn scene_not_allowed(s: &mut State) {
    s.link = Link::NotAllowed("/dev/hidraw2: permission denied".to_owned());
}

fn scene_unavailable(s: &mut State) {
    s.link = Link::Failed("the USB subsystem refused to start".to_owned());
}

type Scene = (&'static str, fn(&mut State));

const SCENES: [Scene; 15] = [
    ("keys", scene_keys),
    ("live-test", scene_live_test),
    ("key-search", scene_key_search),
    ("fn-layer", scene_fn_layer),
    ("lighting", scene_lighting),
    ("per-key", scene_per_key),
    ("profile", scene_profile),
    ("profile-menu", scene_profile_menu),
    ("settings", scene_settings),
    ("update-ready", scene_update_ready),
    ("unchecked", scene_unchecked),
    ("searching", scene_searching),
    ("lost", scene_lost),
    ("unavailable", scene_unavailable),
    ("not-allowed", scene_not_allowed),
];

fn scene_update_ready(s: &mut State) {
    scene_settings(s);
    s.updater = updater::Updater::showing(updater::Update::Ready("0.2.0".to_owned()));
}

fn main() -> ExitCode {
    updater::intercept();
    rune::set_app_id(settings::APP_ID);
    if std::env::args().any(|arg| command::HELP.contains(&arg.as_str())) {
        eprintln!("{}", command::USAGE);
        return ExitCode::SUCCESS;
    }
    let launch = if headless() {
        Launch::default()
    } else {
        match Launch::parse(std::env::args_os().skip(1)) {
            Ok(launch) => launch,
            Err(problem) => {
                eprintln!("eclipse: {problem}\n{}", command::USAGE);
                return ExitCode::from(2);
            }
        }
    };
    if !launch.change.is_empty() && !launch.background {
        return hand_over();
    }
    if !headless() && !rune::single_instance(settings::APP_ID) {
        return ExitCode::SUCCESS;
    }
    let spec = AppSpec {
        scenes: &SCENES,
        on_key: Some(on_key),
        fonts: &FONTS,
        families: ("Geist", "Geist Mono"),
        min_size: Some((1080.0, 720.0)),
        ..AppSpec::new("Eclipse", (1280.0, 860.0), init, view::view)
    };
    let mut app = App::new(spec)
        .titlebar(rune::Titlebar::new(view::HEADER_HEIGHT))
        .keep_running()
        .on_open_args(opened_again)
        .on_focus(on_focus);
    let with_window = launch.opens_window();
    if !with_window && !headless() {
        app = app.windowless();
    }
    if !headless() {
        log::keep_in(settings::log_file());
        let handle = app.handle();
        let slot = tray::install(handle.clone());
        let worker_app = handle.clone();
        handle.update(move |s, _| {
            s.tray = slot;
            s.app = Some(worker_app.clone());
            s.status = StatusFile::for_this_session();
            s.waiting = Some(launch.change).filter(|change| !change.is_empty());
            s.updater = updater::Updater::start(worker_app.clone());
            s.worker = Some(device::spawn(
                worker_app,
                s.settings.target(),
                s.settings.backup_dir(),
            ));
            s.publish();
        });
        if with_window {
            handle.open();
        }
    }
    if !headless() {
        rune::fast_exit(|| StatusFile::for_this_session().remove());
    }
    app.run();
    ExitCode::SUCCESS
}
