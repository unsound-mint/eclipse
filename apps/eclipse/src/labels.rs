use eclipse_protocol::{
    Action, ConsumerCode, FirmwareCode, Mods, MouseButton, ProfileCycle, USAGES, usage_by_code,
};

use crate::model::Group;
use crate::presets;
use crate::settings::Role;

struct MacKey {
    action: Action,
    cap: &'static str,
    name: &'static str,
    note: Option<&'static str>,
}

const BRIGHTNESS_NOTE: &str = "Sends F14 or F15, which macOS reads as display brightness. It dims the built-in display and Apple displays; other monitors do not follow it.";

const MAC_KEYS: [MacKey; 6] = [
    MacKey {
        action: presets::BRIGHTNESS_DOWN,
        cap: "☀ −",
        name: "Brightness down",
        note: Some(BRIGHTNESS_NOTE),
    },
    MacKey {
        action: presets::BRIGHTNESS_UP,
        cap: "☀ +",
        name: "Brightness up",
        note: Some(BRIGHTNESS_NOTE),
    },
    MacKey {
        action: presets::MISSION_CONTROL,
        cap: "Mission",
        name: "Mission Control",
        note: None,
    },
    MacKey {
        action: presets::SPOTLIGHT,
        cap: "Spotlight",
        name: "Spotlight",
        note: None,
    },
    MacKey {
        action: presets::DICTATION,
        cap: "Dictate",
        name: "Dictation",
        note: Some(
            "Sends F18. Tell macOS once: System Settings → Keyboard → Dictation → Shortcut → Customize, then press this key.",
        ),
    },
    MacKey {
        action: presets::DO_NOT_DISTURB,
        cap: "☾",
        name: "Do Not Disturb",
        note: Some(
            "Sends F19. Tell macOS once: System Settings → Keyboard → Keyboard Shortcuts → Mission Control → Turn Do Not Disturb On/Off, then press this key.",
        ),
    },
];

fn mac_key(action: Action, role: Role) -> Option<&'static MacKey> {
    if role != Role::Mac {
        return None;
    }
    MAC_KEYS.iter().find(|k| k.action == action)
}

fn usage_cap(code: u8, role: Role) -> String {
    let mac = role == Role::Mac;
    let short = match code {
        0x28 => "Enter",
        0x29 => "Esc",
        0x2a => "⌫",
        0x2b => "Tab",
        0x2c => "",
        0x39 => "Caps",
        0x46 => "PrtSc",
        0x47 => "ScrLk",
        0x48 => "Pause",
        0x49 => "Ins",
        0x4a => "Home",
        0x4b => "PgUp",
        0x4c => "Del",
        0x4d => "End",
        0x4e => "PgDn",
        0x65 => "Menu",
        0xe0 | 0xe4 => "Ctrl",
        0xe1 | 0xe5 => "Shift",
        0xe2 if mac => "⌥ Opt",
        0xe6 if mac => "⌥ Opt",
        0xe2 => "Alt",
        0xe6 => "AltGr",
        0xe3 | 0xe7 if mac => "⌘ Cmd",
        0xe3 | 0xe7 => "Win",
        _ => "",
    };
    if !short.is_empty() || code == 0x2c {
        return short.to_owned();
    }
    usage_by_code(code).map_or_else(|| format!("#{code:02x}"), |u| u.label.to_owned())
}

pub fn cap(action: Action, role: Role) -> String {
    if let Some(key) = mac_key(action, role) {
        return key.cap.to_owned();
    }
    match action {
        Action::Disabled => "—".into(),
        Action::Key(code) => usage_cap(code, role),
        Action::Combo { mods, usage } => format!("{}{}", mods_prefix(mods, role), usage_cap(usage, role)),
        Action::Consumer(c) => consumer_cap(c).to_owned(),
        Action::Mouse(b) => b.label().unwrap_or("Mouse").to_owned(),
        Action::ProfileCycle(p) => match p {
            ProfileCycle::NEXT => "Prof +".into(),
            ProfileCycle::PREVIOUS => "Prof −".into(),
            _ => "Profile".into(),
        },
        Action::Macro(id) => format!("M{id}"),
        Action::Firmware(f) => firmware_cap(f),
        Action::Raw { kind, code } => format!("{kind:02x}:{code:02x}"),
    }
}

fn consumer_cap(c: ConsumerCode) -> &'static str {
    match c {
        ConsumerCode::PLAY_PAUSE => "⏯",
        ConsumerCode::NEXT => "⏭",
        ConsumerCode::PREVIOUS => "⏮",
        ConsumerCode::STOP => "⏹",
        ConsumerCode::MUTE => "Mute",
        ConsumerCode::VOLUME_UP => "Vol +",
        ConsumerCode::VOLUME_DOWN => "Vol −",
        ConsumerCode::MEDIA_PLAYER => "Media",
        ConsumerCode::CALCULATOR => "Calc",
        ConsumerCode::EMAIL => "Mail",
        ConsumerCode::BROWSER_HOME => "Web",
        ConsumerCode::MY_COMPUTER => "PC",
        _ => "Media",
    }
}

fn firmware_cap(f: FirmwareCode) -> String {
    match f {
        FirmwareCode::FN => "Fn".into(),
        FirmwareCode::WINDOWS_MODE => "Win".into(),
        FirmwareCode::MAC_MODE => "Mac".into(),
        FirmwareCode(code) => format!("FW {code}"),
    }
}

fn mods_prefix(mods: Mods, role: Role) -> String {
    let mut out = String::new();
    for (flag, mac_sym, pc) in [
        (Mods::CTRL, "⌃", "Ctrl+"),
        (Mods::ALT, "⌥", "Alt+"),
        (Mods::SHIFT, "⇧", "Shift+"),
        (Mods::META, "⌘", "Win+"),
    ] {
        if mods.contains(flag) {
            out.push_str(if role == Role::Mac { mac_sym } else { pc });
        }
    }
    out
}

fn modifier_name(code: u8, role: Role) -> String {
    let side = if code < 0xe4 { "Left" } else { "Right" };
    let name = match (code & 0x03, role) {
        (0, Role::Mac) => "⌃ Control",
        (1, _) => "⇧ Shift",
        (2, Role::Mac) => "⌥ Option",
        (3, Role::Mac) => "⌘ Command",
        (0, _) => "Ctrl",
        (2, _) if code == 0xe6 => "AltGr",
        (2, _) => "Alt",
        _ => "Win",
    };
    format!("{side} {name}")
}

pub fn describe(action: Action, role: Role) -> String {
    if let Some(key) = mac_key(action, role) {
        return key.name.to_owned();
    }
    match action {
        Action::Disabled => "Nothing (disabled)".into(),
        Action::Key(code) => match code {
            0x4f => "→ Right".into(),
            0x50 => "← Left".into(),
            0x51 => "↓ Down".into(),
            0x52 => "↑ Up".into(),
            0xe0..=0xe7 => modifier_name(code, role),
            _ => usage_by_code(code).map_or_else(|| format!("Key {code:#04x}"), |u| u.label.into()),
        },
        Action::Combo { mods, usage } => {
            format!(
                "{}{}",
                mods_prefix(mods, role),
                describe(Action::Key(usage), role)
            )
        }
        Action::Consumer(c) => c
            .label()
            .map_or_else(|| format!("Media key {}", c.0), str::to_owned),
        Action::Mouse(b) => b
            .label()
            .map_or_else(|| format!("Mouse button {}", b.0), str::to_owned),
        Action::ProfileCycle(p) => p
            .label()
            .map_or_else(|| format!("Profile action {}", p.0), str::to_owned),
        Action::Macro(id) => format!("Macro {id}"),
        Action::Firmware(f) => f.label().map_or_else(
            || format!("Keyboard function {} (built into the firmware)", f.0),
            str::to_owned,
        ),
        Action::Raw { kind, code } => format!("Unknown action (kind {kind}, code {code})"),
    }
}

pub fn note(action: Action, role: Role) -> Option<&'static str> {
    if let Some(key) = mac_key(action, role) {
        return key.note;
    }
    Some(match action {
        Action::Firmware(FirmwareCode::FN) => {
            "The keyboard handles Fn itself and never tells the computer, so the live test cannot see it on its own."
        }
        Action::Firmware(FirmwareCode::MAC_MODE) => {
            "Puts the keyboard in its Mac mode, which swaps ⌘ and ⌥ inside the keyboard where this app cannot see it. Keep the keyboard in Windows mode and use a profile with the Mac layout instead."
        }
        Action::Firmware(FirmwareCode::WINDOWS_MODE) => {
            "Puts the keyboard back in its Windows mode, the mode Eclipse's layouts assume."
        }
        Action::Raw { kind: 11, .. } => {
            "Fn + 1, 2, 3 and 4 carry this from the factory. What it does is not known yet."
        }
        _ => return None,
    })
}

pub fn choices(group: Group, role: Role) -> Vec<Action> {
    let keys = |range: std::ops::RangeInclusive<u8>| {
        USAGES
            .iter()
            .filter(move |u| range.contains(&u.code))
            .map(|u| Action::Key(u.code))
    };
    match group {
        Group::Letters => keys(0x04..=0x27)
            .chain(keys(0x2d..=0x38))
            .chain(keys(0x64..=0x64))
            .collect(),
        Group::Modifiers => keys(0xe0..=0xe7).collect(),
        Group::Navigation => keys(0x28..=0x2c)
            .chain(keys(0x39..=0x39))
            .chain(keys(0x49..=0x52))
            .chain(keys(0x65..=0x65))
            .collect(),
        Group::Function => keys(0x3a..=0x48)
            .chain(keys(0x68..=0x73))
            .filter(|a| mac_key(*a, role).is_none())
            .collect(),
        Group::Media => MAC_KEYS
            .iter()
            .map(|k| k.action)
            .filter(|a| mac_key(*a, role).is_some())
            .chain(ConsumerCode::KNOWN.into_iter().map(Action::Consumer))
            .collect(),
        Group::Mouse => MouseButton::KNOWN.into_iter().map(Action::Mouse).collect(),
        Group::Special => vec![
            Action::Disabled,
            Action::Firmware(FirmwareCode::FN),
            Action::Firmware(FirmwareCode::WINDOWS_MODE),
            Action::Firmware(FirmwareCode::MAC_MODE),
            Action::ProfileCycle(ProfileCycle::NEXT),
            Action::ProfileCycle(ProfileCycle::PREVIOUS),
        ],
    }
}

pub fn group_of(action: Action, role: Role) -> Group {
    Group::ALL
        .into_iter()
        .find(|g| choices(*g, role).contains(&action))
        .unwrap_or(Group::Special)
}

pub fn choice(action: Action, role: Role) -> String {
    if let Some(key) = mac_key(action, role) {
        return key.name.to_owned();
    }
    match action {
        Action::Key(code @ 0xe0..=0xe7) => {
            format!(
                "{} {}",
                if code < 0xe4 { "Left" } else { "Right" },
                cap(action, role)
            )
        }
        Action::Key(0x4f..=0x52) => describe(action, role),
        Action::Key(_) | Action::Consumer(_) => {
            let cap = cap(action, role);
            if cap.is_empty() {
                describe(action, role)
            } else {
                cap
            }
        }
        _ => describe(action, role),
    }
}

pub fn search(query: &str, role: Role) -> Vec<(Group, Vec<Action>)> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    Group::ALL
        .into_iter()
        .map(|group| {
            let found = choices(group, role)
                .into_iter()
                .filter(|a| {
                    choice(*a, role).to_lowercase().contains(&query)
                        || describe(*a, role).to_lowercase().contains(&query)
                })
                .collect::<Vec<_>>();
            (group, found)
        })
        .filter(|(_, found)| !found.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_offers_something_and_letters_cover_the_alphabet() {
        for group in Group::ALL {
            assert!(!choices(group, Role::Windows).is_empty(), "{group:?}");
        }
        let letters = choices(Group::Letters, Role::Windows);
        assert!(letters.contains(&Action::Key(0x04)) && letters.contains(&Action::Key(0x1d)));
    }

    #[test]
    fn unknown_firmware_functions_are_named_by_number() {
        assert_eq!(cap(Action::Firmware(FirmwareCode(21)), Role::Windows), "FW 21");
        assert!(describe(Action::Firmware(FirmwareCode(21)), Role::Windows).contains("21"));
    }

    #[test]
    fn modifier_caps_follow_the_role_of_the_profile() {
        let left_win = Action::Key(0xe3);
        let right_alt = Action::Key(0xe6);
        assert_eq!(cap(left_win, Role::Windows), "Win");
        assert_eq!(cap(right_alt, Role::Windows), "AltGr");
        assert_eq!(cap(left_win, Role::Mac), "⌘ Cmd");
        assert_eq!(cap(right_alt, Role::Mac), "⌥ Opt");
    }

    #[test]
    fn a_modifier_is_named_with_its_side_in_the_words_of_the_profile() {
        assert_eq!(describe(Action::Key(0xe3), Role::Mac), "Left ⌘ Command");
        assert_eq!(describe(Action::Key(0xe2), Role::Mac), "Left ⌥ Option");
        assert_eq!(describe(Action::Key(0xe3), Role::Windows), "Left Win");
        assert_eq!(describe(Action::Key(0xe6), Role::Windows), "Right AltGr");
        assert_eq!(describe(Action::Key(0xe5), Role::Mac), "Right ⇧ Shift");
    }

    fn names(found: &[(Group, Vec<Action>)]) -> Vec<(Group, Vec<String>)> {
        found
            .iter()
            .map(|(g, actions)| (*g, actions.iter().map(|a| choice(*a, Role::Mac)).collect()))
            .collect()
    }

    #[test]
    fn up_finds_the_arrow_page_up_volume_and_scroll_in_their_groups() {
        assert_eq!(
            names(&search("up", Role::Mac)),
            vec![
                (Group::Navigation, vec!["PgUp".to_owned(), "↑ Up".to_owned()]),
                (Group::Media, vec!["Brightness up".to_owned(), "Vol +".to_owned()]),
                (Group::Mouse, vec!["Scroll up".to_owned()]),
            ]
        );
    }

    #[test]
    fn search_ignores_case_and_surrounding_spaces() {
        assert_eq!(
            search("  VOLUME UP ", Role::Windows),
            search("volume up", Role::Windows)
        );
        assert_eq!(
            search("volume up", Role::Windows),
            vec![(Group::Media, vec![Action::Consumer(ConsumerCode::VOLUME_UP)])]
        );
    }

    #[test]
    fn an_empty_query_finds_nothing() {
        assert!(search("", Role::Mac).is_empty());
        assert!(search("   ", Role::Mac).is_empty());
    }

    #[test]
    fn a_query_that_names_no_key_finds_nothing() {
        assert!(search("qqq", Role::Mac).is_empty());
    }

    #[test]
    fn every_choice_is_found_under_its_own_name() {
        for role in [Role::Windows, Role::Mac] {
            for group in Group::ALL {
                for action in choices(group, role) {
                    let found = search(&choice(action, role), role);
                    assert!(
                        found
                            .iter()
                            .any(|(g, actions)| *g == group && actions.contains(&action)),
                        "{action:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_mac_profile_offers_display_brightness_as_media_and_a_windows_profile_keeps_f14() {
        let down = presets::BRIGHTNESS_DOWN;
        assert_eq!(group_of(down, Role::Mac), Group::Media);
        assert_eq!(choice(down, Role::Mac), "Brightness down");
        assert_eq!(cap(presets::BRIGHTNESS_UP, Role::Mac), "☀ +");
        assert!(!choices(Group::Function, Role::Mac).contains(&down));
        assert_eq!(group_of(down, Role::Windows), Group::Function);
        assert_eq!(choice(down, Role::Windows), "F14");
        assert!(note(down, Role::Mac).is_some() && note(down, Role::Windows).is_none());
    }

    #[test]
    fn a_mac_profile_names_mission_control_and_spotlight_and_says_how_to_set_up_dictation() {
        assert_eq!(describe(presets::MISSION_CONTROL, Role::Mac), "Mission Control");
        assert_eq!(group_of(presets::SPOTLIGHT, Role::Mac), Group::Media);
        assert!(note(presets::DICTATION, Role::Mac).is_some_and(|n| n.contains("Dictation")));
        assert_eq!(describe(presets::MISSION_CONTROL, Role::Windows), "Ctrl+↑ Up");
    }
}
