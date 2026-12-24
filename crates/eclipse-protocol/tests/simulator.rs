use eclipse_protocol::{
    Action, ColourSlot, Effect, Layer, Lighting, Macro, MacroEvent, MacroId, MacroKey, PerKeyChunk,
    PerKeyColours, Profile, Recording, RepeatCount, RepeatMode, RepeatModes, Reply, Request, Rgb, SLOTS,
    Simulator, SnapTap, SnapTapPair, Timing, key_by_id, usage_by_id,
};

const FIXTURE: &str = include_str!("fixtures/onionite-87-ansi-bl.replies");

fn fixture() -> Recording {
    Recording::parse(FIXTURE).unwrap_or_else(|e| panic!("fixture: {e}"))
}

fn simulator() -> Simulator {
    Simulator::from_recording(&fixture()).unwrap_or_else(|| panic!("the fixture holds every read"))
}

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn slot(id: &str) -> usize {
    key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
}

fn ask(simulator: &mut Simulator, request: &Request) -> eclipse_protocol::Reply {
    simulator
        .answer(request)
        .answering(request)
        .unwrap_or_else(|e| panic!("{request:?}: {e}"))
}

#[test]
fn a_fresh_keyboard_answers_every_read_with_the_recorded_bytes() {
    let recording = fixture();
    let mut simulator = simulator();
    for (name, request) in Recording::reads() {
        assert_eq!(Some(&simulator.answer(&request)), recording.get(&name), "{name}");
    }
}

#[test]
fn a_base_layer_write_is_kept_only_once_the_fn_layer_is_written_after_it() {
    let mut simulator = simulator();
    let read = Request::ReadKeymap(profile(1), Layer::Base);
    let factory = ask(&mut simulator, &read).keymap();
    let fn_layer = ask(&mut simulator, &Request::ReadKeymap(profile(1), Layer::Fn)).keymap();
    let mut keymap = factory.clone();
    assert!(keymap.set(slot("AltLeft"), Action::Key(0xe3)));
    ask(
        &mut simulator,
        &Request::WriteKeymap(profile(1), Layer::Base, Box::new(keymap.clone())),
    );
    assert_eq!(ask(&mut simulator, &read).keymap(), factory);
    ask(
        &mut simulator,
        &Request::WriteKeymap(profile(1), Layer::Fn, Box::new(fn_layer)),
    );
    assert_eq!(ask(&mut simulator, &read).keymap(), keymap);
}

#[test]
fn a_keymap_write_leaves_the_other_layers_alone() {
    let recording = fixture();
    let mut simulator = simulator();
    let mut keymap = ask(&mut simulator, &Request::ReadKeymap(profile(2), Layer::Fn)).keymap();
    assert!(keymap.set(slot("KeyQ"), Action::Key(0x04)));
    ask(
        &mut simulator,
        &Request::WriteKeymap(profile(2), Layer::Fn, Box::new(keymap)),
    );
    for name in ["p2k1", "p1k2", "p3k2"] {
        let (_, request) = Recording::reads()
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is a read"));
        assert_eq!(Some(&simulator.answer(&request)), recording.get(name), "{name}");
    }
}

#[test]
fn selecting_a_profile_makes_it_active() {
    let mut simulator = simulator();
    assert_eq!(
        ask(&mut simulator, &Request::ReadActiveProfile).active_profile(),
        Some(profile(2))
    );
    ask(&mut simulator, &Request::SelectProfile(profile(1)));
    assert_eq!(
        ask(&mut simulator, &Request::ReadActiveProfile).active_profile(),
        Some(profile(1))
    );
}

#[test]
fn written_lighting_is_read_back_as_the_payload_behind_the_echo() {
    let mut simulator = simulator();
    let read = Request::ReadSettings(profile(2));
    let settings = ask(&mut simulator, &read).profile_settings();
    let solid = Lighting {
        effect: Effect::SOLID,
        rainbow: false,
        color: Rgb::new(10, 20, 30),
        direction: None,
        ..settings.lighting()
    };
    let written = settings.with_lighting(&solid, 5);
    ask(&mut simulator, &Request::WriteSettings(Box::new(written.clone())));
    let stored = ask(&mut simulator, &read);
    let mut expected = written.write_payload();
    expected[0] = 0x82;
    assert_eq!(stored.as_bytes(), &expected);
    assert_eq!(stored.profile_settings().lighting(), solid);
}

#[test]
fn written_settings_land_in_the_active_profile_whatever_number_they_carry() {
    let mut simulator = simulator();
    let before = ask(&mut simulator, &Request::ReadSettings(profile(1))).profile_settings();
    let solid = Lighting {
        effect: Effect::SOLID,
        rainbow: false,
        color: Rgb::new(10, 20, 30),
        direction: None,
        ..before.lighting()
    };
    let numbered_1 = before.with_lighting(&solid, 5);
    assert_eq!(
        ask(&mut simulator, &Request::ReadActiveProfile).active_profile(),
        Some(profile(2))
    );
    ask(&mut simulator, &Request::WriteSettings(Box::new(numbered_1)));
    let stored = |simulator: &mut Simulator, n: u8| {
        ask(simulator, &Request::ReadSettings(profile(n))).profile_settings()
    };
    assert_eq!(stored(&mut simulator, 1), before);
    let landed = stored(&mut simulator, 2);
    assert_eq!(landed.lighting(), solid);
    assert_eq!(landed.profile_number(), 2);
}

fn colour_slot(n: u8) -> ColourSlot {
    ColourSlot::new(n).unwrap_or_else(|| panic!("colour slot {n}"))
}

fn macro_id(n: u8) -> MacroId {
    MacroId::new(n).unwrap_or_else(|| panic!("macro {n}"))
}

fn usage(id: &str) -> eclipse_protocol::Usage {
    *usage_by_id(id).unwrap_or_else(|| panic!("usage {id}"))
}

fn read_colours(simulator: &mut Simulator, n: u8, colour: u8) -> PerKeyColours {
    let [first, second] = PerKeyChunk::ALL.map(|chunk| {
        ask(
            simulator,
            &Request::ReadPerKeyColours(profile(n), colour_slot(colour), chunk),
        )
    });
    Reply::per_key_colours(&first, &second)
}

fn read_macro(simulator: &mut Simulator, n: u8) -> Macro {
    ask(simulator, &Request::ReadMacro(macro_id(n)))
        .macro_contents()
        .unwrap_or_else(|e| panic!("macro {n}: {e}"))
}

fn read_repeat_modes(simulator: &mut Simulator, n: u8, layer: Layer) -> RepeatModes {
    ask(simulator, &Request::ReadRepeatModes(profile(n), layer))
        .repeat_modes()
        .unwrap_or_else(|e| panic!("repeat modes: {e}"))
}

fn read_snap_tap(simulator: &mut Simulator, n: u8) -> SnapTap {
    ask(simulator, &Request::ReadSnapTap(profile(n)))
        .snap_tap()
        .unwrap_or_else(|e| panic!("snap tap: {e}"))
}

fn space_in(colour: Rgb) -> PerKeyColours {
    let mut colours = PerKeyColours::default();
    assert!(colours.set(slot("Space"), colour));
    colours
}

fn write_colours(simulator: &mut Simulator, n: u8, colour: u8, colours: &PerKeyColours) {
    for chunk in PerKeyChunk::ALL {
        ask(
            simulator,
            &Request::WritePerKeyColours(profile(n), colour_slot(colour), chunk, Box::new(colours.clone())),
        );
    }
}

#[test]
fn a_keyboard_without_recorded_extras_answers_with_their_empty_state() {
    let mut simulator = simulator();
    assert_eq!(read_colours(&mut simulator, 1, 1), PerKeyColours::default());
    assert_eq!(read_macro(&mut simulator, 1).events(), &[]);
    assert_eq!(
        read_repeat_modes(&mut simulator, 2, Layer::Fn),
        RepeatModes::new([RepeatMode::Once; SLOTS])
    );
    let snap_tap = read_snap_tap(&mut simulator, 3);
    assert!(!snap_tap.enabled());
    assert_eq!(snap_tap.pairs(), &[]);
}

#[test]
fn written_per_key_colours_are_read_back_for_their_profile_and_colour_slot_only() {
    let mut simulator = simulator();
    let colours = space_in(Rgb::new(0xff, 0x80, 0x01));
    write_colours(&mut simulator, 2, 3, &colours);

    assert_eq!(read_colours(&mut simulator, 2, 3), colours);
    assert_eq!(read_colours(&mut simulator, 2, 4), PerKeyColours::default());
    assert_eq!(read_colours(&mut simulator, 1, 3), PerKeyColours::default());
}

#[test]
fn each_per_key_chunk_is_stored_on_its_own() {
    let mut simulator = simulator();
    ask(
        &mut simulator,
        &Request::WritePerKeyColours(
            profile(1),
            colour_slot(1),
            PerKeyChunk::First,
            Box::new(space_in(Rgb::new(10, 20, 30))),
        ),
    );
    assert_eq!(read_colours(&mut simulator, 1, 1), space_in(Rgb::new(10, 20, 0)));
}

#[test]
fn a_written_macro_is_read_back() {
    let mut simulator = simulator();
    let press = |key: &str, pressed: bool, delay_ms: u16| MacroEvent {
        key: MacroKey::Key(usage(key)),
        pressed,
        delay_ms,
    };
    let written =
        Macro::new(vec![press("KeyA", true, 0), press("KeyA", false, 40)]).unwrap_or_else(|e| panic!("{e}"));
    ask(&mut simulator, &Request::WriteMacro(macro_id(6), written.clone()));

    assert_eq!(read_macro(&mut simulator, 6), written);
    assert_eq!(read_macro(&mut simulator, 5).events(), &[]);
}

#[test]
fn written_repeat_modes_are_read_back_for_their_layer_only() {
    let mut simulator = simulator();
    let mut modes = RepeatModes::new([RepeatMode::Once; SLOTS]);
    let twice = RepeatCount::new(2).unwrap_or_else(|| panic!("repeat 2"));
    assert!(modes.set(slot("KeyQ"), RepeatMode::Times(twice)));
    assert!(modes.set(slot("KeyE"), RepeatMode::WhileHeld));
    ask(
        &mut simulator,
        &Request::WriteRepeatModes(profile(1), Layer::Fn, Box::new(modes.clone())),
    );

    assert_eq!(read_repeat_modes(&mut simulator, 1, Layer::Fn), modes);
    assert_eq!(
        read_repeat_modes(&mut simulator, 1, Layer::Base),
        RepeatModes::new([RepeatMode::Once; SLOTS])
    );
}

#[test]
fn written_snap_tap_is_read_back() {
    let mut simulator = simulator();
    let pair = SnapTapPair {
        kind: 1,
        first: usage("KeyA"),
        second: usage("KeyD"),
    };
    let written = SnapTap::new(true, vec![pair]).unwrap_or_else(|e| panic!("{e}"));
    ask(
        &mut simulator,
        &Request::WriteSnapTap(profile(2), written.clone()),
    );

    assert_eq!(read_snap_tap(&mut simulator, 2), written);
    assert!(!read_snap_tap(&mut simulator, 1).enabled());
}

#[test]
fn written_timing_is_read_back() {
    let mut simulator = simulator();
    let timing = Timing {
        sleep_minutes: 10,
        debounce_ms: 8,
    };
    ask(&mut simulator, &Request::WriteTiming(timing));
    assert_eq!(ask(&mut simulator, &Request::ReadTiming).timing(), timing);
}

#[test]
fn recorded_extras_are_answered_with_the_recorded_bytes() {
    let mut recording = fixture();
    let read = Request::ReadPerKeyColours(profile(1), colour_slot(2), PerKeyChunk::Second);
    let mut report = vec![eclipse_protocol::REPORT_ID];
    report.extend_from_slice(&read.encode());
    report[1 + 7 + slot("Space")] = 0xee;
    report[1 + 200] = 0x42;
    let recorded = Reply::from_report(&report).unwrap_or_else(|e| panic!("{e}"));
    recording.push("p1c2x2", recorded.clone());
    let mut simulator =
        Simulator::from_recording(&recording).unwrap_or_else(|| panic!("the recording holds every read"));

    assert_eq!(simulator.answer(&read), recorded);
    assert_eq!(
        read_colours(&mut simulator, 1, 2).colour(slot("Space")),
        Some(Rgb::new(0, 0, 0xee))
    );
}
