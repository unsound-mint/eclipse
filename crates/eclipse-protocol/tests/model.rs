use eclipse_protocol::{Layout, MODELS, Model, PRODUCT_IDS};

const WIRED: u16 = 0xe40f;

#[test]
fn the_fixture_keyboard_is_the_checked_onionite_v2() {
    let model = Model::find(WIRED, "DPKB_ONIONITE_87_ANSI_BL").unwrap_or_else(|| panic!("a known model"));
    assert_eq!(model.display_name, "Onionite V2");
    assert_eq!(model.layout, Layout::Ansi87);
    assert!(model.checked);
}

#[test]
fn another_model_of_the_family_is_found_but_not_checked() {
    let model = Model::find(WIRED, "ALU87A Onionite V2 Stealth").unwrap_or_else(|| panic!("a known model"));
    assert_eq!(model.layout, Layout::Ansi87);
    assert!(!model.checked);
}

#[test]
fn an_iso_model_has_the_iso_layout() {
    let model = Model::find(WIRED, "DPKB_FUJI_87_ISO_FR").unwrap_or_else(|| panic!("a known model"));
    assert_eq!(model.layout, Layout::Iso87);
    assert!(!model.checked);
}

#[test]
fn the_product_string_must_match_exactly() {
    assert_eq!(Model::find(WIRED, "DPKB_ONIONITE_87_ANSI_BL "), None);
    assert_eq!(Model::find(WIRED, "dpkb_onionite_87_ansi_bl"), None);
    assert_eq!(Model::find(WIRED, "USB KEYBOARD"), None);
}

#[test]
fn a_known_name_on_the_other_product_is_not_found() {
    assert_eq!(Model::find(0xe410, "DPKB_ONIONITE_87_ANSI_BL"), None);
}

#[test]
fn only_keyboards_with_a_recording_are_checked() {
    let checked: Vec<&str> = MODELS
        .iter()
        .filter(|m| m.checked)
        .map(|m| m.hardware_name)
        .collect();
    assert_eq!(checked, ["DPKB_ONIONITE_87_ANSI_BL", "DPKB_FUJI_87_ANSI_UA"]);
    assert!(MODELS.iter().all(|m| PRODUCT_IDS.contains(&m.product_id)));
}
