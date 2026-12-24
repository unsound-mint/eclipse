use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use eclipse_protocol::{
    Action, ColourSlot, Effect, Keymap, Layer, Layout, Lighting, Model, PerKeyColours, Profile,
    ProfileSettings, Recording, Request, Timing, factory_keymap,
};
use rune::{AppHandle, LocalTime, TextEdit, Tray};

use crate::access::Access;
use crate::command::Change;
use crate::device::{Event, Worker, Write};
use crate::login::Login;
use crate::presets;
use crate::settings::{Role, Settings};
use crate::status::StatusFile;
use crate::tester::Tester;
use crate::updater::{Update, Updater};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Searching,
    Connected,
    Failed(String),
    NotAllowed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    pub at: LocalTime,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reveal {
    Hints,
    Details,
    Copied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identity {
    Known(&'static Model),
    Unknown(String),
}

impl Identity {
    pub fn of(model: Option<&'static Model>, product_string: &str) -> Identity {
        model.map_or_else(|| Identity::Unknown(product_string.to_owned()), Identity::Known)
    }

    pub fn name(&self) -> &str {
        match self {
            Identity::Known(model) => model.display_name,
            Identity::Unknown(product_string) => product_string,
        }
    }

    pub fn writable(&self) -> bool {
        matches!(self, Identity::Known(model) if model.checked)
    }

    pub fn layout(&self) -> Option<Layout> {
        match self {
            Identity::Known(model) => Some(model.layout),
            Identity::Unknown(_) => None,
        }
    }

    pub fn read_only_notice(&self) -> String {
        format!(
            "Eclipse has not been tested with {} yet, so it only reads it.",
            self.name()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    UncheckedModel(Identity),
    UncheckedCommand(u8),
}

impl Refusal {
    pub fn of(identity: &Identity, writes: &[Request]) -> Option<Refusal> {
        if !identity.writable() {
            return Some(Refusal::UncheckedModel(identity.clone()));
        }
        writes
            .iter()
            .find(|write| !write.checked())
            .map(|write| Refusal::UncheckedCommand(write.command()))
    }

    pub fn notice(&self) -> String {
        match self {
            Refusal::UncheckedModel(identity) => identity.read_only_notice(),
            Refusal::UncheckedCommand(command) => {
                format!("No keyboard has confirmed command {command:#04x} yet, so Eclipse does not send it.")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileState {
    pub base: Keymap,
    pub fn_layer: Keymap,
    pub settings: ProfileSettings,
}

impl ProfileState {
    pub fn keymap(&self, layer: Layer) -> &Keymap {
        match layer {
            Layer::Base => &self.base,
            Layer::Fn => &self.fn_layer,
        }
    }

    pub fn keymap_mut(&mut self, layer: Layer) -> &mut Keymap {
        match layer {
            Layer::Base => &mut self.base,
            Layer::Fn => &mut self.fn_layer,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub identity: Identity,
    pub firmware: u16,
    pub timing: Timing,
    pub active: Option<Profile>,
    pub profiles: [ProfileState; 3],
}

impl Snapshot {
    pub fn from_recording(identity: Identity, recording: &Recording) -> Option<Snapshot> {
        let read = |request: Request| recording.reply(&request);
        let profiles = Profile::ALL.map(|profile| {
            Some(ProfileState {
                base: read(Request::ReadKeymap(profile, Layer::Base))?.keymap(),
                fn_layer: read(Request::ReadKeymap(profile, Layer::Fn))?.keymap(),
                settings: read(Request::ReadSettings(profile))?.profile_settings(),
            })
        });
        let [Some(p1), Some(p2), Some(p3)] = profiles else {
            return None;
        };
        Some(Snapshot {
            identity,
            firmware: read(Request::ReadVersion)?.version().firmware,
            timing: read(Request::ReadTiming)?.timing(),
            active: read(Request::ReadActiveProfile)?.active_profile(),
            profiles: [p1, p2, p3],
        })
    }

    pub fn profile(&self, profile: Profile) -> &ProfileState {
        &self.profiles[profile.index()]
    }

    pub fn profile_mut(&mut self, profile: Profile) -> &mut ProfileState {
        &mut self.profiles[profile.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Keys,
    Lighting,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dialog {
    Profile { profile: Profile, name: Box<TextEdit> },
    ProfileMenu,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Letters,
    Modifiers,
    Navigation,
    Function,
    Media,
    Mouse,
    Special,
}

impl Group {
    pub const ALL: [Group; 7] = [
        Group::Modifiers,
        Group::Letters,
        Group::Navigation,
        Group::Function,
        Group::Media,
        Group::Mouse,
        Group::Special,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Group::Letters => "Letters & symbols",
            Group::Modifiers => "Modifiers",
            Group::Navigation => "Navigation",
            Group::Function => "F-keys",
            Group::Media => "Media",
            Group::Mouse => "Mouse",
            Group::Special => "Special",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PerKey {
    Reading,
    Read(Box<PerKeyColours>),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saving {
    Idle,
    Writing,
    Saved,
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Record {
    Keymap(Profile, bool),
    Settings(Profile),
}

impl Record {
    fn keymap(profile: Profile, layer: Layer) -> Record {
        Record::Keymap(profile, layer == Layer::Fn)
    }
}

#[derive(Debug, Default)]
pub struct Writes {
    newest: BTreeMap<Record, u64>,
    failed: BTreeMap<Record, String>,
    interrupted: Option<String>,
}

impl Writes {
    fn sent(&mut self, record: Record, revision: u64) {
        self.newest.insert(record, revision);
    }

    fn overtaken(&self, record: Record, revision: u64) -> bool {
        self.newest.get(&record).is_some_and(|newest| *newest > revision)
    }

    fn answered(&mut self, record: Record, problem: Option<String>) {
        self.newest.remove(&record);
        match problem {
            Some(problem) => self.failed.insert(record, problem),
            None => self.failed.remove(&record),
        };
    }

    fn reconnected(&mut self) -> Saving {
        self.newest.clear();
        self.failed.clear();
        self.interrupted.take().map_or(Saving::Idle, Saving::Failed)
    }

    fn saving(&self) -> Saving {
        match self.failed.values().next() {
            Some(problem) => Saving::Failed(problem.clone()),
            None if self.newest.is_empty() => Saving::Saved,
            None => Saving::Writing,
        }
    }
}

pub struct State {
    pub link: Link,
    pub snapshot: Option<Snapshot>,
    pub lost: Option<Lost>,
    pub reveal: Option<Reveal>,
    pub tab: Tab,
    pub dialog: Option<Dialog>,
    pub editing: Profile,
    pub layer: Layer,
    pub selected: Option<usize>,
    pub group: Group,
    pub saving: Saving,
    pub writes: Writes,
    pub notice: Option<String>,
    pub per_key: BTreeMap<(Profile, ColourSlot), PerKey>,
    pub tester: Tester,
    pub live_test: bool,
    pub search: TextEdit,
    pub settings: Settings,
    pub worker: Option<Worker>,
    pub app: Option<AppHandle<State>>,
    pub tray: Arc<Mutex<Option<Tray>>>,
    pub updater: Updater,
    pub status: StatusFile,
    pub waiting: Option<Change>,
    pub selecting: Option<Profile>,
    pub designs: BTreeMap<Profile, ColourSlot>,
    pub login: Login,
    pub access: Access,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("link", &self.link)
            .field("tab", &self.tab)
            .field("dialog", &self.dialog)
            .field("editing", &self.editing)
            .field("layer", &self.layer)
            .field("selected", &self.selected)
            .field("live_test", &self.live_test)
            .finish_non_exhaustive()
    }
}

pub const FIRST_PROFILE: Profile = Profile::ALL[0];

impl State {
    pub fn new(settings: Settings) -> Self {
        State {
            link: Link::Searching,
            snapshot: None,
            lost: None,
            reveal: None,
            tab: Tab::Keys,
            dialog: None,
            editing: FIRST_PROFILE,
            layer: Layer::Base,
            selected: None,
            group: Group::Modifiers,
            saving: Saving::Idle,
            writes: Writes::default(),
            notice: None,
            per_key: BTreeMap::new(),
            tester: Tester::default(),
            live_test: false,
            search: TextEdit::new(""),
            settings,
            worker: None,
            app: None,
            tray: Arc::new(Mutex::new(None)),
            updater: Updater::showing(Update::Off),
            status: StatusFile::default(),
            waiting: None,
            selecting: None,
            designs: BTreeMap::new(),
            login: Login::default(),
            access: Access::default(),
        }
    }

    pub fn publish(&mut self) {
        crate::tray::refresh(self);
        let status = crate::status::describe(self);
        self.status.show(status);
    }

    pub fn obey(&mut self, change: Change) {
        if self.writable() {
            change.apply(self);
        } else if self.snapshot.is_some() {
            crate::log::line("Ignored a command: Eclipse does not change this keyboard");
        } else {
            self.waiting.get_or_insert_default().take_over(change);
        }
    }

    pub fn profile_to_light(&self) -> Option<Profile> {
        self.selecting.or_else(|| self.active())
    }

    pub fn keymap(&self) -> Option<&Keymap> {
        self.snapshot
            .as_ref()
            .map(|s| s.profile(self.editing).keymap(self.layer))
    }

    pub fn role_shown(&self) -> Role {
        self.settings
            .role(self.editing)
            .unwrap_or_else(Role::of_this_computer)
    }

    pub fn action(&self, slot: usize) -> Option<Action> {
        self.keymap().and_then(|k| k.action(slot))
    }

    pub fn factory_action(&self, slot: usize) -> Option<Action> {
        self.keymap()
            .and_then(|k| factory_keymap(self.layer, k).action(slot))
    }

    pub fn is_changed(&self, slot: usize) -> bool {
        self.action(slot) != self.factory_action(slot)
    }

    pub fn writable(&self) -> bool {
        self.snapshot.as_ref().is_some_and(|s| s.identity.writable())
    }

    pub fn assign(&mut self, slot: usize, action: Action) {
        if !self.writable() {
            return;
        }
        let (editing, layer) = (self.editing, self.layer);
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        let keymap = snapshot.profile_mut(editing).keymap_mut(layer);
        if keymap.action(slot) == Some(action) || !keymap.set(slot, action) {
            return;
        }
        let keymap = keymap.clone();
        self.write_keymap(editing, layer, keymap);
    }

    pub fn replace_keymap(&mut self, profile: Profile, layer: Layer, keymap: Keymap) {
        if !self.writable() {
            return;
        }
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        *snapshot.profile_mut(profile).keymap_mut(layer) = keymap.clone();
        self.write_keymap(profile, layer, keymap);
    }

    fn write_keymap(&mut self, profile: Profile, layer: Layer, keymap: Keymap) {
        if let Some(worker) = &self.worker {
            let revision = worker.write(Write::Keymap(profile, layer, Box::new(keymap)));
            self.writes.sent(Record::keymap(profile, layer), revision);
            self.saving = self.writes.saving();
        }
    }

    pub fn change_lighting(&mut self, f: impl Fn(&mut Lighting)) {
        let Some(snapshot) = &self.snapshot else { return };
        let settings = snapshot.profile(self.editing).settings.clone();
        let debounce = snapshot.timing.debounce_ms;
        let mut lighting = settings.lighting();
        if let Some(design) = settings.colour_slot() {
            self.designs.insert(self.editing, design);
        }
        f(&mut lighting);
        let directions = lighting.effect.directions();
        if lighting.direction.is_none_or(|d| !directions.contains(&d)) {
            lighting.direction = directions.first().copied();
        }
        let changed = settings.with_lighting(&lighting, debounce);
        let changed = match self.designs.get(&self.editing) {
            Some(design) if lighting.effect == Effect::PER_KEY => changed.with_per_key(*design),
            _ => changed,
        };
        self.write_settings(self.editing, changed);
    }

    pub fn write_settings(&mut self, profile: Profile, settings: ProfileSettings) {
        if !self.writable() {
            return;
        }
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        snapshot.profile_mut(profile).settings = settings.clone();
        if let Some(worker) = &self.worker {
            let revision = worker.write(Write::Settings(profile, Box::new(settings)));
            self.writes.sent(Record::Settings(profile), revision);
            self.saving = self.writes.saving();
        }
    }

    pub fn select_profile(&mut self, profile: Profile) {
        if !self.writable() {
            return;
        }
        if let Some(worker) = &self.worker {
            worker.write(Write::Select(profile));
            self.selecting = Some(profile);
        }
    }

    pub fn in_use(&self, profile: Profile) -> bool {
        let named = self.settings.role(profile).is_some() || self.settings.name(profile).is_some();
        named
            || self.snapshot.as_ref().is_some_and(|snapshot| {
                let state = snapshot.profile(profile);
                snapshot.active == Some(profile)
                    || Layer::ALL
                        .into_iter()
                        .any(|layer| presets::changed_keys(state.keymap(layer), layer) > 0)
            })
    }

    pub fn profiles_in_use(&self) -> Vec<Profile> {
        Profile::ALL.into_iter().filter(|p| self.in_use(*p)).collect()
    }

    pub fn free_profile(&self) -> Option<Profile> {
        Profile::ALL.into_iter().find(|p| !self.in_use(*p))
    }

    pub fn use_profile(&mut self, profile: Profile) {
        self.editing = profile;
        self.select_profile(profile);
    }

    pub fn new_profile(&mut self) {
        if !self.writable() {
            return;
        }
        let Some(profile) = self.free_profile() else {
            return;
        };
        self.settings
            .set_name(profile, &format!("Profile {}", profile.number()));
        self.use_profile(profile);
        self.edit_profile(profile);
        self.publish();
    }

    pub fn edit_profile(&mut self, profile: Profile) {
        let name = self.settings.name(profile).unwrap_or_default();
        self.dialog = Some(Dialog::Profile {
            profile,
            name: Box::new(TextEdit::new(name)),
        });
    }

    pub fn open_live_test(&mut self) {
        self.live_test = true;
    }

    pub fn close_live_test(&mut self) {
        self.live_test = false;
        self.tester.held.clear();
    }

    pub fn clear_search(&mut self) {
        self.search.replace_text_recorded("");
    }

    pub fn check_for_updates(&mut self) {
        self.updater.check();
        self.publish();
    }

    pub fn install_update(&mut self) {
        self.updater.install();
    }

    pub fn open_profile_menu(&mut self) {
        self.dialog = Some(Dialog::ProfileMenu);
    }

    pub fn open_settings(&mut self) {
        self.dialog = Some(Dialog::Settings);
        crate::login::refresh(self);
    }

    pub fn close_dialog(&mut self) {
        if let Some(Dialog::Profile { profile, name }) = self.dialog.take() {
            self.settings.set_name(profile, &name.text);
            self.publish();
        }
    }

    pub fn toggle_role(&mut self, profile: Profile, role: Role) {
        let next = if self.settings.role(profile) == Some(role) {
            None
        } else {
            Some(role)
        };
        self.settings.set_role(profile, next);
        self.publish();
    }

    pub fn set_mac_layout(&mut self, profile: Profile, on: bool) {
        let Some(base) = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.profile(profile).base.clone())
        else {
            return;
        };
        let keymap = if on {
            presets::with_mac_layout(&base)
        } else {
            presets::without_mac_layout(&base)
        };
        if keymap != base {
            self.replace_keymap(profile, Layer::Base, keymap);
        }
    }

    pub fn set_mac_function_row(&mut self, profile: Profile, on: bool) {
        let Some((base, fn_layer)) = self.snapshot.as_ref().map(|snapshot| {
            let state = snapshot.profile(profile);
            (state.base.clone(), state.fn_layer.clone())
        }) else {
            return;
        };
        let (new_base, new_fn) = if on {
            presets::with_mac_function_row(&base, &fn_layer)
        } else {
            presets::without_mac_function_row(&base, &fn_layer)
        };
        if new_base != base {
            self.replace_keymap(profile, Layer::Base, new_base);
        }
        if new_fn != fn_layer {
            self.replace_keymap(profile, Layer::Fn, new_fn);
        }
    }

    pub fn restore_factory_keys(&mut self, profile: Profile) {
        for layer in Layer::ALL {
            let current = self
                .snapshot
                .as_ref()
                .map(|snapshot| snapshot.profile(profile).keymap(layer).clone());
            if let Some(current) = current {
                let factory = factory_keymap(layer, &current);
                if factory != current {
                    self.replace_keymap(profile, layer, factory);
                }
            }
        }
    }

    pub fn remove_profile(&mut self, profile: Profile) {
        if !self.writable() {
            return;
        }
        self.restore_factory_keys(profile);
        self.settings.set_name(profile, "");
        self.settings.set_role(profile, None);
        if matches!(&self.dialog, Some(Dialog::Profile { profile: open, .. }) if *open == profile) {
            self.dialog = None;
        }
        let was_active = self.active() == Some(profile);
        if (was_active || self.editing == profile)
            && let Some(other) = self.profiles_in_use().into_iter().find(|p| *p != profile)
        {
            self.use_profile(other);
        }
        self.publish();
    }

    pub fn colour_slot(&self) -> Option<ColourSlot> {
        self.snapshot
            .as_ref()
            .and_then(|s| s.profile(self.editing).settings.colour_slot())
    }

    pub fn read_per_key_colours(&mut self) {
        if self.tab != Tab::Lighting {
            return;
        }
        let (Some(slot), Some(worker)) = (self.colour_slot(), &self.worker) else {
            return;
        };
        let profile = self.editing;
        if self.per_key.contains_key(&(profile, slot)) {
            return;
        }
        worker.read_per_key_colours(profile, slot);
        self.per_key.insert((profile, slot), PerKey::Reading);
    }

    pub fn apply(&mut self, event: Event) {
        let problem = event.problem();
        match event {
            Event::Searching => self.leave_keyboard(Link::Searching),
            Event::NotAllowed(reason) => self.leave_keyboard(Link::NotAllowed(reason)),
            Event::Unavailable(reason) => self.leave_keyboard(Link::Failed(reason)),
            Event::Connected(snapshot) => {
                self.link = Link::Connected;
                self.access = Access::default();
                self.editing = snapshot.active.unwrap_or(FIRST_PROFILE);
                self.snapshot = Some(*snapshot);
                self.lost = None;
                self.reveal = None;
                self.notice = None;
                self.saving = self.writes.reconnected();
                self.designs.clear();
                self.per_key.clear();
                if let Some(change) = self.waiting.take() {
                    self.obey(change);
                }
            }
            Event::Lost(reason) => {
                self.leave_keyboard(Link::Searching);
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
                self.lost = Some(Lost {
                    at: LocalTime::at(now),
                    reason,
                });
            }
            Event::Unreadable(_) => {
                self.leave_keyboard(Link::Searching);
                self.notice = problem;
            }
            Event::BackupFailed(_) => self.notice = problem,
            Event::WriteRefused(_, revision) => {
                self.writes.newest.retain(|_, newest| *newest != revision);
                self.saving = problem.map_or(Saving::Idle, Saving::Failed);
            }
            Event::ActiveProfile(active) => {
                self.selecting = None;
                if let Some(snapshot) = self.snapshot.as_mut() {
                    snapshot.active = active;
                }
                if let Some(profile) = active {
                    self.editing = profile;
                }
            }
            Event::NotWritten => self.writes.interrupted = problem,
            Event::KeymapStored {
                profile,
                layer,
                keymap,
                revision,
                ..
            } => {
                let record = Record::keymap(profile, layer);
                if self.writes.overtaken(record, revision) {
                    return;
                }
                if let Some(snapshot) = self.snapshot.as_mut() {
                    *snapshot.profile_mut(profile).keymap_mut(layer) = keymap;
                }
                self.writes.answered(record, problem);
                self.saving = self.writes.saving();
            }
            Event::SettingsStored {
                profile,
                settings,
                revision,
                ..
            }
            | Event::SettingsOvertaken {
                profile,
                settings,
                revision,
            } => {
                let record = Record::Settings(profile);
                if self.writes.overtaken(record, revision) {
                    return;
                }
                if let Some(snapshot) = self.snapshot.as_mut() {
                    snapshot.profile_mut(profile).settings = settings;
                }
                self.writes.answered(record, problem);
                self.saving = self.writes.saving();
            }
            Event::PerKeyColours {
                profile,
                slot,
                colours,
            } => {
                let read = match colours {
                    Ok(colours) => PerKey::Read(Box::new(colours)),
                    Err(reason) => PerKey::Failed(reason),
                };
                self.per_key.insert((profile, slot), read);
            }
        }
    }

    fn leave_keyboard(&mut self, link: Link) {
        if matches!(self.dialog, Some(Dialog::Profile { .. } | Dialog::ProfileMenu)) {
            self.close_dialog();
        }
        if self.reveal == Some(Reveal::Copied) && !matches!(link, Link::NotAllowed(_)) {
            self.reveal = None;
        }
        self.link = link;
        self.selecting = None;
        self.notice = None;
        self.snapshot = None;
        self.per_key.clear();
    }

    pub fn toggle(&mut self, reveal: Reveal) {
        self.reveal = (self.reveal != Some(reveal)).then_some(reveal);
    }

    pub fn active(&self) -> Option<Profile> {
        self.snapshot.as_ref().and_then(|s| s.active)
    }
}

#[cfg(test)]
mod tests {
    use eclipse_protocol::{Action, ColourSlot};

    use super::*;

    fn state() -> State {
        State::new(Settings::memory())
    }

    fn fixture_snapshot() -> Box<Snapshot> {
        Box::new(crate::fixture_snapshot(crate::FIXTURE_MODEL).unwrap_or_else(|| panic!("fixture snapshot")))
    }

    #[test]
    fn the_copied_line_goes_when_the_keyboard_is_unplugged() {
        let mut s = state();
        let refused = || Event::NotAllowed("/dev/hidraw0: permission denied".into());
        s.apply(refused());
        s.reveal = Some(Reveal::Copied);
        s.apply(refused());
        assert_eq!(s.reveal, Some(Reveal::Copied));
        s.apply(Event::Searching);
        assert_eq!(s.reveal, None);
    }

    #[test]
    fn a_lost_keyboard_is_remembered_until_it_connects_again() {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        s.apply(Event::Lost("HID: device disconnected".into()));
        s.apply(Event::Searching);
        assert_eq!(
            s.lost.as_ref().map(|lost| lost.reason.as_str()),
            Some("HID: device disconnected")
        );
        assert_eq!(s.notice, None);
        assert!(s.snapshot.is_none());
        s.toggle(Reveal::Details);
        s.apply(Event::Connected(fixture_snapshot()));
        assert_eq!(s.lost, None);
        assert_eq!(s.reveal, None);
        assert_eq!(s.link, Link::Connected);
    }

    #[test]
    fn a_keyboard_that_cannot_be_read_is_not_lost() {
        let mut s = state();
        s.apply(Event::Searching);
        s.apply(Event::Unreadable("the keyboard did not answer".into()));
        assert_eq!(s.lost, None);
        assert_eq!(
            s.notice.as_deref(),
            Some("Could not read the keyboard: the keyboard did not answer")
        );
    }

    #[test]
    fn one_link_shows_its_text_at_a_time() {
        let mut s = state();
        s.toggle(Reveal::Hints);
        assert_eq!(s.reveal, Some(Reveal::Hints));
        s.toggle(Reveal::Details);
        assert_eq!(s.reveal, Some(Reveal::Details));
        s.toggle(Reveal::Details);
        assert_eq!(s.reveal, None);
    }

    #[test]
    fn connecting_opens_the_profile_the_keyboard_uses() {
        let mut s = state();
        let snapshot = fixture_snapshot();
        assert_ne!(snapshot.active, Some(FIRST_PROFILE));
        let active = snapshot.active;
        s.apply(Event::Connected(snapshot));
        assert_eq!(Some(s.editing), active);
    }

    #[test]
    fn lighting_the_keyboard_did_not_keep_is_not_saved() {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        let settings = fixture_snapshot().profile(FIRST_PROFILE).settings.clone();
        s.apply(Event::SettingsStored {
            profile: FIRST_PROFILE,
            settings: settings.clone(),
            verified: true,
            revision: 1,
        });
        assert_eq!(s.saving, Saving::Saved);
        s.apply(Event::SettingsStored {
            profile: FIRST_PROFILE,
            settings,
            verified: false,
            revision: 2,
        });
        assert!(matches!(s.saving, Saving::Failed(_)));
    }

    fn stored(layer: Layer, keymap: Keymap, verified: bool, revision: u64) -> Event {
        Event::KeymapStored {
            profile: FIRST_PROFILE,
            layer,
            keymap,
            verified,
            revision,
        }
    }

    #[test]
    fn a_failed_layer_stays_not_saved_until_that_layer_is_stored() {
        let mut s = connected();
        let keys = fixture_snapshot().profile(FIRST_PROFILE).clone();
        s.apply(stored(Layer::Base, keys.base.clone(), false, 1));
        s.apply(stored(Layer::Fn, keys.fn_layer, true, 2));
        assert!(matches!(s.saving, Saving::Failed(_)));
        s.apply(stored(Layer::Base, keys.base, true, 3));
        assert_eq!(s.saving, Saving::Saved);
    }

    #[test]
    fn the_answer_to_an_older_write_does_not_undo_a_newer_edit() {
        let mut s = connected();
        let record = Record::keymap(FIRST_PROFILE, Layer::Base);
        let first = fixture_snapshot().profile(FIRST_PROFILE).base.clone();
        let mut second = first.clone();
        assert!(second.set(0, Action::Key(0x04)));
        if let Some(snapshot) = s.snapshot.as_mut() {
            snapshot.profile_mut(FIRST_PROFILE).base = second.clone();
        }
        s.writes.sent(record, 1);
        s.writes.sent(record, 2);
        let base = |s: &State| s.snapshot.as_ref().map(|k| k.profile(FIRST_PROFILE).base.clone());
        s.apply(stored(Layer::Base, first, true, 1));
        assert_eq!(base(&s), Some(second.clone()));
        s.apply(stored(Layer::Base, second.clone(), true, 2));
        assert_eq!(base(&s), Some(second));
        assert_eq!(s.saving, Saving::Saved);
    }

    #[test]
    fn a_change_cut_off_by_unplugging_is_told_once_the_keyboard_is_back() {
        let mut s = connected();
        s.apply(Event::Lost("HID: device disconnected".into()));
        s.apply(Event::NotWritten);
        s.apply(Event::Searching);
        s.apply(Event::Connected(fixture_snapshot()));
        assert!(matches!(s.saving, Saving::Failed(_)));
        s.apply(Event::Searching);
        s.apply(Event::Connected(fixture_snapshot()));
        assert_eq!(s.saving, Saving::Idle);
    }

    #[test]
    fn a_keyboard_that_can_no_longer_be_opened_leaves_nothing_to_edit() {
        let mut s = connected();
        s.apply(Event::Lost("HID: device disconnected".into()));
        assert!(!s.writable());
        s.apply(Event::Unavailable("HID: no such device".into()));
        assert!(s.snapshot.is_none());
        assert!(!s.writable());
    }

    #[test]
    fn leaving_per_key_and_coming_back_shows_the_same_design() {
        let mut s = connected();
        let third = ColourSlot::ALL[2];
        let per_key = fixture_snapshot().profile(s.editing).settings.with_per_key(third);
        s.write_settings(s.editing, per_key);
        s.change_lighting(|l| l.effect = Effect::SOLID);
        assert_eq!(s.colour_slot(), None);
        s.change_lighting(|l| l.effect = Effect::PER_KEY);
        assert_eq!(s.colour_slot(), Some(third));
    }

    #[test]
    fn a_click_on_an_unchecked_model_changes_nothing() {
        let mut s = state();
        let unchecked = crate::fixture_snapshot("ALU87A Onionite V2 Stealth")
            .unwrap_or_else(|| panic!("fixture snapshot"));
        s.apply(Event::Connected(Box::new(unchecked.clone())));
        assert!(!s.writable());
        s.assign(0, Action::Key(0x04));
        s.select_profile(FIRST_PROFILE);
        assert_eq!(s.snapshot.as_ref(), Some(&unchecked));
        assert_eq!(s.saving, Saving::Idle);
    }

    #[test]
    fn a_failed_per_key_read_is_kept_until_the_keyboard_connects_again() {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        let colour = ColourSlot::ALL[0];
        s.apply(Event::PerKeyColours {
            profile: FIRST_PROFILE,
            slot: colour,
            colours: Err("the keyboard answered command 0x8a for [1, 1, 2]".into()),
        });
        assert!(matches!(
            s.per_key.get(&(FIRST_PROFILE, colour)),
            Some(PerKey::Failed(_))
        ));
        s.apply(Event::Connected(fixture_snapshot()));
        assert!(s.per_key.is_empty());
    }

    fn profile(n: u8) -> Profile {
        Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
    }

    fn connected() -> State {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        s
    }

    #[test]
    fn a_profile_with_a_role_a_name_changed_keys_or_the_keyboards_choice_is_in_use() {
        let mut s = connected();
        assert_eq!(s.active(), Some(profile(2)));
        assert_eq!(s.profiles_in_use(), vec![profile(1), profile(2)]);
        assert_eq!(s.free_profile(), Some(profile(3)));
        s.settings.set_role(profile(2), None);
        assert!(s.in_use(profile(2)));
        s.settings.set_name(profile(3), "Games");
        assert_eq!(s.free_profile(), None);
    }

    #[test]
    fn a_new_profile_takes_the_free_slot_and_opens_it_for_editing() {
        let mut s = connected();
        s.new_profile();
        assert_eq!(s.editing, profile(3));
        assert_eq!(s.settings.name(profile(3)), Some("Profile 3"));
        assert!(matches!(&s.dialog, Some(Dialog::Profile { profile: p, .. }) if *p == profile(3)));
        s.apply(Event::ActiveProfile(Some(profile(3))));
        assert_eq!(s.profiles_in_use(), Profile::ALL.to_vec());
        s.new_profile();
        assert_eq!(s.free_profile(), None);
    }

    #[test]
    fn the_profile_menu_closes_when_the_keyboard_goes_away() {
        let mut s = connected();
        s.open_profile_menu();
        assert_eq!(s.dialog, Some(Dialog::ProfileMenu));
        s.apply(Event::Searching);
        assert_eq!(s.dialog, None);
    }

    #[test]
    fn the_name_typed_in_the_dialog_is_kept_when_it_closes() {
        let mut s = connected();
        s.edit_profile(profile(2));
        if let Some(Dialog::Profile { name, .. }) = s.dialog.as_mut() {
            name.replace_text("Work Mac");
        }
        s.close_dialog();
        assert_eq!(s.dialog, None);
        assert_eq!(s.settings.profile_name(profile(2)), "Work Mac");
    }

    #[test]
    fn the_mac_function_row_turns_on_and_off_across_both_layers() {
        let mut s = connected();
        let first = profile(1);
        let keys = |s: &State| {
            s.snapshot.as_ref().map(|snap| {
                (
                    snap.profile(first).base.clone(),
                    snap.profile(first).fn_layer.clone(),
                )
            })
        };
        let before = keys(&s);
        s.set_mac_function_row(first, true);
        let on = keys(&s);
        assert!(
            on.as_ref()
                .is_some_and(|(base, fn_layer)| presets::has_mac_function_row(base, fn_layer))
        );
        s.set_mac_function_row(first, false);
        assert_eq!(keys(&s), before);
    }

    #[test]
    fn removing_a_profile_restores_its_keys_and_frees_its_slot() {
        let mut s = connected();
        let first = profile(1);
        if let Some(base) = s.snapshot.as_ref().map(|snap| snap.profile(first).base.clone()) {
            s.replace_keymap(first, Layer::Base, presets::with_mac_layout(&base));
        }
        s.settings.set_name(first, "Desk");
        s.edit_profile(first);
        s.remove_profile(first);
        assert!(!s.in_use(first));
        assert_eq!(s.free_profile(), Some(first));
        assert_eq!(s.settings.role(first), None);
        assert_eq!(s.dialog, None);
    }

    #[test]
    fn the_keyboard_switching_profiles_moves_the_profile_being_edited() {
        let mut s = connected();
        s.apply(Event::ActiveProfile(Some(profile(1))));
        assert_eq!(s.editing, profile(1));
        s.apply(Event::ActiveProfile(None));
        assert_eq!(s.editing, profile(1));
    }

    #[test]
    fn an_unchecked_model_gets_no_new_profile() {
        let mut s = state();
        let unchecked = crate::fixture_snapshot("ALU87A Onionite V2 Stealth")
            .unwrap_or_else(|| panic!("fixture snapshot"));
        s.apply(Event::Connected(Box::new(unchecked)));
        s.new_profile();
        assert_eq!(s.settings.name(profile(3)), None);
        assert_eq!(s.dialog, None);
    }

    #[test]
    fn an_unknown_keyboard_is_named_by_its_product_string_and_has_no_layout() {
        let identity = Identity::of(None, "DPKB_SOMETHING_NEW");
        assert_eq!(identity.name(), "DPKB_SOMETHING_NEW");
        assert_eq!(identity.layout(), None);
        assert!(!identity.writable());
    }
}
