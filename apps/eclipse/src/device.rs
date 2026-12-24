use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eclipse_hid::{Bus, Error, Port, Transport};
use eclipse_protocol::{
    ColourSlot, Keymap, Layer, Macro, MacroId, PerKeyChunk, PerKeyColours, Profile, ProfileSettings,
    Recording, RepeatModes, Reply, Request, SnapTap, Timing,
};
use rune::AppHandle;

use crate::model::{Identity, Refusal, Snapshot, State};
use crate::settings::AutoTarget;

const TICK: Duration = Duration::from_millis(700);

#[derive(Debug)]
enum Command {
    Write(Write, u64),
    ReadPerKeyColours(Profile, ColourSlot),
}

#[derive(Debug)]
pub enum Write {
    Keymap(Profile, Layer, Box<Keymap>),
    Settings(Profile, Box<ProfileSettings>),
    Select(Profile),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no control writes an unchecked command")
    )]
    PerKeyColours(Profile, ColourSlot, Box<PerKeyColours>),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no control writes an unchecked command")
    )]
    Macro(MacroId, Macro),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no control writes an unchecked command")
    )]
    RepeatModes(Profile, Layer, Box<RepeatModes>),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no control writes an unchecked command")
    )]
    SnapTap(Profile, SnapTap),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no control writes an unchecked command")
    )]
    Timing(Timing),
}

impl Write {
    fn requests(&self) -> Vec<Request> {
        match self {
            Write::Keymap(profile, layer, keymap) => {
                vec![Request::WriteKeymap(*profile, *layer, keymap.clone())]
            }
            Write::Settings(_, settings) => vec![Request::WriteSettings(settings.clone())],
            Write::Select(profile) => vec![Request::SelectProfile(*profile)],
            Write::PerKeyColours(profile, slot, colours) => PerKeyChunk::ALL
                .map(|chunk| Request::WritePerKeyColours(*profile, *slot, chunk, colours.clone()))
                .to_vec(),
            Write::Macro(id, contents) => vec![Request::WriteMacro(*id, contents.clone())],
            Write::RepeatModes(profile, layer, modes) => {
                vec![Request::WriteRepeatModes(*profile, *layer, modes.clone())]
            }
            Write::SnapTap(profile, snap_tap) => vec![Request::WriteSnapTap(*profile, snap_tap.clone())],
            Write::Timing(timing) => vec![Request::WriteTiming(*timing)],
        }
    }
}

#[derive(Debug)]
pub enum Event {
    Searching,
    Unavailable(String),
    NotAllowed(String),
    Connected(Box<Snapshot>),
    Unreadable(String),
    Lost(String),
    BackupFailed(String),
    ActiveProfile(Option<Profile>),
    WriteRefused(Refusal, u64),
    NotWritten,
    KeymapStored {
        profile: Profile,
        layer: Layer,
        keymap: Keymap,
        verified: bool,
        revision: u64,
    },
    SettingsStored {
        profile: Profile,
        settings: ProfileSettings,
        verified: bool,
        revision: u64,
    },
    SettingsOvertaken {
        profile: Profile,
        settings: ProfileSettings,
        revision: u64,
    },
    PerKeyColours {
        profile: Profile,
        slot: ColourSlot,
        colours: Result<PerKeyColours, String>,
    },
}

impl Event {
    pub fn problem(&self) -> Option<String> {
        match self {
            Event::Unavailable(reason) => Some(format!("The keyboard cannot be opened: {reason}")),
            Event::NotAllowed(reason) => {
                Some(format!("Linux did not let Eclipse open the keyboard: {reason}"))
            }
            Event::Unreadable(reason) => Some(format!("Could not read the keyboard: {reason}")),
            Event::Lost(reason) => Some(format!("Lost the keyboard: {reason}")),
            Event::BackupFailed(reason) => Some(format!("Could not write a backup: {reason}")),
            Event::WriteRefused(refusal, _) => Some(refusal.notice()),
            Event::NotWritten => Some("The keyboard went away before the last change was saved".to_owned()),
            Event::KeymapStored {
                profile,
                layer,
                verified: false,
                ..
            } => Some(format!(
                "Profile {} kept a different {} keymap than the one written",
                profile.number(),
                match layer {
                    Layer::Base => "base",
                    Layer::Fn => "Fn",
                }
            )),
            Event::SettingsStored {
                profile,
                verified: false,
                ..
            } => Some(format!(
                "Profile {} kept different lighting than the one written",
                profile.number()
            )),
            Event::SettingsOvertaken { profile, .. } => Some(format!(
                "The keyboard switched to another profile first, so the lighting of profile {} is unchanged",
                profile.number()
            )),
            Event::PerKeyColours {
                profile,
                colours: Err(reason),
                ..
            } => Some(format!(
                "Could not read the per-key colours of profile {}: {reason}",
                profile.number()
            )),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Worker {
    tx: Sender<Command>,
    revision: Arc<AtomicU64>,
}

impl Worker {
    pub fn write(&self, write: Write) -> u64 {
        let revision = self.revision.fetch_add(1, Ordering::Relaxed) + 1;
        self.send(Command::Write(write, revision));
        revision
    }

    pub fn read_per_key_colours(&self, profile: Profile, slot: ColourSlot) {
        self.send(Command::ReadPerKeyColours(profile, slot));
    }

    fn send(&self, command: Command) {
        if self.tx.send(command).is_err() {
            crate::log::line("The keyboard worker has stopped");
        }
    }
}

pub fn spawn(app: AppHandle<State>, target: AutoTarget, backups: Option<PathBuf>) -> Worker {
    let report = move |event: Event| {
        if let Some(problem) = event.problem() {
            crate::log::line(&problem);
        }
        app.update(move |s, tx| {
            let connected = matches!(event, Event::Connected(_));
            s.apply(event);
            s.read_per_key_colours();
            s.publish();
            if connected {
                tx.instant();
            }
        });
    };
    start(
        move || Bus::new().map(|bus| Session::new(bus, target, backups)),
        report,
    )
}

fn start<P: Port>(
    session: impl FnOnce() -> Result<Session<P>, Error> + Send + 'static,
    mut report: impl FnMut(Event) + Send + 'static,
) -> Worker {
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("eclipse-keyboard".into())
        .spawn(move || match session() {
            Ok(session) => session.run(&rx, &mut report),
            Err(e) => report(Event::Unavailable(e.to_string())),
        });
    if let Err(e) = spawned {
        crate::log::line(&format!("Could not start the keyboard worker: {e}"));
    }
    Worker {
        tx,
        revision: Arc::default(),
    }
}

struct Session<P> {
    port: P,
    tick: Duration,
    target: AutoTarget,
    backups: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
enum Absence {
    Searching,
    Unavailable(String),
    NotAllowed(String),
    Unreadable(String),
}

struct Connection<T> {
    keyboard: T,
    identity: Identity,
    active: Option<Profile>,
}

impl<P: Port> Session<P> {
    fn new(port: P, target: AutoTarget, backups: Option<PathBuf>) -> Self {
        Session {
            port,
            tick: TICK,
            target,
            backups,
        }
    }

    fn run(mut self, rx: &Receiver<Command>, report: &mut impl FnMut(Event)) {
        let mut connection: Option<Connection<P::Transport>> = None;
        let mut shown: Option<Absence> = None;
        let mut refused_before = false;
        loop {
            let commands = match rx.recv_timeout(self.tick) {
                Ok(first) => coalesce(first, rx),
                Err(RecvTimeoutError::Timeout) => Vec::new(),
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if let Some(open) = connection.as_mut() {
                let mut commands = commands.into_iter();
                let mut unwritten = false;
                let outcome = commands
                    .try_for_each(|command| {
                        unwritten = matches!(command, Command::Write(..));
                        handle(open, command, report)?;
                        unwritten = false;
                        Ok(())
                    })
                    .and_then(|()| poll_active(open, report));
                if let Err(e) = outcome {
                    report(Event::Lost(e.to_string()));
                    if unwritten || commands.any(|c| matches!(c, Command::Write(..))) {
                        report(Event::NotWritten);
                    }
                    connection = None;
                    shown = None;
                }
                continue;
            }
            if commands.iter().any(|c| matches!(c, Command::Write(..))) {
                report(Event::NotWritten);
            }
            let absence = match self.port.open() {
                Ok(Some(keyboard)) => match self.connect(&keyboard, report) {
                    Ok((identity, active)) => {
                        connection = Some(Connection {
                            keyboard,
                            identity,
                            active,
                        });
                        continue;
                    }
                    Err(e) => Absence::Unreadable(e.to_string()),
                },
                Ok(None) => Absence::Searching,
                Err(e @ Error::NotAllowed(_)) => Absence::NotAllowed(e.to_string()),
                Err(e) => Absence::Unavailable(e.to_string()),
            };
            let refused = matches!(absence, Absence::NotAllowed(_));
            let absence = if refused && !refused_before {
                Absence::Searching
            } else {
                absence
            };
            refused_before = refused;
            if shown.as_ref() != Some(&absence) {
                report(match &absence {
                    Absence::Searching => Event::Searching,
                    Absence::Unavailable(reason) => Event::Unavailable(reason.clone()),
                    Absence::NotAllowed(reason) => Event::NotAllowed(reason.clone()),
                    Absence::Unreadable(reason) => Event::Unreadable(reason.clone()),
                });
                shown = Some(absence);
            }
        }
    }

    fn connect(
        &mut self,
        keyboard: &P::Transport,
        report: &mut impl FnMut(Event),
    ) -> Result<(Identity, Option<Profile>), Error> {
        let (mut snapshot, recording) = read_all(keyboard)?;
        let backup = match &self.backups {
            Some(dir) => write_first_backup(dir, keyboard.product_string(), &recording),
            None => Ok(()),
        };
        if let Some(target) = self.target.get()
            && snapshot.active != Some(target)
            && Refusal::of(&snapshot.identity, &Write::Select(target).requests()).is_none()
        {
            keyboard.send(&Request::SelectProfile(target))?;
            snapshot.active = keyboard.send(&Request::ReadActiveProfile)?.active_profile();
        }
        let identity = snapshot.identity.clone();
        let active = snapshot.active;
        report(Event::Connected(Box::new(snapshot)));
        if let Err(e) = backup {
            report(Event::BackupFailed(e.to_string()));
        }
        Ok((identity, active))
    }
}

fn poll_active<T: Transport>(
    connection: &mut Connection<T>,
    report: &mut impl FnMut(Event),
) -> Result<(), Error> {
    let active = connection
        .keyboard
        .send(&Request::ReadActiveProfile)?
        .active_profile();
    if active != connection.active {
        connection.active = active;
        report(Event::ActiveProfile(active));
    }
    Ok(())
}

fn handle<T: Transport>(
    connection: &mut Connection<T>,
    command: Command,
    report: &mut impl FnMut(Event),
) -> Result<(), Error> {
    match command {
        Command::Write(write, revision) => {
            let requests = write.requests();
            if let Some(refusal) = Refusal::of(&connection.identity, &requests) {
                report(Event::WriteRefused(refusal, revision));
                return Ok(());
            }
            if let Write::Settings(profile, _) = &write {
                poll_active(connection, report)?;
                if connection.active != Some(*profile) {
                    let settings = connection
                        .keyboard
                        .send(&Request::ReadSettings(*profile))?
                        .profile_settings();
                    report(Event::SettingsOvertaken {
                        profile: *profile,
                        settings,
                        revision,
                    });
                    return Ok(());
                }
            }
            let fn_layer = match &write {
                // VENDOR: the Onionite V2 acknowledges a base layer write but keeps it only once the same profile's Fn layer is written after it, as CommonKeyboardSeries.ApplyKeyBinding always does.
                Write::Keymap(profile, Layer::Base, _) => {
                    let fn_layer = connection
                        .keyboard
                        .send(&Request::ReadKeymap(*profile, Layer::Fn))?
                        .keymap();
                    Some(Request::WriteKeymap(*profile, Layer::Fn, Box::new(fn_layer)))
                }
                _ => None,
            };
            for request in requests.iter().chain(&fn_layer) {
                connection.keyboard.send(request)?;
            }
            read_back(connection, write, revision, report)
        }
        Command::ReadPerKeyColours(profile, slot) => {
            let colours = read_per_key_colours(&connection.keyboard, profile, slot);
            report(Event::PerKeyColours {
                profile,
                slot,
                colours: colours.map_err(|e| e.to_string()),
            });
            Ok(())
        }
    }
}

fn read_per_key_colours(
    keyboard: &impl Transport,
    profile: Profile,
    slot: ColourSlot,
) -> Result<PerKeyColours, Error> {
    let first = keyboard.send(&Request::ReadPerKeyColours(profile, slot, PerKeyChunk::First))?;
    let second = keyboard.send(&Request::ReadPerKeyColours(profile, slot, PerKeyChunk::Second))?;
    Ok(Reply::per_key_colours(&first, &second))
}

fn read_back<T: Transport>(
    connection: &mut Connection<T>,
    write: Write,
    revision: u64,
    report: &mut impl FnMut(Event),
) -> Result<(), Error> {
    let keyboard = &connection.keyboard;
    match write {
        Write::Keymap(profile, layer, keymap) => {
            let stored = keyboard.send(&Request::ReadKeymap(profile, layer))?.keymap();
            let verified = stored.changed_slots(&keymap).is_empty();
            report(Event::KeymapStored {
                profile,
                layer,
                keymap: stored,
                verified,
                revision,
            });
        }
        Write::Settings(profile, settings) => {
            let stored = keyboard.send(&Request::ReadSettings(profile))?.profile_settings();
            let verified = stored.lighting() == settings.lighting();
            report(Event::SettingsStored {
                profile,
                settings: stored,
                verified,
                revision,
            });
        }
        Write::Select(_) => {
            let active = keyboard.send(&Request::ReadActiveProfile)?.active_profile();
            connection.active = active;
            report(Event::ActiveProfile(active));
        }
        Write::PerKeyColours(..)
        | Write::Macro(..)
        | Write::RepeatModes(..)
        | Write::SnapTap(..)
        | Write::Timing(_) => {}
    }
    Ok(())
}

fn coalesce(first: Command, rx: &Receiver<Command>) -> Vec<Command> {
    let mut commands = vec![first];
    commands.extend(rx.try_iter());
    let mut kept: Vec<Command> = Vec::with_capacity(commands.len());
    for command in commands.into_iter().rev() {
        let superseded = kept
            .iter()
            .rev()
            .take_while(|later| !depends_on(later, &command))
            .any(|later| same_target(later, &command));
        if !superseded {
            kept.push(command);
        }
    }
    kept.reverse();
    kept
}

fn depends_on(later: &Command, earlier: &Command) -> bool {
    matches!(
        (later, earlier),
        (
            Command::Write(Write::Settings(..), _),
            Command::Write(Write::Select(_), _)
        ) | (
            Command::Write(Write::Select(_), _),
            Command::Write(Write::Settings(..), _)
        )
    )
}

fn same_target(a: &Command, b: &Command) -> bool {
    match (a, b) {
        (Command::Write(Write::Keymap(p1, l1, _), _), Command::Write(Write::Keymap(p2, l2, _), _)) => {
            p1 == p2 && l1 == l2
        }
        (Command::Write(Write::Settings(p1, _), _), Command::Write(Write::Settings(p2, _), _)) => p1 == p2,
        (Command::Write(Write::Select(_), _), Command::Write(Write::Select(_), _)) => true,
        _ => false,
    }
}

fn read_all(keyboard: &impl Transport) -> Result<(Snapshot, Recording), Error> {
    let mut recording = Recording::default();
    for (name, request) in Recording::reads() {
        recording.push(name, keyboard.send(&request)?);
    }
    let identity = Identity::of(keyboard.model(), keyboard.product_string());
    let snapshot = Snapshot::from_recording(identity, &recording).ok_or(Error::NotConnected)?;
    Ok((snapshot, recording))
}

fn write_first_backup(dir: &Path, hardware_name: &str, recording: &Recording) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let slug: String = hardware_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let prefix = format!("eclipse-{slug}.");
    for entry in std::fs::read_dir(dir)? {
        if entry?.file_name().to_string_lossy().starts_with(&prefix) {
            return Ok(());
        }
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let partial = dir.join(format!("partial-{slug}"));
    std::fs::write(&partial, recording.to_text())?;
    std::fs::rename(&partial, dir.join(format!("{prefix}{stamp}.replies")))
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Receiver;

    use eclipse_hid::sim::SimulatedPort;
    use eclipse_protocol::{
        Action, Effect, Lighting, MODELS, MacroEvent, MacroKey, Model, RepeatMode, Rgb, SLOTS, Simulator,
        SnapTapPair, key_by_id, usage_by_id,
    };

    use super::*;
    use crate::model::{PerKey, Tab};
    use crate::settings::{Role, Settings};

    const WAIT: Duration = Duration::from_secs(5);

    fn fixture() -> Recording {
        Recording::parse(crate::FIXTURE).unwrap_or_else(|e| panic!("fixture: {e}"))
    }

    fn fixture_snapshot() -> Snapshot {
        crate::fixture_snapshot(crate::FIXTURE_MODEL)
            .unwrap_or_else(|| panic!("the fixture holds every read"))
    }

    fn model(hardware_name: &str) -> &'static Model {
        MODELS
            .iter()
            .find(|m| m.hardware_name == hardware_name)
            .unwrap_or_else(|| panic!("{hardware_name} is a known model"))
    }

    fn profile(n: u8) -> Profile {
        Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
    }

    fn slot(id: &str) -> usize {
        key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
    }

    struct Rig {
        port: SimulatedPort,
        worker: Worker,
        events: Receiver<Event>,
    }

    impl Rig {
        fn start(target: AutoTarget, backups: Option<PathBuf>) -> Rig {
            Rig::start_as(crate::FIXTURE_MODEL, target, backups)
        }

        fn start_as(hardware_name: &str, target: AutoTarget, backups: Option<PathBuf>) -> Rig {
            let simulator = Simulator::from_recording(&fixture())
                .unwrap_or_else(|| panic!("the fixture holds every read"));
            let port = SimulatedPort::plugged_in(simulator, model(hardware_name));
            let (tx, events) = mpsc::channel();
            let session_port = port.clone();
            let worker = start(
                move || {
                    Ok(Session {
                        tick: Duration::from_millis(1),
                        ..Session::new(session_port, target, backups)
                    })
                },
                move |event| {
                    tx.send(event).ok();
                },
            );
            Rig { port, worker, events }
        }

        fn connected() -> Rig {
            let rig = Rig::start(AutoTarget::default(), None);
            rig.connection();
            rig
        }

        fn next(&self) -> Event {
            self.events
                .recv_timeout(WAIT)
                .unwrap_or_else(|e| panic!("no event from the worker: {e}"))
        }

        fn connection(&self) -> Snapshot {
            match self.next() {
                Event::Connected(snapshot) => *snapshot,
                other => panic!("expected Connected, got {other:?}"),
            }
        }

        fn quiet_for(&self, time: Duration) -> Vec<Event> {
            let mut events = Vec::new();
            while let Ok(event) = self.events.recv_timeout(time) {
                events.push(event);
            }
            events
        }
    }

    fn remapped(n: u8, layer: Layer, id: &str, action: Action) -> Keymap {
        let mut keymap = fixture_snapshot().profile(profile(n)).keymap(layer).clone();
        assert!(keymap.set(slot(id), action));
        keymap
    }

    #[test]
    fn connecting_reports_what_the_keyboard_stores() {
        let rig = Rig::start(AutoTarget::default(), None);
        assert_eq!(rig.connection(), fixture_snapshot());
    }

    #[test]
    fn auto_switch_selects_the_profile_of_this_computer_on_connect() {
        let mut settings = Settings::memory();
        settings.set_auto_switch(true);
        settings.set_role(profile(3), Some(Role::of_this_computer()));
        let target = settings.target().get();
        assert!(target.is_some());
        assert_ne!(target, fixture_snapshot().active);
        let rig = Rig::start(settings.target(), None);
        assert_eq!(rig.connection().active, target);
    }

    #[test]
    fn a_written_keymap_is_read_back_and_verified() {
        let rig = Rig::connected();
        let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(0xe3));
        rig.worker
            .write(Write::Keymap(profile(1), Layer::Base, Box::new(keymap.clone())));
        match rig.next() {
            Event::KeymapStored {
                profile: p,
                layer: Layer::Base,
                keymap: stored,
                verified: true,
                ..
            } if p == profile(1) => assert_eq!(stored, keymap),
            other => panic!("expected a verified keymap, got {other:?}"),
        }
    }

    #[test]
    fn a_keymap_write_the_keyboard_ignores_is_reported_unverified() {
        let rig = Rig::connected();
        rig.port.ignore_next_write();
        let keymap = remapped(2, Layer::Fn, "KeyQ", Action::Key(0x04));
        rig.worker
            .write(Write::Keymap(profile(2), Layer::Fn, Box::new(keymap)));
        match rig.next() {
            Event::KeymapStored {
                keymap: stored,
                verified: false,
                ..
            } => assert_eq!(&stored, fixture_snapshot().profile(profile(2)).keymap(Layer::Fn)),
            other => panic!("expected an unverified keymap, got {other:?}"),
        }
    }

    fn stored_settings(rig: &Rig, n: u8) -> ProfileSettings {
        simulated(rig)
            .send(&Request::ReadSettings(profile(n)))
            .unwrap_or_else(|e| panic!("read: {e}"))
            .profile_settings()
    }

    fn solid(n: u8) -> (ProfileSettings, Lighting) {
        let settings = fixture_snapshot().profile(profile(n)).settings.clone();
        let solid = Lighting {
            effect: Effect::SOLID,
            rainbow: false,
            color: Rgb::new(10, 20, 30),
            direction: None,
            ..settings.lighting()
        };
        (settings.with_lighting(&solid, 5), solid)
    }

    #[test]
    fn written_lighting_is_read_back_and_verified() {
        let rig = Rig::connected();
        rig.worker.write(Write::Select(profile(3)));
        assert!(matches!(rig.next(), Event::ActiveProfile(Some(p)) if p == profile(3)));
        let (settings, solid) = solid(3);
        rig.worker.write(Write::Settings(profile(3), Box::new(settings)));
        match rig.next() {
            Event::SettingsStored {
                profile: p,
                settings,
                verified: true,
                ..
            } if p == profile(3) => assert_eq!(settings.lighting(), solid),
            other => panic!("expected verified lighting, got {other:?}"),
        }
    }

    #[test]
    fn a_lighting_write_the_keyboard_ignores_is_reported_unverified() {
        let rig = Rig::connected();
        rig.worker.write(Write::Select(profile(1)));
        assert!(matches!(rig.next(), Event::ActiveProfile(Some(p)) if p == profile(1)));
        rig.port.ignore_next_write();
        let (settings, _) = solid(1);
        rig.worker.write(Write::Settings(profile(1), Box::new(settings)));
        match rig.next() {
            Event::SettingsStored {
                settings,
                verified: false,
                ..
            } => assert_eq!(settings, fixture_snapshot().profile(profile(1)).settings),
            other => panic!("expected unverified lighting, got {other:?}"),
        }
    }

    #[test]
    fn lighting_for_a_profile_the_keyboard_just_left_changes_no_profile() {
        let simulator =
            Simulator::from_recording(&fixture()).unwrap_or_else(|| panic!("the fixture holds every read"));
        let mut port = SimulatedPort::plugged_in(simulator, model(crate::FIXTURE_MODEL));
        let keyboard = match port.open() {
            Ok(Some(keyboard)) => keyboard,
            _ => panic!("the simulated keyboard opens"),
        };
        let mut connection = Connection {
            identity: fixture_snapshot().identity,
            active: Some(profile(2)),
            keyboard,
        };
        port.freeze().select(profile(3));
        let mut s = State::new(Settings::memory());
        s.apply(Event::Connected(Box::new(fixture_snapshot())));
        let (settings, _) = solid(2);
        let write = Command::Write(Write::Settings(profile(2), Box::new(settings)), 1);
        assert!(handle(&mut connection, write, &mut |event| s.apply(event)).is_ok());
        for n in 1..=3 {
            let stored = connection
                .keyboard
                .send(&Request::ReadSettings(profile(n)))
                .unwrap_or_else(|e| panic!("{e}"))
                .profile_settings();
            assert_eq!(stored, fixture_snapshot().profile(profile(n)).settings);
        }
        assert_eq!(s.active(), Some(profile(3)));
        assert_eq!(s.editing, profile(3));
        assert_eq!(
            s.snapshot.as_ref().map(|snapshot| &snapshot.profiles),
            Some(&fixture_snapshot().profiles)
        );
        assert!(matches!(s.saving, crate::model::Saving::Failed(_)));
    }

    #[test]
    fn lighting_queued_between_two_selections_reaches_the_profile_it_was_meant_for() {
        let rig = Rig::connected();
        let (settings, solid) = solid(1);
        {
            let _frozen = rig.port.freeze();
            thread::sleep(Duration::from_millis(50));
            rig.worker.write(Write::Select(profile(1)));
            rig.worker.write(Write::Settings(profile(1), Box::new(settings)));
            rig.worker.write(Write::Select(profile(3)));
        }
        rig.quiet_for(Duration::from_millis(200));
        assert_eq!(stored_settings(&rig, 1).lighting(), solid);
        assert_eq!(
            stored_settings(&rig, 3),
            fixture_snapshot().profile(profile(3)).settings
        );
        let active = simulated(&rig)
            .send(&Request::ReadActiveProfile)
            .unwrap_or_else(|e| panic!("read: {e}"))
            .active_profile();
        assert_eq!(active, Some(profile(3)));
    }

    #[test]
    fn writes_to_one_keymap_queued_together_store_only_the_last() {
        let rig = Rig::connected();
        let last = remapped(1, Layer::Base, "AltLeft", Action::Key(0x06));
        {
            let _frozen = rig.port.freeze();
            thread::sleep(Duration::from_millis(50));
            for usage in [0x04, 0x05] {
                let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(usage));
                rig.worker
                    .write(Write::Keymap(profile(1), Layer::Base, Box::new(keymap)));
            }
            rig.worker
                .write(Write::Keymap(profile(1), Layer::Base, Box::new(last.clone())));
        }
        let stored: Vec<Keymap> = rig
            .quiet_for(Duration::from_millis(200))
            .into_iter()
            .filter_map(|event| match event {
                Event::KeymapStored { keymap, .. } => Some(keymap),
                _ => None,
            })
            .collect();
        assert_eq!(stored, vec![last]);
    }

    #[test]
    fn selecting_a_profile_reports_it_active() {
        let rig = Rig::connected();
        rig.worker.write(Write::Select(profile(1)));
        assert!(matches!(rig.next(), Event::ActiveProfile(Some(p)) if p == profile(1)));
    }

    const UNCHECKED: &str = "ALU87A Onionite V2 Stealth";

    fn stored_keymap(rig: &Rig, n: u8, layer: Layer) -> Keymap {
        let keyboard = rig
            .port
            .clone()
            .open()
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("the keyboard is plugged in"));
        keyboard
            .send(&Request::ReadKeymap(profile(n), layer))
            .unwrap_or_else(|e| panic!("read: {e}"))
            .keymap()
    }

    #[test]
    fn an_unchecked_model_is_read_but_its_writes_are_refused() {
        let rig = Rig::start_as(UNCHECKED, AutoTarget::default(), None);
        let snapshot = rig.connection();
        assert_eq!(snapshot.identity, Identity::Known(model(UNCHECKED)));
        assert_eq!(snapshot.profiles, fixture_snapshot().profiles);
        let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(0xe3));
        rig.worker
            .write(Write::Keymap(profile(1), Layer::Base, Box::new(keymap)));
        match rig.next() {
            Event::WriteRefused(refusal, _) => assert_eq!(
                Event::WriteRefused(refusal, 0).problem().as_deref(),
                Some("Eclipse has not been tested with Onionite V2 Stealth yet, so it only reads it.")
            ),
            other => panic!("expected a refused write, got {other:?}"),
        }
        rig.worker.write(Write::Select(profile(1)));
        assert!(matches!(rig.next(), Event::WriteRefused(..)));
        assert_eq!(
            &stored_keymap(&rig, 1, Layer::Base),
            fixture_snapshot().profile(profile(1)).keymap(Layer::Base)
        );
        assert!(rig.quiet_for(Duration::from_millis(50)).is_empty());
    }

    fn simulated(rig: &Rig) -> <SimulatedPort as Port>::Transport {
        rig.port
            .clone()
            .open()
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("the keyboard is plugged in"))
    }

    fn stored_colours(rig: &Rig, n: u8, colour: ColourSlot) -> PerKeyColours {
        let keyboard = simulated(rig);
        let [first, second] = PerKeyChunk::ALL.map(|chunk| {
            keyboard
                .send(&Request::ReadPerKeyColours(profile(n), colour, chunk))
                .unwrap_or_else(|e| panic!("read: {e}"))
        });
        Reply::per_key_colours(&first, &second)
    }

    fn first_colour_slot() -> ColourSlot {
        ColourSlot::ALL[0]
    }

    fn space_in_red() -> PerKeyColours {
        let mut colours = PerKeyColours::default();
        assert!(colours.set(slot("Space"), Rgb::new(255, 0, 0)));
        colours
    }

    #[test]
    fn an_unchecked_command_is_refused_on_a_checked_model() {
        let rig = Rig::connected();
        rig.worker.write(Write::PerKeyColours(
            profile(1),
            first_colour_slot(),
            Box::new(space_in_red()),
        ));
        match rig.next() {
            Event::WriteRefused(refusal, _) => assert_eq!(refusal, Refusal::UncheckedCommand(0x0a)),
            other => panic!("expected a refused write, got {other:?}"),
        }
        assert_eq!(
            stored_colours(&rig, 1, first_colour_slot()),
            PerKeyColours::default()
        );

        let keyboard = simulated(&rig);
        for chunk in PerKeyChunk::ALL {
            let write =
                Request::WritePerKeyColours(profile(1), first_colour_slot(), chunk, Box::new(space_in_red()));
            keyboard.send(&write).unwrap_or_else(|e| panic!("write: {e}"));
        }
        assert_eq!(stored_colours(&rig, 1, first_colour_slot()), space_in_red());
    }

    fn per_key_profile(n: u8, colour: ColourSlot) -> Snapshot {
        let mut snapshot = fixture_snapshot();
        let settings = snapshot.profile(profile(n)).settings.with_per_key(colour);
        snapshot.profile_mut(profile(n)).settings = settings;
        snapshot
    }

    #[test]
    fn per_key_colours_shown_on_the_lighting_tab_are_read_once_and_reach_the_state() {
        let rig = Rig::connected();
        let colour = ColourSlot::ALL[2];
        let keyboard = simulated(&rig);
        for chunk in PerKeyChunk::ALL {
            let write = Request::WritePerKeyColours(profile(2), colour, chunk, Box::new(space_in_red()));
            keyboard.send(&write).unwrap_or_else(|e| panic!("write: {e}"));
        }
        let mut s = State::new(Settings::memory());
        s.worker = Some(rig.worker.clone());
        s.apply(Event::Connected(Box::new(per_key_profile(2, colour))));
        s.editing = profile(2);
        s.read_per_key_colours();
        assert!(s.per_key.is_empty(), "the Keys tab shows no colours");

        s.tab = Tab::Lighting;
        s.read_per_key_colours();
        s.read_per_key_colours();
        assert_eq!(s.per_key.get(&(profile(2), colour)), Some(&PerKey::Reading));
        let event = rig.next();
        assert!(rig.quiet_for(Duration::from_millis(50)).is_empty());
        s.apply(event);

        assert_eq!(
            s.per_key.get(&(profile(2), colour)),
            Some(&PerKey::Read(Box::new(space_in_red())))
        );
    }

    #[test]
    fn an_unchecked_model_still_reads_per_key_colours() {
        let rig = Rig::start_as(UNCHECKED, AutoTarget::default(), None);
        rig.connection();
        rig.worker.read_per_key_colours(profile(1), first_colour_slot());
        match rig.next() {
            Event::PerKeyColours {
                colours: Ok(colours), ..
            } => assert_eq!(colours, PerKeyColours::default()),
            other => panic!("expected per-key colours, got {other:?}"),
        }
    }

    #[test]
    fn every_unchecked_write_is_refused_and_leaves_the_keyboard_as_it_was() {
        let rig = Rig::connected();
        let keyboard = simulated(&rig);
        let id = MacroId::new(1).unwrap_or_else(|| panic!("macro 1"));
        let reads = [
            Request::ReadMacro(id),
            Request::ReadRepeatModes(profile(1), Layer::Base),
            Request::ReadSnapTap(profile(1)),
            Request::ReadTiming,
        ];
        let before: Vec<Reply> = reads
            .iter()
            .map(|read| keyboard.send(read).unwrap_or_else(|e| panic!("read: {e}")))
            .collect();
        let key = |id: &str| *usage_by_id(id).unwrap_or_else(|| panic!("usage {id}"));
        let press = MacroEvent {
            key: MacroKey::Key(key("KeyA")),
            pressed: true,
            delay_ms: 0,
        };
        let pair = SnapTapPair {
            kind: 1,
            first: key("KeyA"),
            second: key("KeyD"),
        };
        let writes = [
            (
                Write::Macro(id, Macro::new(vec![press]).unwrap_or_else(|e| panic!("{e}"))),
                0x05,
            ),
            (
                Write::RepeatModes(
                    profile(1),
                    Layer::Base,
                    Box::new(RepeatModes::new([RepeatMode::WhileHeld; SLOTS])),
                ),
                0x04,
            ),
            (
                Write::SnapTap(
                    profile(1),
                    SnapTap::new(true, vec![pair]).unwrap_or_else(|e| panic!("{e}")),
                ),
                0x09,
            ),
            (
                Write::Timing(Timing {
                    sleep_minutes: 30,
                    debounce_ms: 9,
                }),
                0x0b,
            ),
        ];
        for (write, command) in writes {
            rig.worker.write(write);
            match rig.next() {
                Event::WriteRefused(refusal, _) => assert_eq!(refusal, Refusal::UncheckedCommand(command)),
                other => panic!("expected a refused write, got {other:?}"),
            }
        }
        let after: Vec<Reply> = reads
            .iter()
            .map(|read| keyboard.send(read).unwrap_or_else(|e| panic!("read: {e}")))
            .collect();
        assert_eq!(after, before);
    }

    #[test]
    fn auto_switch_leaves_an_unchecked_model_on_its_profile() {
        let mut settings = Settings::memory();
        settings.set_auto_switch(true);
        settings.set_role(profile(3), Some(Role::of_this_computer()));
        assert_ne!(settings.target().get(), fixture_snapshot().active);
        let rig = Rig::start_as(UNCHECKED, settings.target(), None);
        assert_eq!(rig.connection().active, fixture_snapshot().active);
    }

    #[test]
    fn a_profile_changed_on_the_keyboard_is_noticed() {
        let rig = Rig::connected();
        let mut other_program = rig.port.clone();
        let keyboard = other_program
            .open()
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("the keyboard is plugged in"));
        keyboard
            .send(&Request::SelectProfile(profile(1)))
            .unwrap_or_else(|e| panic!("select: {e}"));
        assert!(matches!(rig.next(), Event::ActiveProfile(Some(p)) if p == profile(1)));
    }

    #[test]
    fn a_keyboard_this_account_may_not_open_is_reported_once_and_opens_when_allowed() {
        let rig = Rig::connected();
        rig.port.unplug();
        assert!(matches!(rig.next(), Event::Lost(_)));
        assert!(matches!(rig.next(), Event::Searching));
        rig.port.forbid(true);
        rig.port.plug_in();
        match rig.next() {
            Event::NotAllowed(reason) => assert_eq!(reason, "/dev/hidraw0: permission denied"),
            other => panic!("expected NotAllowed, got {other:?}"),
        }
        assert!(rig.quiet_for(Duration::from_millis(50)).is_empty());
        rig.port.forbid(false);
        assert_eq!(rig.connection(), fixture_snapshot());
    }

    #[test]
    fn an_unplugged_keyboard_is_lost_then_searched_for_then_found_again() {
        let rig = Rig::connected();
        rig.port.unplug();
        assert!(matches!(rig.next(), Event::Lost(_)));
        assert!(matches!(rig.next(), Event::Searching));
        rig.port.plug_in();
        assert_eq!(rig.connection(), fixture_snapshot());
    }

    fn backups(dir: &Path) -> Vec<Vec<String>> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .flatten()
            .map(|entry| sorted_lines(&std::fs::read_to_string(entry.path()).unwrap_or_default()))
            .collect()
    }

    fn sorted_lines(text: &str) -> Vec<String> {
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        lines.sort();
        lines
    }

    #[test]
    fn a_backup_that_cannot_be_written_is_reported_after_connecting() {
        let file = std::env::temp_dir().join(format!("eclipse-not-a-folder-{}", std::process::id()));
        std::fs::write(&file, "").ok();
        let rig = Rig::start(AutoTarget::default(), Some(file.join("backups")));
        rig.connection();
        let event = rig.next();
        std::fs::remove_file(&file).ok();
        assert!(matches!(event, Event::BackupFailed(_)), "{event:?}");
    }

    #[test]
    fn a_keyboard_is_backed_up_once_and_each_model_has_its_own() {
        let dir = std::env::temp_dir().join(format!("eclipse-backup-test-{}", std::process::id()));
        for _ in 0..2 {
            let rig = Rig::start(AutoTarget::default(), Some(dir.clone()));
            rig.connection();
            rig.port.unplug();
            assert!(matches!(rig.next(), Event::Lost(_)));
            assert!(matches!(rig.next(), Event::Searching));
            rig.port.plug_in();
            rig.connection();
        }
        let first = backups(&dir);
        Rig::start_as(UNCHECKED, AutoTarget::default(), Some(dir.clone())).connection();
        let both = backups(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(first, vec![sorted_lines(crate::FIXTURE)]);
        assert_eq!(both.len(), 2);
    }

    #[test]
    fn a_backup_cut_off_halfway_is_written_again() {
        let dir = std::env::temp_dir().join(format!("eclipse-partial-backup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let recording = fixture();
        std::fs::write(dir.join("partial-board"), "half").unwrap_or_else(|e| panic!("{e}"));
        write_first_backup(&dir, "BOARD", &recording).unwrap_or_else(|e| panic!("{e}"));
        let found = backups(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(found, vec![sorted_lines(&recording.to_text())]);
    }

    #[test]
    fn a_change_cut_off_by_unplugging_is_reported() {
        let rig = Rig::connected();
        {
            let frozen = rig.port.freeze();
            thread::sleep(Duration::from_millis(50));
            let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(0x04));
            rig.worker
                .write(Write::Keymap(profile(1), Layer::Base, Box::new(keymap)));
            frozen.unplug();
        }
        let events = rig.quiet_for(Duration::from_millis(100));
        assert!(
            events.iter().any(|event| matches!(event, Event::NotWritten)),
            "{events:?}"
        );
    }
}
