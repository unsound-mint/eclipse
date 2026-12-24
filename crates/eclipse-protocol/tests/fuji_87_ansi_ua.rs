use eclipse_protocol::{
    Action, Direction, Effect, Layer, Lighting, Profile, ProfileSettings, Recording, Reply, Request, Rgb,
    factory_keymap, key_by_id,
};

const FIXTURE: &str = include_str!("fixtures/fuji-87-ansi-ua.replies");

fn reply(request: &Request) -> Reply {
    Recording::parse(FIXTURE)
        .unwrap_or_else(|e| panic!("fixture: {e}"))
        .reply(request)
        .unwrap_or_else(|| panic!("no reply to {request:?}"))
}

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

#[test]
fn the_keyboard_reports_its_identity_and_firmware() {
    let version = reply(&Request::ReadVersion).version();
    assert_eq!(
        (version.vendor_id, version.product_id, version.firmware),
        (0x342d, 0xe40f, 0x2028)
    );
}

#[test]
fn every_untouched_layer_matches_the_onionites_factory_keymap() {
    for profile in Profile::ALL {
        for layer in Layer::ALL {
            let keymap = reply(&Request::ReadKeymap(profile, layer)).keymap();
            assert_eq!(factory_keymap(layer, &keymap), keymap, "{profile:?} {layer:?}");
        }
    }
}

#[test]
fn remapping_one_key_changes_only_its_slot() {
    let before = reply(&Request::ReadKeymap(profile(2), Layer::Base)).keymap();
    let pause = key_by_id("Pause").unwrap_or_else(|| panic!("no Pause key")).slot;
    let mut after = before.clone();
    assert!(after.set(pause, Action::Key(0x68)));
    assert_eq!(after.changed_slots(&before), vec![pause]);
    assert_eq!(after.action(pause), Some(Action::Key(0x68)));
}

#[test]
fn lighting_reads_the_stored_color_the_effect_points_at() {
    let wave = reply(&Request::ReadSettings(profile(3))).profile_settings();
    assert_eq!(
        wave.lighting(),
        Lighting {
            effect: Effect::WAVE,
            brightness: 4,
            speed: 3,
            direction: Some(Direction::Right),
            rainbow: false,
            color: Rgb::new(255, 255, 255),
        }
    );
    let cycle = reply(&Request::ReadSettings(profile(2))).profile_settings();
    assert_eq!(cycle.lighting().color, Rgb::new(255, 165, 0));
}

#[test]
fn rewriting_unchanged_lighting_keeps_every_byte() {
    for profile in Profile::ALL {
        let recorded = reply(&Request::ReadSettings(profile));
        let settings = recorded.profile_settings();
        let mut expected = *recorded.as_bytes();
        expected[0] = 0x02;
        let rewritten = settings.with_lighting(&settings.lighting(), expected[85]);
        assert_eq!(rewritten.write_payload(), expected, "{profile:?}");
    }
}

#[test]
fn changing_the_brightness_keeps_the_color_in_use() {
    let settings = reply(&Request::ReadSettings(profile(3))).profile_settings();
    let mut expected = settings.write_payload();
    let dimmed = Lighting {
        brightness: 3,
        ..settings.lighting()
    };
    expected[9] = 3;
    assert_eq!(
        settings.with_lighting(&dimmed, expected[85]).write_payload(),
        expected
    );
}

#[test]
fn a_new_color_goes_first_in_the_list() {
    let settings = reply(&Request::ReadSettings(profile(3))).profile_settings();
    let mut expected = settings.write_payload();
    let picked = Lighting {
        color: Rgb::new(10, 20, 30),
        ..settings.lighting()
    };
    expected[37] = 0;
    (expected[58], expected[66], expected[74]) = (10, 20, 30);
    let written = settings.with_lighting(&picked, expected[85]);
    assert_eq!(written.write_payload(), expected);
    assert_eq!(written.lighting(), picked);
}

#[test]
fn a_per_key_profile_does_not_take_the_wave_direction_for_a_color() {
    let mut bytes = *reply(&Request::ReadSettings(profile(3))).as_bytes();
    bytes[8] = Effect::PER_KEY.wire();
    bytes[51] = 1;
    let settings = ProfileSettings::from_reply(bytes);
    assert_eq!(settings.lighting().color, Rgb::new(255, 0, 0));
}
