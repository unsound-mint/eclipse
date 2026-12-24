use eclipse_protocol::{Direction, Effect, Lighting, PerKeyColours, Rgb};
use rune::{Color, El, col, el, row, text};

use crate::model::{PerKey, State};
use crate::theme::{self, Palette};
use crate::view::keyboard::{self, Board, Light};
use crate::view::widgets::{self, BODY, LABEL, TAB};

const SWATCHES: [(&str, Rgb); 9] = [
    ("Red", Rgb::new(255, 0, 0)),
    ("Orange", Rgb::new(255, 96, 0)),
    ("Amber", Rgb::new(255, 190, 0)),
    ("Green", Rgb::new(0, 255, 40)),
    ("Cyan", Rgb::new(0, 220, 255)),
    ("Blue", Rgb::new(0, 60, 255)),
    ("Purple", Rgb::new(150, 0, 255)),
    ("Pink", Rgb::new(255, 0, 140)),
    ("White", Rgb::new(255, 255, 255)),
];

const HINT: &str = "Each profile keeps its own lighting. Changes are saved on the keyboard.";

#[derive(Debug, Clone, Copy)]
enum Tone {
    Off,
    One(Color),
    Spectrum,
}

impl Tone {
    fn of(l: &Lighting) -> Tone {
        if l.brightness == 0 {
            Tone::Off
        } else if l.effect.takes_color() && !l.rainbow {
            Tone::One(theme::led(l.color))
        } else {
            Tone::Spectrum
        }
    }

    fn at(self, t: f32) -> Option<Color> {
        match self {
            Tone::Off => None,
            Tone::One(c) => Some(c),
            Tone::Spectrum => Some(theme::spectrum(t)),
        }
    }
}

fn colour_name(l: &Lighting) -> String {
    match Tone::of(l) {
        Tone::Off => "Off".to_owned(),
        Tone::Spectrum => "Rainbow".to_owned(),
        Tone::One(_) => SWATCHES.iter().find(|(_, c)| *c == l.color).map_or_else(
            || format!("#{:02X}{:02X}{:02X}", l.color.r, l.color.g, l.color.b),
            |(name, _)| (*name).to_owned(),
        ),
    }
}

pub fn view(s: &State, p: Palette, width: f32) -> El {
    let Some(snapshot) = &s.snapshot else {
        return col().key("lighting");
    };
    let l = snapshot.profile(s.editing).settings.lighting();
    let board = Board::fitting(width);
    let strength = f32::from(l.brightness + 1) / 4.0;
    let role = s.role_shown();
    let tone = Tone::of(&l);
    let (drawing, status, hint) = if l.effect == Effect::PER_KEY {
        let shown = per_key(s);
        let colours = shown.colours;
        let drawing = keyboard::on_layout(s, p, || {
            keyboard::lit(role, board, strength, |cap, slot| {
                let colour = colours.and_then(|c| c.colour(slot));
                let name = keyboard::physical_label(cap.id);
                Light {
                    colour: colour
                        .filter(|c| *c != Rgb::new(0, 0, 0) && l.brightness > 0)
                        .map(theme::led),
                    label: match colour {
                        Some(c) => format!("{name}: #{:02x}{:02x}{:02x}", c.r, c.g, c.b),
                        None => name,
                    },
                }
            })
        });
        let note = text(shown.note).key("hint").font(BODY).color(p.muted);
        (
            drawing,
            shown.status,
            match shown.why {
                Some(why) => note.help(why),
                None => note,
            },
        )
    } else {
        let drawing = keyboard::on_layout(s, p, || {
            keyboard::lit(role, board, strength, |cap, _| Light {
                colour: tone.at(cap.x / keyboard::WIDTH_UNITS),
                label: keyboard::physical_label(cap.id),
            })
        });
        (
            drawing,
            format!("{} · {}", l.effect.label(), colour_name(&l)),
            text(HINT).key("hint").font(BODY).color(p.muted),
        )
    };
    col()
        .key("lighting")
        .w(width)
        .child(row().key("board-row").w_full().justify_center().child(drawing))
        .child(
            row()
                .key("toolbar")
                .w_full()
                .pt(24.0)
                .gap(20.0)
                .items_center()
                .child(
                    row()
                        .key("now")
                        .gap(10.0)
                        .items_center()
                        .child(lamp_dot(tone, l.effect == Effect::PER_KEY, p))
                        .child(text(status.to_uppercase()).key("status").font(TAB).color(p.text)),
                )
                .child(row().key("spacer").grow(1.0))
                .child(hint),
        )
        .child(
            row()
                .key("below")
                .w_full()
                .pt(36.0)
                .gap(48.0)
                .items_start()
                .child(widgets::only_if(s.writable(), effects(&l, p)))
                .child(widgets::only_if(s.writable(), controls(&l, tone, p))),
        )
}

struct PerKeyShown<'a> {
    colours: Option<&'a PerKeyColours>,
    status: String,
    note: String,
    why: Option<String>,
}

fn per_key(s: &State) -> PerKeyShown<'_> {
    let slot = s.colour_slot();
    let read = slot.and_then(|slot| s.per_key.get(&(s.editing, slot)));
    let status = slot.map_or_else(
        || "Per key".to_owned(),
        |slot| format!("Per key · Design {}", slot.number()),
    );
    let (note, colours, why) = match (slot, read) {
        (None, _) => (
            "The keyboard does not say which per-key design this profile uses.".to_owned(),
            None,
            None,
        ),
        (Some(_), Some(PerKey::Read(colours))) => (
            "As stored on the keyboard. Eclipse shows it but cannot change it yet.".to_owned(),
            Some(&**colours),
            None,
        ),
        (Some(slot), Some(PerKey::Failed(why))) => (
            format!(
                "Could not read per-key design {} from the keyboard.",
                slot.number()
            ),
            None,
            Some(why.clone()),
        ),
        (Some(slot), Some(PerKey::Reading) | None) => (
            format!("Reading per-key design {} from the keyboard…", slot.number()),
            None,
            None,
        ),
    };
    PerKeyShown {
        colours,
        status,
        note,
        why,
    }
}

fn lamp_dot(tone: Tone, per_key: bool, p: Palette) -> El {
    let dot = el().key("dot").size(7.0, 7.0).radius(3.5);
    match tone {
        Tone::Off => dot.fill(p.faint),
        Tone::One(c) if !per_key => dot.fill(c).shadow(0.0, 10.0, c),
        Tone::One(_) | Tone::Spectrum => {
            let stops = theme::rainbow();
            dot.fill(stops[0].1).conic_gradient([0.5, 0.5], 0.0, stops)
        }
    }
}

fn effects(l: &Lighting, p: Palette) -> El {
    col()
        .key("effects")
        .w(300.0)
        .child(text("EFFECT").key("name").font(LABEL).color(p.muted).pb(14.0))
        .child(row().key("grid").w_full().gap(8.0).flex_wrap().children(
            (0..).map_while(Effect::from_wire).map(|effect| {
                widgets::chip(
                    format!("effect-{}", effect.wire()),
                    effect.label(),
                    l.effect == effect,
                    p,
                    move |s: &mut State| s.change_lighting(|l| l.effect = effect),
                )
                .help(if effect.reacts_to_typing() {
                    "Lights up as you type"
                } else {
                    effect.label()
                })
            }),
        ))
}

fn line(key: &str, name: &str, control: El, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .gap(16.0)
        .items_center()
        .child(
            text(name.to_uppercase())
                .key("name")
                .font(LABEL)
                .color(p.muted)
                .w(96.0),
        )
        .child(control)
}

struct Bars {
    key: &'static str,
    name: &'static str,
    first: u8,
    last: u8,
    value: u8,
    shown: u8,
    set: fn(&mut Lighting, u8),
}

fn bars(b: Bars, caption: El, colour: impl Fn(f32) -> Option<Color>, p: Palette) -> El {
    let span = f32::from(b.last - b.first).max(1.0);
    row()
        .key(b.key)
        .role("radiogroup")
        .label(b.name)
        .grow(1.0)
        .gap(6.0)
        .items_center()
        .child(caption)
        .children((b.first..=b.last).map(|level| {
            let lit = level <= b.value;
            let glow = colour(f32::from(level - b.first) / span);
            let bar = el().key("bar").w_full().h(6.0).radius(3.0);
            let bar = match (lit, glow) {
                (true, Some(c)) => bar.fill(c).box_shadow(rune::Shadow {
                    x: 0.0,
                    y: 0.0,
                    blur: 10.0,
                    spread: 0.0,
                    color: c.alpha(0.6),
                    inset: false,
                }),
                (true, None) => bar.fill(p.text),
                (false, _) => bar.fill(p.line),
            };
            let set = b.set;
            row()
                .key(format!("{}-{level}", b.key))
                .role("radio")
                .label(format!("{}", level - b.first + 1))
                .checked(level == b.value)
                .grow(1.0)
                .h(20.0)
                .items_center()
                .on_press(widgets::press(move |s: &mut State| {
                    s.change_lighting(|l| set(l, level))
                }))
                .child(bar)
        }))
        .child(
            text(b.shown.to_string())
                .key("value")
                .font(LABEL)
                .color(p.text)
                .w(20.0)
                .align(rune::Align::End),
        )
}

fn caption(word: &str, p: Palette) -> El {
    text(word.to_uppercase())
        .key("caption")
        .font(LABEL)
        .color(p.muted)
        .w(40.0)
}

fn arrow(d: Direction) -> &'static str {
    match d {
        Direction::Right => "→",
        Direction::Left => "←",
        Direction::Down => "↓",
        Direction::Up => "↑",
        Direction::Clockwise => "↻",
        Direction::CounterClockwise => "↺",
    }
}

fn controls(l: &Lighting, tone: Tone, p: Palette) -> El {
    let off = l.brightness == 0;
    let brightness = bars(
        Bars {
            key: "brightness",
            name: "Brightness",
            first: 1,
            last: 4,
            value: l.brightness,
            shown: l.brightness,
            set: |l, v| l.brightness = v,
        },
        caption("Off", p)
            .role("radio")
            .label("Off")
            .checked(off)
            .color(if off { p.text } else { p.muted })
            .on_press(widgets::press(|s: &mut State| {
                s.change_lighting(|l| l.brightness = 0)
            })),
        |t| tone.at(t),
        p,
    );
    let speed = bars(
        Bars {
            key: "speed",
            name: "Speed",
            first: 0,
            last: 4,
            value: l.speed,
            shown: l.speed + 1,
            set: |l, v| l.speed = v,
        },
        caption("Slow", p),
        |_| None,
        p,
    );
    let directions = l.effect.directions();
    col()
        .key("controls")
        .grow(1.0)
        .min_w(0.0)
        .gap(22.0)
        .child(line("brightness-row", "Brightness", brightness, p))
        .children(l.effect.moves().then(|| line("speed-row", "Speed", speed, p)))
        .children((!directions.is_empty()).then(|| {
            line(
                "direction-row",
                "Direction",
                row()
                    .key("directions")
                    .role("radiogroup")
                    .label("Direction")
                    .gap(18.0)
                    .items_center()
                    .children(directions.iter().map(|d| {
                        let d = *d;
                        let on = l.direction == Some(d);
                        col()
                            .key(format!("dir-{d:?}"))
                            .role("radio")
                            .label(d.label())
                            .checked(on)
                            .pt(3.0)
                            .pb(3.0)
                            .border_sides([0.0, 0.0, 1.0, 0.0], if on { p.text } else { Color::TRANSPARENT })
                            .on_press(widgets::press(move |s: &mut State| {
                                s.change_lighting(|l| l.direction = Some(d))
                            }))
                            .child(
                                text(format!("{} {}", arrow(d), d.label().to_uppercase()))
                                    .font(LABEL)
                                    .color(if on { p.text } else { p.muted }),
                            )
                    })),
                p,
            )
        }))
        .child(
            line("color-row", "Color", colours(l, p), p)
                .pt(22.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], p.rule),
        )
}

fn colours(l: &Lighting, p: Palette) -> El {
    let usable = l.effect.takes_color();
    let swatch = |key: String, name: &str, on: bool, ring: Color| {
        let base = el()
            .key(key)
            .role("radio")
            .label(name.to_owned())
            .checked(on)
            .help(name.to_owned())
            .size(22.0, 22.0)
            .radius(11.0)
            .disabled(!usable);
        if on {
            theme::swatch_ring(ring).into_iter().fold(base, El::box_shadow)
        } else {
            base
        }
    };
    let pressable = |el: El, f: Box<dyn Fn(&mut Lighting)>| {
        if usable {
            el.on_press(widgets::press(move |s: &mut State| s.change_lighting(|l| f(l))))
        } else {
            el
        }
    };
    let stops = theme::rainbow();
    let group = row()
        .key("swatches")
        .role("radiogroup")
        .label("Color")
        .gap(10.0)
        .items_center()
        .opacity(if usable { 1.0 } else { 0.35 })
        .children(SWATCHES.into_iter().map(|(name, colour)| {
            let on = !l.rainbow && l.color == colour;
            pressable(
                swatch(format!("swatch-{name}"), name, on, theme::led(colour)).fill(theme::rgb(colour)),
                Box::new(move |l| {
                    l.rainbow = false;
                    l.color = colour;
                }),
            )
        }))
        .child(el().key("divider").size(1.0, 18.0).fill(p.line))
        .child(pressable(
            swatch("rainbow".to_owned(), "Rainbow", l.rainbow, theme::spectrum(0.1))
                .fill(stops[0].1)
                .conic_gradient([0.5, 0.5], 0.0, stops)
                .opacity(if l.rainbow { 1.0 } else { 0.55 }),
            Box::new(|l| l.rainbow = true),
        ));
    if usable {
        group
    } else {
        group.help(format!("{} picks its own colours.", l.effect.label()))
    }
}
