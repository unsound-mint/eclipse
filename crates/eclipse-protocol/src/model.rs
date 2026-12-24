use crate::layout::Layout;

const WIRED: u16 = 0xe40f;
const WIRELESS: u16 = 0xe410;

pub const PRODUCT_IDS: [u16; 2] = [WIRED, WIRELESS];

#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    pub hardware_name: &'static str,
    pub display_name: &'static str,
    pub product_id: u16,
    pub layout: Layout,
    pub checked: bool,
}

impl Model {
    pub fn find(product_id: u16, product_string: &str) -> Option<&'static Model> {
        MODELS
            .iter()
            .find(|model| model.product_id == product_id && model.hardware_name == product_string)
    }
}

const fn model(
    hardware_name: &'static str,
    display_name: &'static str,
    product_id: u16,
    layout: Layout,
) -> Model {
    Model {
        hardware_name,
        display_name,
        product_id,
        layout,
        checked: false,
    }
}

pub static MODELS: [Model; 31] = [
    Model {
        checked: true,
        ..model("DPKB_ONIONITE_87_ANSI_BL", "Onionite V2", WIRED, Layout::Ansi87)
    },
    model(
        "ALU87A Onionite V2 Stealth",
        "Onionite V2 Stealth",
        WIRED,
        Layout::Ansi87,
    ),
    model("DPKB_ONIONITE_87_ANSI", "Onionite 87 ANSI", WIRED, Layout::Ansi87),
    model(
        "DPKB_ONIONITE_87_ANSI.",
        "Onionite 87 ANSI",
        WIRED,
        Layout::Ansi87,
    ),
    model(
        "DPKB_ONIONITE_87._ANSI",
        "Onionite 87 ANSI",
        WIRED,
        Layout::Ansi87,
    ),
    model(
        "DPKB_ONIONITE_87_ANSI_WL",
        "Onionite 87 ANSI wireless",
        WIRELESS,
        Layout::Ansi87,
    ),
    model(
        "DPKB_ONIONITE_87._ANSI_WL",
        "Onionite 87 ANSI wireless",
        WIRELESS,
        Layout::Ansi87,
    ),
    model(
        "DPKB_ONIONITE_87_ANSI_WL..",
        "Onionite 87 ANSI wireless",
        WIRELESS,
        Layout::Ansi87,
    ),
    model(
        "DPKB_ONIONITE_87_ANSI_BL_WL",
        "Onionite 87 ANSI BL wireless",
        WIRELESS,
        Layout::Ansi87,
    ),
    model("DPKB_VIOLET_87_ANSI", "Violet 87 ANSI", WIRED, Layout::Ansi87),
    model(
        "DPKB_VIOLET_87_ANSI_UA",
        "Violet 87 ANSI UA",
        WIRED,
        Layout::Ansi87,
    ),
    model("DPKB_VIOLET_87_ISO", "Violet 87 ISO", WIRED, Layout::Iso87),
    model("DPKB_MIDNIGHT_87_ANSI", "Midnight 87 ANSI", WIRED, Layout::Ansi87),
    model(
        "DPKB_MIDNIGHT_87_ANSI_UA",
        "Midnight 87 ANSI UA",
        WIRED,
        Layout::Ansi87,
    ),
    model("DPKB_MIDNIGHT_87_ISO", "Midnight 87 ISO", WIRED, Layout::Iso87),
    model("DPKB_DAYLIGHT_87_ANSI", "Daylight 87 ANSI", WIRED, Layout::Ansi87),
    model(
        "DPKB_DAYLIGHT_87_ANSI_UA",
        "Daylight 87 ANSI UA",
        WIRED,
        Layout::Ansi87,
    ),
    model("DPKB_DAYLIGHT_87_ISO", "Daylight 87 ISO", WIRED, Layout::Iso87),
    model("DPKB_BUSHIDO_87_ANSI", "Bushido 87 ANSI", WIRED, Layout::Ansi87),
    model(
        "DPKB_BUSHIDO_87_ANSI_UA",
        "Bushido 87 ANSI UA",
        WIRED,
        Layout::Ansi87,
    ),
    model("DPKB_BUSHIDO_87_ISO", "Bushido 87 ISO", WIRED, Layout::Iso87),
    model(
        "DPKB_BUSHIDO_87_ISO_FR",
        "Bushido 87 ISO FR",
        WIRED,
        Layout::Iso87,
    ),
    model(
        "DPKB_CELESTIAL_87_ANSI",
        "Celestial 87 ANSI",
        WIRED,
        Layout::Ansi87,
    ),
    model(
        "DPKB_CELESTIAL_87_ANSI_UA",
        "Celestial 87 ANSI UA",
        WIRED,
        Layout::Ansi87,
    ),
    model("DPKB_CELESTIAL_87_ISO", "Celestial 87 ISO", WIRED, Layout::Iso87),
    model("DPKB_DELTA_87_ANSI", "Delta 87 ANSI", WIRED, Layout::Ansi87),
    model("DPKB_DELTA_87._ANSI", "Delta 87 ANSI", WIRED, Layout::Ansi87),
    model("DPKB_FUJI_87_ANSI", "Fuji 87 ANSI", WIRED, Layout::Ansi87),
    Model {
        checked: true,
        ..model("DPKB_FUJI_87_ANSI_UA", "Fuji 87 ANSI UA", WIRED, Layout::Ansi87)
    },
    model("DPKB_FUJI_87_ISO", "Fuji 87 ISO", WIRED, Layout::Iso87),
    model("DPKB_FUJI_87_ISO_FR", "Fuji 87 ISO FR", WIRED, Layout::Iso87),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hardware_name_names_one_model() {
        for (i, a) in MODELS.iter().enumerate() {
            for b in &MODELS[i + 1..] {
                assert_ne!(a.hardware_name, b.hardware_name);
            }
        }
    }

    #[test]
    fn a_hardware_name_with_iso_has_the_iso_layout() {
        for model in &MODELS {
            let iso = model.hardware_name.contains("ISO");
            assert_eq!(model.layout == Layout::Iso87, iso, "{}", model.hardware_name);
        }
    }
}
