use eclipse_protocol::{
    Action, ColourSlot, Direction, Effect, FirmwareCode, Layer, Lighting, Profile, Recording, Reply,
    ReplyError, Request, Rgb, factory_keymap, key_by_id,
};

const FIXTURE: &str = include_str!("fixtures/onionite-87-ansi-bl.replies");

fn recorded(name: &str) -> Reply {
    Recording::parse(FIXTURE)
        .unwrap_or_else(|e| panic!("fixture: {e}"))
        .get(name)
        .cloned()
        .unwrap_or_else(|| panic!("no reply named {name}"))
}

fn reply(name: &str, request: &Request) -> Reply {
    recorded(name)
        .answering(request)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn slot(id: &str) -> usize {
    key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
}

#[test]
fn the_keyboard_reports_its_identity_and_firmware() {
    let version = reply("ver", &Request::ReadVersion).version();
    assert_eq!(
        (version.vendor_id, version.product_id, version.firmware),
        (0x342d, 0xe40f, 0x2028)
    );
}

#[test]
fn the_active_profile_is_numbered_from_one() {
    assert_eq!(
        reply("cur", &Request::ReadActiveProfile).active_profile(),
        Some(profile(2))
    );
}

#[test]
fn the_active_profile_is_the_number_that_selecting_it_sends() {
    let mut lit_with_profile_3s_wave = [0u8; 256];
    lit_with_profile_3s_wave[..6].copy_from_slice(&[0x07, 0x81, 0x03, 0x00, 0x00, 0x68]);
    let active = Reply::from_report(&lit_with_profile_3s_wave)
        .and_then(|r| r.answering(&Request::ReadActiveProfile))
        .map(|r| r.active_profile());
    assert_eq!(active, Ok(Some(profile(3))));
    assert_eq!(Request::SelectProfile(profile(3)).encode()[1], 0x03);
}

#[test]
fn timing_carries_the_debounce() {
    assert_eq!(reply("time", &Request::ReadTiming).timing().debounce_ms, 5);
}

#[test]
fn the_base_layer_maps_each_key_to_itself() {
    let keymap = reply("p1k1", &Request::ReadKeymap(profile(1), Layer::Base)).keymap();
    assert_eq!(keymap.action(slot("KeyA")), Some(Action::Key(0x04)));
    assert_eq!(keymap.action(slot("AltRight")), Some(Action::Key(0xe6)));
    assert_eq!(keymap.action(slot("MetaLeft")), Some(Action::Key(0xe3)));
    assert_eq!(
        keymap.action(slot("Fn")),
        Some(Action::Firmware(FirmwareCode::FN))
    );
}

#[test]
fn fn_w_and_fn_m_switch_the_firmware_mode() {
    let keymap = reply("p2k2", &Request::ReadKeymap(profile(2), Layer::Fn)).keymap();
    assert_eq!(
        keymap.action(slot("KeyW")),
        Some(Action::Firmware(FirmwareCode::WINDOWS_MODE))
    );
    assert_eq!(
        keymap.action(slot("KeyM")),
        Some(Action::Firmware(FirmwareCode::MAC_MODE))
    );
}

#[test]
fn writing_back_an_unchanged_keymap_sends_the_bytes_it_read() {
    let request = Request::ReadKeymap(profile(3), Layer::Base);
    let keymap = reply("p3k1", &request).keymap();
    let payload = Request::WriteKeymap(profile(3), Layer::Base, Box::new(keymap.clone())).encode();
    assert_eq!(&payload[..3], &[0x03, 3, 1]);
    assert_eq!(&payload[7..], keymap.as_bytes());
}

#[test]
fn remapping_one_key_changes_only_its_slot() {
    let before = reply("p1k1", &Request::ReadKeymap(profile(1), Layer::Base)).keymap();
    let mut after = before.clone();
    assert!(after.set(slot("AltLeft"), Action::Key(0xe3)));
    assert_eq!(after.changed_slots(&before), vec![slot("AltLeft")]);
    assert_eq!(after.action(slot("AltLeft")), Some(Action::Key(0xe3)));
}

#[test]
fn lighting_reads_effect_levels_and_colors() {
    let settings = reply("p3", &Request::ReadSettings(profile(3))).profile_settings();
    assert_eq!(
        settings.lighting(),
        Lighting {
            effect: Effect::WAVE,
            brightness: 4,
            speed: 3,
            direction: Some(Direction::Right),
            rainbow: true,
            color: Rgb::new(255, 0, 0),
        }
    );
}

#[test]
fn rewriting_unchanged_lighting_keeps_every_byte() {
    let settings = reply("p1", &Request::ReadSettings(profile(1))).profile_settings();
    let rewritten = settings.with_lighting(&settings.lighting(), 5);
    let mut expected = recorded("p1").as_bytes().to_vec();
    expected[0] = 0x02;
    assert_eq!(rewritten.write_payload().to_vec(), expected);
}

#[test]
fn choosing_a_solid_color_turns_rainbow_off_for_that_effect() {
    let settings = reply("p3", &Request::ReadSettings(profile(3))).profile_settings();
    let solid = Lighting {
        effect: Effect::SOLID,
        rainbow: false,
        color: Rgb::new(10, 20, 30),
        direction: None,
        ..settings.lighting()
    };
    let written = settings.with_lighting(&solid, 5);
    assert_eq!(written.lighting(), solid);
}

#[test]
fn a_reply_to_another_command_is_refused() {
    let err = recorded("p1k1").answering(&Request::ReadVersion);
    assert_eq!(
        err,
        Err(ReplyError::WrongEcho {
            expected: 0x88,
            got: 0x83
        })
    );
}

#[test]
fn a_reply_for_another_layer_is_refused() {
    let err = recorded("p1k1").answering(&Request::ReadKeymap(profile(1), Layer::Fn));
    assert!(matches!(err, Err(ReplyError::WrongTarget { .. })));
}

#[test]
fn an_untouched_keyboard_matches_the_factory_keymap() {
    let base = reply("p2k1", &Request::ReadKeymap(profile(2), Layer::Base)).keymap();
    let fn_layer = reply("p2k2", &Request::ReadKeymap(profile(2), Layer::Fn)).keymap();
    assert_eq!(factory_keymap(Layer::Base, &base), base);
    assert_eq!(factory_keymap(Layer::Fn, &fn_layer), fn_layer);
}

#[test]
fn no_recorded_profile_uses_per_key_colours() {
    for n in 1..=3 {
        let settings = reply(&format!("p{n}"), &Request::ReadSettings(profile(n))).profile_settings();
        assert_eq!(settings.colour_slot(), None, "profile {n}");
    }
}

#[test]
fn a_per_key_profile_names_its_colour_slot_in_byte_fifty_two() {
    let settings = reply("p2", &Request::ReadSettings(profile(2))).profile_settings();
    let slot = ColourSlot::new(3).unwrap_or_else(|| panic!("colour slot 3"));

    let per_key = settings.with_per_key(slot);

    assert_eq!(per_key.colour_slot(), Some(slot));
    assert_eq!(per_key.lighting().effect, Effect::PER_KEY);
    let payload = per_key.write_payload();
    assert_eq!((payload[8], payload[52]), (14, 3));
    let mut untouched = settings.write_payload();
    untouched[8] = 14;
    untouched[52] = 3;
    assert_eq!(payload, untouched);

    let solid = Lighting {
        effect: Effect::SOLID,
        ..per_key.lighting()
    };
    assert_eq!(per_key.with_lighting(&solid, 5).colour_slot(), None);
}

#[test]
fn choosing_per_key_names_a_design_and_leaves_the_bytes_it_shares_with_wave() {
    let settings = reply("p2", &Request::ReadSettings(profile(2))).profile_settings();
    let mut expected = settings.write_payload();
    let per_key = Lighting {
        effect: Effect::PER_KEY,
        brightness: 3,
        ..settings.lighting()
    };
    let written = settings.with_lighting(&per_key, expected[85]);
    (expected[8], expected[23], expected[52], expected[82]) = (14, 3, 1, 8);
    assert_eq!(written.write_payload(), expected);
    assert_eq!(written.colour_slot(), ColourSlot::new(1));
}
