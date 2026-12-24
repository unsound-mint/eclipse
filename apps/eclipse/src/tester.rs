use std::collections::VecDeque;

use eclipse_protocol::{Action, ConsumerCode, KEYS, Keymap, key_by_id, usage_by_id};
use rune::{Mods, PhysicalInput, PhysicalKeyCode, Tx};

use crate::model::{State, Tab};

const KEEP: usize = 14;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stroke {
    pub code: String,
    pub text: Option<String>,
    pub mods: String,
}

#[derive(Debug, Default)]
pub struct Tester {
    pub strokes: VecDeque<Stroke>,
    pub held: Vec<String>,
    pub listening: bool,
}

impl Tester {
    pub fn record(&mut self, code: String, text: Option<String>, mods: Mods, pressed: bool, repeat: bool) {
        if !pressed {
            self.held.retain(|held| *held != code);
            return;
        }
        if !self.held.contains(&code) {
            self.held.push(code.clone());
        }
        if repeat {
            return;
        }
        let text = text.filter(|t| t.chars().any(|c| !c.is_control()));
        self.strokes.push_front(Stroke {
            code,
            text,
            mods: mods_label(mods),
        });
        self.strokes.truncate(KEEP);
    }

    pub fn clear(&mut self) {
        self.strokes.clear();
        self.held.clear();
    }
}

pub fn names(code: &str) -> Vec<&str> {
    let mut names = vec![code];
    if cfg!(target_os = "macos") {
        names.extend(macos_alias(code));
    }
    names
}

fn macos_alias(code: &str) -> Option<&'static str> {
    Some(match code {
        "F13" => "PrintScreen",
        "F14" => "ScrollLock",
        "F15" => "Pause",
        "Help" => "Insert",
        _ => return None,
    })
}

fn media_key(name: &str) -> Option<ConsumerCode> {
    Some(match name {
        "AudioVolumeMute" => ConsumerCode::MUTE,
        "AudioVolumeUp" => ConsumerCode::VOLUME_UP,
        "AudioVolumeDown" => ConsumerCode::VOLUME_DOWN,
        "MediaPlayPause" => ConsumerCode::PLAY_PAUSE,
        "MediaStop" => ConsumerCode::STOP,
        "MediaTrackNext" => ConsumerCode::NEXT,
        "MediaTrackPrevious" => ConsumerCode::PREVIOUS,
        "MediaSelect" => ConsumerCode::MEDIA_PLAYER,
        "BrowserHome" => ConsumerCode::BROWSER_HOME,
        "LaunchMail" => ConsumerCode::EMAIL,
        "LaunchApp1" => ConsumerCode::MY_COMPUTER,
        "LaunchApp2" => ConsumerCode::CALCULATOR,
        _ => return None,
    })
}

pub fn locate(names: &[&str], base: Option<&Keymap>, fn_layer: Option<&Keymap>) -> Vec<usize> {
    let sending = |keymap: Option<&Keymap>| {
        let keymap = keymap?;
        let slot_with = |sends: &dyn Fn(Action) -> bool| {
            KEYS.iter()
                .find(|k| keymap.action(k.slot).is_some_and(sends))
                .map(|k| k.slot)
        };
        names.iter().find_map(|name| {
            if let Some(media) = media_key(name) {
                return slot_with(&|action| action == Action::Consumer(media));
            }
            let code = usage_by_id(name)?.code;
            slot_with(&|action| action == Action::Key(code)).or_else(|| {
                slot_with(&|action| matches!(action, Action::Combo { usage, .. } if usage == code))
            })
        })
    };
    if let Some(slot) = sending(base) {
        return vec![slot];
    }
    if let Some(slot) = sending(fn_layer) {
        return key_by_id("Fn").map_or(vec![slot], |fn_key| vec![slot, fn_key.slot]);
    }
    names
        .iter()
        .find_map(|name| key_by_id(name))
        .map(|k| vec![k.slot])
        .unwrap_or_default()
}

pub fn code_name(key: PhysicalKeyCode) -> String {
    let name = format!("{key:?}");
    match name.as_str() {
        "SuperLeft" => "MetaLeft".into(),
        "SuperRight" => "MetaRight".into(),
        _ => name,
    }
}

fn mods_label(mods: Mods) -> String {
    let mac = cfg!(target_os = "macos");
    let mut parts = Vec::new();
    if mods.ctrl {
        parts.push(if mac { "⌃" } else { "Ctrl" });
    }
    if mods.alt {
        parts.push(if mac { "⌥" } else { "Alt" });
    }
    if mods.shift {
        parts.push(if mac { "⇧" } else { "Shift" });
    }
    if mods.logo {
        parts.push(if mac {
            "⌘"
        } else if cfg!(target_os = "linux") {
            "Super"
        } else {
            "Win"
        });
    }
    parts.join(if mac { "" } else { "+" })
}

pub fn on_input(s: &mut State, input: &PhysicalInput, tx: &mut Tx) -> bool {
    match input {
        PhysicalInput::Key { .. } if !hears_keys(s, tx.text_focused()) => false,
        PhysicalInput::Key {
            key,
            mods,
            pressed,
            repeat,
            text,
            ..
        } => {
            s.tester.listening = true;
            s.tester
                .record(code_name(*key), text.clone(), *mods, *pressed, *repeat);
            !mods.cmd && tx.key_fallback().is_none()
        }
        PhysicalInput::Modifiers(_) => false,
        PhysicalInput::FocusLost => {
            s.tester.held.clear();
            false
        }
    }
}

fn hears_keys(s: &State, typing: bool) -> bool {
    s.live_test && s.tab == Tab::Keys && s.dialog.is_none() && !typing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_is_logged_once_and_released_keys_stop_glowing() {
        let mut tester = Tester::default();
        tester.record("AltRight".into(), Some("ą".into()), Mods::NONE, true, false);
        tester.record("AltRight".into(), Some("ą".into()), Mods::NONE, true, true);
        assert_eq!(tester.strokes.len(), 1);
        assert_eq!(tester.held, vec!["AltRight".to_owned()]);
        tester.record("AltRight".into(), None, Mods::NONE, false, false);
        assert!(tester.held.is_empty());
    }

    fn keymap(pairs: &[(&str, u8)]) -> Keymap {
        let mut keymap = Keymap::from_bytes([0; eclipse_protocol::KEYMAP_BYTES]);
        for (id, code) in pairs {
            let slot = key_by_id(id).map(|k| k.slot).unwrap_or_default();
            keymap.set(slot, Action::Key(*code));
        }
        keymap
    }

    fn slot(id: &str) -> usize {
        key_by_id(id).map(|k| k.slot).unwrap_or_default()
    }

    #[test]
    fn a_key_lights_the_slot_that_sends_it_not_the_one_it_is_named_after() {
        let base = keymap(&[("AltLeft", 0xe3), ("MetaLeft", 0xe2)]);
        assert_eq!(locate(&["MetaLeft"], Some(&base), None), vec![slot("AltLeft")]);
    }

    #[test]
    fn a_key_only_on_the_fn_layer_lights_fn_too() {
        let base = keymap(&[("KeyA", 0x04)]);
        let fn_layer = keymap(&[("Backspace", 0x4c)]);
        assert_eq!(
            locate(&["Delete"], Some(&base), Some(&fn_layer)),
            vec![slot("Backspace"), slot("Fn")]
        );
    }

    #[test]
    fn a_media_key_and_a_key_with_modifiers_light_the_slot_that_sends_them() {
        let mut base = keymap(&[("KeyA", 0x04)]);
        base.set(slot("F12"), Action::Consumer(ConsumerCode::VOLUME_UP));
        base.set(
            slot("F3"),
            Action::Combo {
                mods: eclipse_protocol::Mods::CTRL,
                usage: 0x52,
            },
        );
        assert_eq!(locate(&["AudioVolumeUp"], Some(&base), None), vec![slot("F12")]);
        assert_eq!(locate(&["ArrowUp"], Some(&base), None), vec![slot("F3")]);
    }

    #[test]
    fn print_screen_is_found_under_the_name_macos_gives_it() {
        let base = keymap(&[("PrintScreen", 0x46)]);
        assert_eq!(
            locate(&["F13", "PrintScreen"], Some(&base), None),
            vec![slot("PrintScreen")]
        );
    }

    #[test]
    fn without_a_keymap_the_key_lights_where_it_is_printed() {
        assert_eq!(locate(&["KeyQ"], None, None), vec![slot("KeyQ")]);
    }

    #[test]
    fn control_characters_are_not_shown_as_text() {
        let mut tester = Tester::default();
        tester.record("Enter".into(), Some("\r".into()), Mods::NONE, true, false);
        assert_eq!(tester.strokes[0].text, None);
    }

    #[test]
    fn keys_reach_the_tester_only_while_the_drawer_is_open_and_no_field_takes_typing() {
        let mut s = State::new(crate::settings::Settings::memory());
        assert!(!hears_keys(&s, false));
        s.open_live_test();
        assert!(hears_keys(&s, false));
        assert!(!hears_keys(&s, true));
        s.close_live_test();
        assert!(!hears_keys(&s, false));
    }
}
