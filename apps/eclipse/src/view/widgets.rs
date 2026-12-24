use rune::{El, Icon, Span, TextStyle, Tx, col, el, row, text};

use crate::model::State;
use crate::theme::{self, Palette};

pub const BODY: TextStyle = TextStyle::new(13.0, 400.0).lh(18.0);
pub const OVERLINE: TextStyle = TextStyle::new(10.0, 400.0).mono().tracking(1.4).lh(12.0);
pub const TAB: TextStyle = TextStyle::new(11.0, 500.0).mono().tracking(1.76).lh(14.0);
pub const GROUP: TextStyle = TextStyle::new(11.0, 500.0).mono().tracking(1.32).lh(14.0);
pub const PILL: TextStyle = TextStyle::new(13.0, 500.0).lh(16.0);
pub const WORDMARK: TextStyle = TextStyle::new(16.0, 600.0).tracking(5.12).lh(20.0);
pub const LABEL: TextStyle = TextStyle::new(11.0, 400.0).mono().tracking(1.54).lh(14.0);
pub const MONO: TextStyle = TextStyle::new(11.0, 400.0).mono().tracking(1.32).lh(14.0);
pub const CODE: TextStyle = TextStyle::new(11.0, 400.0).mono().tracking(0.44).lh(14.0);
pub const SHORTCUT: TextStyle = TextStyle::new(11.0, 500.0).lh(12.0);
pub const NAME: TextStyle = TextStyle::new(14.0, 600.0).lh(18.0);
pub const STROKE: TextStyle = TextStyle::new(14.0, 500.0).lh(18.0);
pub const GLYPH: TextStyle = TextStyle::new(22.0, 600.0).lh(26.0);
pub const FIELD: TextStyle = TextStyle::new(13.0, 400.0).lh(16.0);
pub const HEADLINE: TextStyle = TextStyle::new(40.0, 700.0).tracking(-1.6).lh(44.0);
pub const ROOT: &str = "window";

pub static GEAR: Icon = Icon {
    name: "gear",
    view: 16.0,
    body: r#"<path d="M12.64 6.41 L14.50 6.87 L14.50 9.13 L12.64 9.59 L12.40 10.16 L13.40 11.80 L11.80 13.40 L10.16 12.40 L9.59 12.64 L9.13 14.50 L6.87 14.50 L6.41 12.64 L5.84 12.40 L4.20 13.40 L2.60 11.80 L3.60 10.16 L3.36 9.59 L1.50 9.13 L1.50 6.87 L3.36 6.41 L3.60 5.84 L2.60 4.20 L4.20 2.60 L5.84 3.60 L6.41 3.36 L6.87 1.50 L9.13 1.50 L9.59 3.36 L10.16 3.60 L11.80 2.60 L13.40 4.20 L12.40 5.84 Z" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/><circle cx="8" cy="8" r="2.2" fill="none" stroke="currentColor" stroke-width="1.2"/>"#,
};

pub static SEARCH: Icon = Icon {
    name: "search",
    view: 14.0,
    body: r#"<circle cx="6" cy="6" r="4.25" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M9.2 9.2L12.5 12.5" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#,
};

pub static SUN_SMALL: Icon = Icon {
    name: "sun-small",
    view: 14.0,
    body: r#"<circle cx="7" cy="7" r="2" fill="none" stroke="currentColor" stroke-width="1.2"/><path d="M7 3.4V2.6M7 10.6V11.4M3.4 7H2.6M10.6 7H11.4M4.45 4.45L3.9 3.9M9.55 9.55L10.1 10.1M4.45 9.55L3.9 10.1M9.55 4.45L10.1 3.9" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static SUN_LARGE: Icon = Icon {
    name: "sun-large",
    view: 14.0,
    body: r#"<circle cx="7" cy="7" r="2.4" fill="none" stroke="currentColor" stroke-width="1.2"/><path d="M7 3.2V1.2M7 10.8V12.8M3.2 7H1.2M10.8 7H12.8M4.3 4.3L2.9 2.9M9.7 9.7L11.1 11.1M4.3 9.7L2.9 11.1M9.7 4.3L11.1 2.9" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static MISSION_CONTROL: Icon = Icon {
    name: "mission-control",
    view: 14.0,
    body: r#"<rect x="1.6" y="2.6" width="4.6" height="3.8" rx="0.8" fill="none" stroke="currentColor" stroke-width="1.2"/><rect x="7.8" y="2.6" width="4.6" height="3.8" rx="0.8" fill="none" stroke="currentColor" stroke-width="1.2"/><rect x="1.6" y="8" width="10.8" height="3.4" rx="0.8" fill="none" stroke="currentColor" stroke-width="1.2"/>"#,
};

pub static MIC: Icon = Icon {
    name: "mic",
    view: 14.0,
    body: r#"<rect x="5" y="1.4" width="4" height="7" rx="2" fill="none" stroke="currentColor" stroke-width="1.2"/><path d="M3.2 6.6A3.8 3.8 0 0 0 10.8 6.6M7 10.4V12.6" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static MOON: Icon = Icon {
    name: "moon",
    view: 14.0,
    body: r#"<path d="M11.8 8.9A5 5 0 0 1 5.1 2.2A5 5 0 1 0 11.8 8.9Z" fill="currentColor"/>"#,
};

pub static PREVIOUS: Icon = Icon {
    name: "previous",
    view: 14.0,
    body: r#"<path d="M7.4 3.5L3 7L7.4 10.5ZM12.4 3.5L8 7L12.4 10.5Z" fill="currentColor"/><rect x="1.4" y="3.5" width="1.3" height="7" rx="0.4" fill="currentColor"/>"#,
};

pub static NEXT: Icon = Icon {
    name: "next",
    view: 14.0,
    body: r#"<path d="M6.6 3.5L11 7L6.6 10.5ZM1.6 3.5L6 7L1.6 10.5Z" fill="currentColor"/><rect x="11.3" y="3.5" width="1.3" height="7" rx="0.4" fill="currentColor"/>"#,
};

pub static PLAY_PAUSE: Icon = Icon {
    name: "play-pause",
    view: 14.0,
    body: r#"<path d="M1.6 3.5L6.6 7L1.6 10.5Z" fill="currentColor"/><rect x="8.4" y="3.5" width="1.4" height="7" rx="0.4" fill="currentColor"/><rect x="11.2" y="3.5" width="1.4" height="7" rx="0.4" fill="currentColor"/>"#,
};

pub static MUTE: Icon = Icon {
    name: "mute",
    view: 14.0,
    body: r#"<path d="M1.6 5.2H3.8L6.8 2.8V11.2L3.8 8.8H1.6Z" fill="currentColor"/><path d="M9 5.4L12.2 8.6M12.2 5.4L9 8.6" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static VOLUME_DOWN: Icon = Icon {
    name: "volume-down",
    view: 14.0,
    body: r#"<path d="M1.6 5.2H3.8L6.8 2.8V11.2L3.8 8.8H1.6Z" fill="currentColor"/><path d="M8.8 5.3A2.4 2.4 0 0 1 8.8 8.7" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static VOLUME_UP: Icon = Icon {
    name: "volume-up",
    view: 14.0,
    body: r#"<path d="M1.6 5.2H3.8L6.8 2.8V11.2L3.8 8.8H1.6Z" fill="currentColor"/><path d="M8.8 5.3A2.4 2.4 0 0 1 8.8 8.7M10.6 3.6A4.8 4.8 0 0 1 10.6 10.4" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>"#,
};

pub static STOP: Icon = Icon {
    name: "stop",
    view: 14.0,
    body: r#"<rect x="3.5" y="3.5" width="7" height="7" rx="1" fill="currentColor"/>"#,
};

pub static CROSS: Icon = Icon {
    name: "cross",
    view: 8.0,
    body: r#"<path d="M1 1L7 7M7 1L1 7" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>"#,
};

pub static CHEVRON_RIGHT: Icon = Icon {
    name: "chevron-right",
    view: 10.0,
    body: r#"<path d="M3 1.5L6.5 5L3 8.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHEVRON_DOWN: Icon = Icon {
    name: "chevron-down",
    view: 16.0,
    body: r#"<path d="M4.5 6.5 L8 10 L11.5 6.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub fn press(f: impl Fn(&mut State) + 'static) -> impl Fn(&mut State, &mut Tx) + 'static {
    move |s: &mut State, tx: &mut Tx| {
        f(s);
        settle(s, tx);
    }
}

pub fn settle(s: &mut State, tx: &mut Tx) {
    s.read_per_key_colours();
    if s.dialog.is_none() {
        tx.focus(ROOT, false);
    }
}

pub fn pill(key: String, on: bool, p: Palette) -> El {
    let base = row()
        .key(key)
        .role("button")
        .checked(on)
        .h(32.0)
        .px(14.0)
        .center()
        .radius(16.0)
        .press_offset(0.0, 1.0);
    if on {
        let lit = theme::lit_pill();
        let base = base
            .fill(lit.stops[1].1)
            .radial_gradient([0.5, 0.28], [90.0, 26.0], lit.stops);
        lit.shadows.into_iter().fold(base, El::box_shadow)
    } else {
        theme::pill()
            .into_iter()
            .fold(base.fill(p.panel), El::box_shadow)
            .hover_fill(p.raised)
    }
}

pub fn chip(
    key: String,
    label: impl Into<String>,
    on: bool,
    p: Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let label = label.into();
    pill(key, on, p)
        .label(label.clone())
        .on_press(press(f))
        .child(text(label).font(PILL).color(if on { p.ink } else { p.soft }))
}

pub fn marked(label: String, mark: Option<std::ops::Range<usize>>, on: bool, p: Palette) -> El {
    let spans = mark
        .map(|m| {
            vec![
                Span::new(m.start, m.end)
                    .color(if on { p.ink } else { p.text })
                    .underline(p.muted),
            ]
        })
        .unwrap_or_default();
    text(label)
        .font(PILL)
        .color(if on { p.ink } else { p.soft })
        .spans(spans)
}

pub fn button(
    key: &str,
    label: impl Into<String>,
    primary: bool,
    p: Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let label = label.into();
    let base = row()
        .key(key.to_owned())
        .role("button")
        .label(label.clone())
        .h(32.0)
        .px(16.0)
        .center()
        .radius(16.0)
        .press_offset(0.0, 1.0)
        .on_press(press(f));
    if primary {
        let lit = theme::lit_pill();
        let base = base
            .fill(lit.stops[1].1)
            .radial_gradient([0.5, 0.28], [90.0, 26.0], lit.stops)
            .hover_brightness(1.04);
        lit.shadows
            .into_iter()
            .fold(base, El::box_shadow)
            .child(text(label).font(PILL).color(p.ink))
    } else {
        theme::pill()
            .into_iter()
            .fold(base.fill(p.panel), El::box_shadow)
            .hover_fill(p.raised)
            .child(text(label).font(PILL).color(p.soft))
    }
}

pub type Tab = (String, String, bool, Box<dyn Fn(&mut State)>);

pub fn tabs(
    key: &str,
    gap: f32,
    font: rune::TextStyle,
    idle: rune::Color,
    items: Vec<Tab>,
    p: Palette,
) -> El {
    row()
        .key(key.to_owned())
        .role("radiogroup")
        .gaps(10.0, gap)
        .flex_wrap()
        .children(items.into_iter().map(|(item, label, on, f)| {
            col()
                .key(item)
                .role("radio")
                .label(label.clone())
                .checked(on)
                .pb(3.0)
                .border_sides(
                    [0.0, 0.0, 1.0, 0.0],
                    if on { p.text } else { rune::Color::TRANSPARENT },
                )
                .on_press(press(move |s: &mut State| f(s)))
                .child(
                    text(label.to_uppercase())
                        .font(font)
                        .color(if on { p.text } else { idle }),
                )
        }))
}

pub fn link(key: &str, words: &str, extra: Option<&str>, p: Palette, f: impl Fn(&mut State) + 'static) -> El {
    let label = match extra {
        Some(extra) => format!("{words} {extra}"),
        None => words.to_owned(),
    };
    let shown = label.to_uppercase();
    let spans = extra
        .map(|_| vec![Span::new(words.to_uppercase().len() + 1, shown.len()).color(p.text)])
        .unwrap_or_default();
    col()
        .key(key.to_owned())
        .role("button")
        .label(label.clone())
        .pb(3.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.cap_edge)
        .hover_border(p.muted)
        .on_press(press(f))
        .child(text(shown).font(TAB).color(p.muted).spans(spans))
}

pub fn round(key: &str, label: &str, size: f32, p: Palette) -> El {
    theme::pill().into_iter().fold(
        row()
            .key(key.to_owned())
            .role("button")
            .label(label.to_owned())
            .help(label.to_owned())
            .size(size, size)
            .center()
            .radius(size / 2.0)
            .fill(p.panel)
            .hover_fill(p.raised),
        El::box_shadow,
    )
}

pub fn lit_dot(key: &str, p: Palette) -> El {
    theme::lit_dot().into_iter().fold(
        el().key(key.to_owned()).size(6.0, 6.0).radius(3.0).fill(p.accent),
        El::box_shadow,
    )
}

pub fn toggle(key: &str, on: bool, p: Palette, f: impl Fn(&mut State) + 'static) -> El {
    el().key(key.to_owned())
        .role("switch")
        .checked(on)
        .size(40.0, 24.0)
        .radius(12.0)
        .fill(if on { p.accent } else { p.line })
        .on_press(press(f))
        .child(
            el().key("knob")
                .absolute(if on { 19.0 } else { 3.0 }, 3.0)
                .size(18.0, 18.0)
                .radius(9.0)
                .fill(if on { p.ink } else { p.muted }),
        )
}

pub fn only_if(usable: bool, controls: El) -> El {
    if usable {
        controls
    } else {
        controls.inert().opacity(0.45)
    }
}

pub fn dialog(key: &str, title: &str, body: El, p: Palette) -> El {
    let look = theme::dialog();
    el().key("backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(p.scrim)
        .child(
            look.shadows.into_iter().fold(
                col()
                    .key(key.to_owned())
                    .role("dialog")
                    .label(title.to_owned())
                    .modal(true, |s: &mut State| s.close_dialog())
                    .w(540.0)
                    .pt(28.0)
                    .pb(24.0)
                    .px(32.0)
                    .radius(20.0)
                    .fill(look.fill)
                    .linear_gradient(std::f32::consts::PI, look.stops)
                    .child(body),
                El::box_shadow,
            ),
        )
}

pub fn setting(key: &str, title: &str, detail: &str, control: El, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .py(18.0)
        .gap(16.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], p.line)
        .child(
            col()
                .key("words")
                .grow(1.0)
                .min_w(0.0)
                .gap(4.0)
                .child(text(title.to_owned()).key("title").font(ROW).color(p.text))
                .child(
                    text(detail.to_owned())
                        .key("detail")
                        .w_full()
                        .font(BODY)
                        .color(p.muted)
                        .wrap(),
                ),
        )
        .child(control)
}

pub fn card(key: &str, p: Palette) -> El {
    col()
        .key(key.to_owned())
        .padding(18.0)
        .gap(12.0)
        .radius(16.0)
        .fill(p.panel)
        .box_shadow(theme::ring(0xffffff12))
        .box_shadow(theme::pill()[0])
}

pub fn dot(key: &str, color: rune::Color) -> El {
    el().key(key.to_owned()).size(6.0, 6.0).radius(3.0).fill(color)
}

pub fn badge(key: &str, label: impl Into<String>, color: rune::Color, p: Palette) -> El {
    theme::pill()
        .into_iter()
        .fold(
            row()
                .key(key.to_owned())
                .h(26.0)
                .px(10.0)
                .gap(8.0)
                .items_center()
                .radius(13.0)
                .fill(p.panel),
            El::box_shadow,
        )
        .child(dot("dot", color))
        .child(text(label.into().to_uppercase()).font(OVERLINE).color(p.muted))
}

pub const ROW: TextStyle = TextStyle::new(15.0, 500.0).lh(20.0);

pub fn caption(label: &str, p: Palette) -> El {
    text(label.to_uppercase()).font(LABEL).color(p.muted)
}

pub fn done(p: Palette) -> El {
    row()
        .key("done")
        .role("button")
        .label("Done")
        .h(36.0)
        .px(22.0)
        .center()
        .radius(18.0)
        .fill(p.accent)
        .box_shadow(theme::glow(20.0, 0xfff4e255))
        .hover_brightness(1.04)
        .press_offset(0.0, 1.0)
        .on_press(press(|s: &mut State| s.close_dialog()))
        .child(text("Done").font(NAME).color(p.ink))
}
