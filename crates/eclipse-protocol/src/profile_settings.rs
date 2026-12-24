use crate::lighting::{Direction, Effect, LINEAR, Lighting, MAX_LEVEL, ROTARY, Rgb};
use crate::per_key::ColourSlot;
use crate::request::{PAYLOAD_LEN, Profile};

const EFFECT: usize = 8;
const BRIGHTNESS: usize = 9;
const SPEED: usize = 23;
const MULTICOLOR: usize = 37;
const LINEAR_DIRECTION: usize = 51;
const PER_KEY_SLOT: usize = 52;
const RED: usize = 58;
const GREEN: usize = 66;
const BLUE: usize = 74;
const BREATHING_FLAG: usize = 82;
const ROTARY_DIRECTION: usize = 83;
const DEBOUNCE: usize = 85;
const MULTICOLOR_ON: u8 = 8;
const SPEED_BASE: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSettings {
    bytes: [u8; PAYLOAD_LEN],
}

impl ProfileSettings {
    pub fn from_reply(bytes: [u8; PAYLOAD_LEN]) -> Self {
        Self { bytes }
    }

    pub fn profile_number(&self) -> u8 {
        self.bytes[1]
    }

    pub(crate) fn stored_in(&self, profile: Profile) -> ProfileSettings {
        let mut bytes = self.bytes;
        bytes[1] = profile.number();
        ProfileSettings { bytes }
    }

    pub fn lighting(&self) -> Lighting {
        let wire = self.bytes[EFFECT];
        let effect = Effect::from_wire(wire).unwrap_or(Effect::WAVE);
        let e = usize::from(effect.wire());
        let direction = match effect {
            Effect::WAVE => LINEAR.get(usize::from(self.bytes[LINEAR_DIRECTION])).copied(),
            Effect::SPIRAL => ROTARY.get(usize::from(self.bytes[ROTARY_DIRECTION])).copied(),
            _ => None,
        };
        if effect == Effect::PER_KEY {
            return Lighting {
                effect,
                brightness: self.bytes[BRIGHTNESS + e].min(MAX_LEVEL),
                speed: MAX_LEVEL / 2,
                direction: None,
                rainbow: false,
                color: self.color(0),
            };
        }
        Lighting {
            effect,
            brightness: self.bytes[BRIGHTNESS + e].min(MAX_LEVEL),
            speed: SPEED_BASE.saturating_sub(self.bytes[SPEED + e]).min(MAX_LEVEL),
            direction,
            rainbow: self.bytes[MULTICOLOR + e] == MULTICOLOR_ON,
            color: self.color(self.color_in_use(effect)),
        }
    }

    fn color_in_use(&self, effect: Effect) -> u8 {
        let index = self.bytes[MULTICOLOR + usize::from(effect.wire())];
        if index >= MULTICOLOR_ON { 0 } else { index }
    }

    fn color(&self, index: u8) -> Rgb {
        let i = usize::from(index);
        Rgb::new(self.bytes[RED + i], self.bytes[GREEN + i], self.bytes[BLUE + i])
    }

    pub fn colour_slot(&self) -> Option<ColourSlot> {
        if self.bytes[EFFECT] != Effect::PER_KEY.wire() {
            return None;
        }
        ColourSlot::new(self.bytes[PER_KEY_SLOT])
    }

    pub fn with_per_key(&self, slot: ColourSlot) -> ProfileSettings {
        let mut bytes = self.bytes;
        bytes[EFFECT] = Effect::PER_KEY.wire();
        bytes[PER_KEY_SLOT] = slot.number();
        ProfileSettings { bytes }
    }

    pub fn with_lighting(&self, lighting: &Lighting, debounce: u8) -> ProfileSettings {
        let mut bytes = self.bytes;
        let e = usize::from(lighting.effect.wire());
        bytes[EFFECT] = lighting.effect.wire();
        bytes[BRIGHTNESS + e] = lighting.brightness.min(MAX_LEVEL);
        bytes[BREATHING_FLAG] = if lighting.effect == Effect::BREATHING {
            0
        } else {
            MULTICOLOR_ON
        };
        bytes[DEBOUNCE] = debounce;
        if lighting.effect == Effect::PER_KEY {
            bytes[PER_KEY_SLOT] = ColourSlot::new(bytes[PER_KEY_SLOT])
                .unwrap_or(ColourSlot::ALL[0])
                .number();
            return ProfileSettings { bytes };
        }
        bytes[PER_KEY_SLOT] = 0;
        bytes[SPEED + e] = SPEED_BASE - lighting.speed.min(MAX_LEVEL);
        let in_use = self.color_in_use(lighting.effect);
        let index = if !lighting.rainbow && self.color(in_use) == lighting.color {
            in_use
        } else {
            0
        };
        bytes[MULTICOLOR + e] = if lighting.rainbow { MULTICOLOR_ON } else { index };
        match lighting.direction {
            Some(d @ (Direction::Clockwise | Direction::CounterClockwise)) => {
                bytes[ROTARY_DIRECTION] = position(&ROTARY, d);
            }
            Some(d) => bytes[LINEAR_DIRECTION] = position(&LINEAR, d),
            None => {}
        }
        let i = usize::from(index);
        bytes[RED + i] = lighting.color.r;
        bytes[GREEN + i] = lighting.color.g;
        bytes[BLUE + i] = lighting.color.b;
        ProfileSettings { bytes }
    }

    pub fn write_payload(&self) -> [u8; PAYLOAD_LEN] {
        let mut payload = self.bytes;
        payload[0] = 0x02;
        payload
    }
}

fn position(directions: &[Direction], direction: Direction) -> u8 {
    directions
        .iter()
        .position(|d| *d == direction)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(0)
}
