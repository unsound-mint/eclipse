#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Right,
    Left,
    Down,
    Up,
    Clockwise,
    CounterClockwise,
}

impl Direction {
    pub fn label(self) -> &'static str {
        match self {
            Direction::Right => "Right",
            Direction::Left => "Left",
            Direction::Down => "Down",
            Direction::Up => "Up",
            Direction::Clockwise => "Clockwise",
            Direction::CounterClockwise => "Counter-clockwise",
        }
    }
}

pub(crate) const LINEAR: [Direction; 4] = [Direction::Right, Direction::Left, Direction::Down, Direction::Up];
pub(crate) const ROTARY: [Direction; 2] = [Direction::Clockwise, Direction::CounterClockwise];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Effect(u8);

impl Effect {
    pub const WAVE: Effect = Effect(0);
    pub const COLOR_CYCLE: Effect = Effect(1);
    pub const RANDOM: Effect = Effect(2);
    pub const BREATHING: Effect = Effect(3);
    pub const FOOTPRINT: Effect = Effect(4);
    pub const SOLID: Effect = Effect(5);
    pub const SPIRAL: Effect = Effect(6);
    pub const STAR: Effect = Effect(7);
    pub const RIVER: Effect = Effect(8);
    pub const RIPPLES: Effect = Effect(9);
    pub const TRIGGER: Effect = Effect(10);
    pub const COLOR_DISCHARGE: Effect = Effect(11);
    pub const SINE_WAVE: Effect = Effect(12);
    pub const RAIN: Effect = Effect(13);
    pub const PER_KEY: Effect = Effect(14);

    pub const ALL: [Effect; 15] = [
        Self::SOLID,
        Self::BREATHING,
        Self::WAVE,
        Self::SPIRAL,
        Self::COLOR_CYCLE,
        Self::RANDOM,
        Self::STAR,
        Self::FOOTPRINT,
        Self::RIVER,
        Self::RIPPLES,
        Self::TRIGGER,
        Self::COLOR_DISCHARGE,
        Self::SINE_WAVE,
        Self::RAIN,
        Self::PER_KEY,
    ];

    const COUNT: usize = 15;

    pub fn wire(self) -> u8 {
        self.0
    }

    pub fn from_wire(wire: u8) -> Option<Effect> {
        (usize::from(wire) < Self::COUNT).then_some(Effect(wire))
    }

    pub fn label(self) -> &'static str {
        match self.0 {
            0 => "Wave",
            1 => "Color cycle",
            2 => "Random",
            3 => "Breathing",
            4 => "Footprint",
            5 => "Solid",
            6 => "Spiral",
            7 => "Star",
            8 => "River",
            9 => "Ripples",
            10 => "Trigger",
            11 => "Color discharge",
            12 => "Sine wave",
            13 => "Rain",
            _ => "Per key",
        }
    }

    pub fn reacts_to_typing(self) -> bool {
        matches!(self.0, 4 | 9 | 10 | 11)
    }

    pub fn directions(self) -> &'static [Direction] {
        match self {
            Self::WAVE => &LINEAR,
            Self::SPIRAL => &ROTARY,
            _ => &[],
        }
    }

    pub fn moves(self) -> bool {
        self != Self::PER_KEY
    }

    pub fn takes_color(self) -> bool {
        matches!(self.0, 0 | 3 | 4 | 5 | 8 | 9 | 10 | 11 | 12 | 13)
    }
}

pub const MAX_LEVEL: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lighting {
    pub effect: Effect,
    pub brightness: u8,
    pub speed: u8,
    pub direction: Option<Direction>,
    pub rainbow: bool,
    pub color: Rgb,
}
