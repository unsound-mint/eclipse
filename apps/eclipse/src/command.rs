use std::ffi::OsString;

use eclipse_protocol::{Effect, MAX_LEVEL, Profile, Rgb};

use crate::BACKGROUND;
use crate::model::State;

pub const HELP: [&str; 2] = ["--help", "-h"];

const FLAGS: [&str; 4] = ["--profile", "--brightness", "--effect", "--color"];

pub const USAGE: &str = "usage: eclipse [--background] [--profile 1|2|3] [--brightness 0-4] [--effect <name>] [--color <rrggbb>|rainbow]";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paint {
    Rainbow,
    Color(Rgb),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Launch {
    pub background: bool,
    pub change: Change,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Change {
    pub profile: Option<Profile>,
    pub brightness: Option<u8>,
    pub effect: Option<Effect>,
    pub paint: Option<Paint>,
}

impl Change {
    pub fn is_empty(&self) -> bool {
        *self == Change::default()
    }

    fn changes_lighting(&self) -> bool {
        self.brightness.is_some() || self.effect.is_some() || self.paint.is_some()
    }

    pub fn take_over(&mut self, newer: Change) {
        self.profile = newer.profile.or(self.profile);
        self.brightness = newer.brightness.or(self.brightness);
        self.effect = newer.effect.or(self.effect);
        self.paint = newer.paint.or(self.paint);
    }

    pub fn apply(&self, s: &mut State) {
        if let Some(profile) = self.profile {
            s.use_profile(profile);
        } else if let Some(profile) = s.profile_to_light() {
            s.editing = profile;
        }
        if self.changes_lighting() {
            s.change_lighting(|l| {
                if let Some(effect) = self.effect {
                    l.effect = effect;
                }
                if let Some(brightness) = self.brightness {
                    l.brightness = brightness;
                }
                match self.paint.filter(|_| l.effect.takes_color()) {
                    Some(Paint::Rainbow) => l.rainbow = true,
                    Some(Paint::Color(color)) => {
                        l.rainbow = false;
                        l.color = color;
                    }
                    None => {}
                }
            });
        }
    }
}

impl Launch {
    pub fn opens_window(&self) -> bool {
        !self.background && self.change.is_empty()
    }

    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Launch, String> {
        let args: Vec<String> = args
            .into_iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let mut launch = Launch {
            background: args.iter().any(|arg| arg == BACKGROUND),
            change: Change::default(),
        };
        if !args.iter().any(|arg| FLAGS.contains(&arg.as_str())) {
            return Ok(launch);
        }
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            if arg == BACKGROUND {
                continue;
            }
            let change = &mut launch.change;
            let value = args
                .next()
                .ok_or_else(|| format!("{arg} is not a flag, or lacks its value"))?;
            let known = match arg.as_str() {
                "--profile" => set(&mut change.profile, value.parse().ok().and_then(Profile::new)),
                "--brightness" => set(
                    &mut change.brightness,
                    value.parse().ok().filter(|level| *level <= MAX_LEVEL),
                ),
                "--effect" => set(&mut change.effect, effect_named(&value)),
                "--color" => set(&mut change.paint, paint(&value)),
                _ => return Err(format!("{arg} is not a flag")),
            };
            if !known {
                return Err(format!("{value} is not a value for {arg}"));
            }
        }
        Ok(launch)
    }
}

fn set<T>(slot: &mut Option<T>, value: Option<T>) -> bool {
    *slot = value;
    slot.is_some()
}

pub fn effect_id(effect: Effect) -> String {
    effect.label().to_lowercase().replace(' ', "-")
}

fn effect_named(id: &str) -> Option<Effect> {
    Effect::ALL
        .into_iter()
        .filter(|effect| *effect != Effect::PER_KEY)
        .find(|effect| effect_id(*effect) == id)
}

fn paint(value: &str) -> Option<Paint> {
    if value == "rainbow" {
        return Some(Paint::Rainbow);
    }
    let digits = value.strip_prefix('#').unwrap_or(value);
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(Paint::Color(Rgb::new(r, g, b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FIRST_PROFILE;
    use crate::settings::Settings;

    fn parse(line: &str) -> Result<Launch, String> {
        Launch::parse(line.split_whitespace().map(OsString::from))
    }

    fn change(line: &str) -> Change {
        parse(line).unwrap_or_else(|e| panic!("{line}: {e}")).change
    }

    #[test]
    fn a_plain_launch_opens_the_window_and_a_command_does_not() {
        assert!(parse("").is_ok_and(|launch| launch.opens_window()));
        assert!(parse("--background").is_ok_and(|launch| !launch.opens_window()));
        assert!(parse("--profile 2").is_ok_and(|launch| !launch.opens_window()));
    }

    #[test]
    fn every_offered_effect_is_found_by_its_id() {
        for effect in Effect::ALL.into_iter().filter(|e| *e != Effect::PER_KEY) {
            assert_eq!(
                change(&format!("--effect {}", effect_id(effect))).effect,
                Some(effect)
            );
        }
    }

    #[test]
    fn colours_are_read_with_or_without_the_hash() {
        let amber = Some(Paint::Color(Rgb::new(255, 190, 0)));
        assert_eq!(change("--color ffbe00").paint, amber);
        assert_eq!(change("--color #FFBE00").paint, amber);
        assert_eq!(change("--color rainbow").paint, Some(Paint::Rainbow));
    }

    #[test]
    fn a_command_with_a_wrong_part_is_refused_whole() {
        for line in [
            "--profile 0",
            "--profile 4",
            "--profile",
            "--brightness 5",
            "--brightness -1",
            "--effect per-key",
            "--effect disco",
            "--color +fbe00",
            "--color ffbe0",
            "--profile 2 --brightness 9",
            "--profile 2 --nope 1",
            "--profile 2 keys",
        ] {
            assert!(parse(line).is_err(), "{line}");
        }
    }

    #[test]
    fn arguments_from_the_system_or_a_developer_tool_open_the_window() {
        for line in ["-AppleLanguages (pl)", "--scene keys"] {
            assert!(parse(line).is_ok_and(|launch| launch.opens_window()), "{line}");
        }
    }

    #[test]
    fn commands_given_before_the_keyboard_is_there_are_joined_and_wait_for_it() {
        let mut s = State::new(Settings::memory());
        s.obey(change("--effect solid --brightness 4"));
        s.apply(crate::device::Event::Searching);
        s.obey(change("--brightness 2"));
        s.apply(crate::device::Event::Connected(Box::new(snapshot())));
        let active = s.active().unwrap_or(FIRST_PROFILE);
        let lighting = s.snapshot.as_ref().map(|k| k.profile(active).settings.lighting());
        assert_eq!(
            lighting.map(|l| (l.effect, l.brightness)),
            Some((Effect::SOLID, 2))
        );
        assert_eq!(s.waiting, None);
    }

    #[test]
    fn lighting_right_after_a_profile_command_belongs_to_that_profile() {
        let mut s = State::new(Settings::memory());
        crate::connected(&mut s);
        let first = FIRST_PROFILE;
        assert_ne!(s.active(), Some(first));
        s.selecting = Some(first);
        change("--brightness 1").apply(&mut s);
        assert_eq!(s.editing, first);
    }

    #[test]
    fn a_colour_does_not_touch_an_effect_that_takes_none() {
        let mut s = State::new(Settings::memory());
        crate::connected(&mut s);
        change("--effect color-cycle").apply(&mut s);
        let before = s.snapshot.clone();
        change("--color ff0000").apply(&mut s);
        assert_eq!(s.snapshot, before);
    }

    fn snapshot() -> crate::model::Snapshot {
        crate::fixture_snapshot(crate::FIXTURE_MODEL).unwrap_or_else(|| panic!("fixture snapshot"))
    }

    #[test]
    fn lighting_changes_the_active_profile_and_keeps_what_the_command_leaves_out() {
        let mut s = State::new(Settings::memory());
        crate::connected(&mut s);
        let active = s.active().unwrap_or(FIRST_PROFILE);
        s.editing = Profile::ALL
            .into_iter()
            .find(|p| *p != active)
            .unwrap_or(FIRST_PROFILE);
        let lighting = |s: &State| s.snapshot.as_ref().map(|k| k.profile(active).settings.lighting());
        let before = lighting(&s).unwrap_or_else(|| panic!("connected"));
        change("--brightness 1").apply(&mut s);
        assert_eq!(
            lighting(&s),
            Some(eclipse_protocol::Lighting {
                brightness: 1,
                ..before
            })
        );
        assert_eq!(s.editing, active);
    }
}
