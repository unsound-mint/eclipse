use std::f32::consts::PI;

use rune::{Align, Color, El, LiveRegion, TextStyle, Tx, col, el, row, text};

use crate::access::{self, Access};
use crate::model::{Link, Lost, Reveal, State};
use crate::theme::{self, Palette};
use crate::view::keyboard::{self, Board};
use crate::view::widgets::{self, BODY, LABEL, TAB};

const HEADLINE: TextStyle = TextStyle::new(46.0, 700.0).tracking(-1.84).lh(50.0);
const LEAD: TextStyle = TextStyle::new(15.0, 400.0).lh(22.0);
const DETAIL: TextStyle = TextStyle::new(11.0, 400.0).mono().lh(14.0);

const SKY_WIDTH: f32 = 1280.0;
const ECLIPSE: f32 = 640.0;
const ECLIPSE_TOP: f32 = -90.0;
const HAZE_RADIUS: f32 = 208.0;
const SUN: (f32, f32, f32) = (215.0, 215.0, 210.0);
const MOON: (f32, f32, f32) = (206.0, 226.0, 207.0);
const MOON_SHADE_RADIUS: f32 = 175.6;
const MESSAGE_TOP: f32 = 372.0;
const TEXT_WIDTH: f32 = 640.0;
const STAGE_GAP: f32 = 48.0;
const CASE_BELOW_WINDOW: f32 = 26.0;
const UMBRA: f32 = 300.0;
const DIMMED: f32 = 0.55;
const REVEALED: &str = "revealed";
const COPIED: &str = "Copied. Paste it into a terminal and press Enter. It asks for your password, then Eclipse connects by itself.";

const STARS: [(f32, f32, f32, f32); 62] = [
    (579.0, 313.0, 0.8, 0.33),
    (1094.0, 106.0, 1.0, 0.34),
    (786.0, 104.0, 0.8, 0.25),
    (116.0, 453.0, 1.2, 0.42),
    (762.0, 222.0, 0.8, 0.43),
    (788.0, 88.0, 0.5, 0.52),
    (81.0, 20.0, 0.6, 0.4),
    (996.0, 183.0, 1.0, 0.52),
    (109.0, 367.0, 0.8, 0.6),
    (1274.0, 471.0, 1.2, 0.23),
    (970.0, 287.0, 0.5, 0.14),
    (981.0, 224.0, 0.7, 0.29),
    (1226.0, 474.0, 0.5, 0.21),
    (1187.0, 29.0, 0.8, 0.59),
    (509.0, 41.0, 1.2, 0.2),
    (864.0, 189.0, 0.7, 0.27),
    (905.0, 6.0, 0.8, 0.5),
    (227.0, 313.0, 0.8, 0.35),
    (1261.0, 431.0, 0.8, 0.42),
    (1106.0, 546.0, 1.0, 0.25),
    (1133.0, 118.0, 0.8, 0.6),
    (273.0, 145.0, 1.0, 0.26),
    (379.0, 41.0, 0.5, 0.2),
    (815.0, 9.0, 0.7, 0.29),
    (174.0, 216.0, 1.2, 0.18),
    (1163.0, 458.0, 0.6, 0.46),
    (203.0, 352.0, 1.0, 0.2),
    (61.0, 61.0, 1.0, 0.58),
    (305.0, 395.0, 0.7, 0.31),
    (1158.0, 275.0, 1.0, 0.19),
    (922.0, 39.0, 0.6, 0.34),
    (836.0, 345.0, 0.5, 0.24),
    (527.0, 139.0, 0.5, 0.19),
    (177.0, 252.0, 0.7, 0.43),
    (885.0, 327.0, 0.6, 0.39),
    (1182.0, 266.0, 0.7, 0.45),
    (86.0, 174.0, 0.6, 0.6),
    (1198.0, 413.0, 0.6, 0.5),
    (1171.0, 197.0, 1.2, 0.34),
    (99.0, 480.0, 0.5, 0.53),
    (733.0, 350.0, 0.8, 0.29),
    (16.0, 40.0, 0.5, 0.42),
    (1196.0, 389.0, 0.8, 0.32),
    (144.0, 437.0, 1.2, 0.56),
    (327.0, 6.0, 0.7, 0.17),
    (321.0, 355.0, 0.6, 0.54),
    (172.0, 196.0, 0.5, 0.46),
    (1216.0, 155.0, 0.6, 0.16),
    (1257.0, 253.0, 0.5, 0.51),
    (356.0, 340.0, 1.2, 0.45),
    (341.0, 436.0, 0.5, 0.59),
    (148.0, 61.0, 1.0, 0.43),
    (1033.0, 537.0, 1.2, 0.2),
    (997.0, 302.0, 1.0, 0.35),
    (1276.0, 89.0, 1.2, 0.55),
    (112.0, 522.0, 1.2, 0.29),
    (834.0, 115.0, 1.2, 0.53),
    (1152.0, 549.0, 0.7, 0.37),
    (1012.0, 179.0, 1.2, 0.53),
    (446.0, 46.0, 0.8, 0.27),
    (429.0, 441.0, 0.6, 0.34),
    (882.0, 530.0, 0.8, 0.39),
];

const HINTS: [&str; 3] = [
    "Use a data cable. Some USB-C cables only charge.",
    "Plug it straight into the computer rather than into a hub or a monitor.",
    "Unplug it, wait a moment and plug it back in.",
];

const LIGHT: [&str; 20] = [
    "Backquote",
    "Minus",
    "Equal",
    "BracketLeft",
    "BracketRight",
    "Backslash",
    "Semicolon",
    "Quote",
    "Comma",
    "Period",
    "Slash",
    "Space",
    "F1",
    "F2",
    "F3",
    "F4",
    "F9",
    "F10",
    "F11",
    "F12",
];

enum Dark<'a> {
    Searching,
    Lost(&'a Lost),
    Unreachable(&'a str),
    NotAllowed,
    Allowed,
}

fn dark(s: &State) -> Dark<'_> {
    match (&s.link, &s.lost) {
        (Link::Failed(why), _) => Dark::Unreachable(why),
        (Link::NotAllowed(_), _) if s.access == Access::Allowed => Dark::Allowed,
        (Link::NotAllowed(_), _) => Dark::NotAllowed,
        (_, Some(lost)) => Dark::Lost(lost),
        _ => Dark::Searching,
    }
}

pub fn view(s: &State, p: Palette, window: (f32, f32), column: f32) -> El {
    let dark = dark(s);
    col()
        .key("dark")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .clip_y()
        .child(sky(window.0))
        .child(
            col()
                .key("content")
                .w_full()
                .min_h(window.1 + CASE_BELOW_WINDOW)
                .items_center()
                .pt(MESSAGE_TOP)
                .child(message(s, &dark, p))
                .child(el().key("gap").grow(1.0).min_h(STAGE_GAP))
                .child(stage(s, &dark, column)),
        )
        .child(
            el().key("umbra")
                .absolute(0.0, window.1 - UMBRA)
                .w_full()
                .h(UMBRA)
                .inert()
                .a11y_hidden()
                .linear_gradient(PI, theme::umbra()),
        )
}

pub fn status(s: &State, p: Palette) -> Option<El> {
    matches!(dark(s), Dark::Searching).then(|| {
        row()
            .key("status")
            .gap(9.0)
            .items_center()
            .child(
                el().key("dot")
                    .size(6.0, 6.0)
                    .radius(3.0)
                    .fill(p.muted)
                    .box_shadow(theme::searching_dot()),
            )
            .child(
                text("SEARCHING USB")
                    .key("text")
                    .label("Searching USB for the keyboard")
                    .font(LABEL)
                    .color(p.muted),
            )
    })
}

fn sky(width: f32) -> El {
    let look = theme::eclipse();
    let body = |key: &str, (left, top, size): (f32, f32, f32)| {
        el().key(key.to_owned())
            .absolute(left, top)
            .size(size, size)
            .radius(size / 2.0)
    };
    let sun = look
        .corona
        .into_iter()
        .fold(body("sun", SUN).fill(look.sun), El::box_shadow);
    let moon = body("moon", MOON)
        .fill(look.moon[2].1)
        .radial_gradient([0.6, 0.4], MOON_SHADE_RADIUS, look.moon)
        .box_shadow(look.limb);
    el().key("sky")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .inert()
        .a11y_hidden()
        .children(STARS.iter().enumerate().map(|(i, (x, y, r, alpha))| {
            el().key(format!("star-{i}"))
                .absolute(x * width / SKY_WIDTH - r, y - r)
                .size(r * 2.0, r * 2.0)
                .radius(*r)
                .fill(theme::star(*alpha))
        }))
        .child(
            el().key("eclipse")
                .absolute((width - ECLIPSE) / 2.0, ECLIPSE_TOP)
                .size(ECLIPSE, ECLIPSE)
                .radial_gradient([0.5, 0.5], HAZE_RADIUS, look.haze)
                .child(sun)
                .child(moon),
        )
}

fn message(s: &State, dark: &Dark, p: Palette) -> El {
    let (title, lead) = match dark {
        Dark::Searching => (
            "Your keyboard is in the dark.",
            "Plug in your Dark Project keyboard with its USB cable to bring it back.",
        ),
        Dark::Lost(_) => (
            "The keyboard went dark.",
            "It was unplugged or lost power. Plug it back in and pick up where you left off.",
        ),
        Dark::Unreachable(_) => (
            "Eclipse cannot reach USB devices.",
            "Quit Eclipse and open it again. If that does not help, restart the computer.",
        ),
        Dark::NotAllowed => (
            "Linux is hiding the keyboard.",
            "Your account may not use it yet. Click Allow access, and Linux asks for an administrator password so that Eclipse can add one small file that allows it.",
        ),
        Dark::Allowed => (
            "Access is allowed.",
            "Eclipse connects in a moment. If it does not, unplug the keyboard and plug it back in. If that does not help, restart the computer.",
        ),
    };
    col()
        .key("message")
        .items_center()
        .gap(12.0)
        .child(
            text(title)
                .key("headline")
                .role("heading")
                .font(HEADLINE)
                .color(p.text),
        )
        .child(
            text(lead)
                .key("lead")
                .w(TEXT_WIDTH)
                .font(LEAD)
                .color(p.muted)
                .align(Align::Center)
                .wrap(),
        )
        .children(links(s, dark, p))
        .children(s.notice.as_deref().map(|notice| line("notice", None, notice, p)))
        .children(revealed(s, dark, p))
}

fn links(s: &State, dark: &Dark, p: Palette) -> Option<El> {
    let hints = disclosure(
        s,
        "hints-link",
        "Not showing up?",
        Reveal::Hints,
        p.text,
        p.cap_edge,
        p,
    );
    let row = row().key("links").pt(6.0).gap(8.0).items_center().child(hints);
    match dark {
        Dark::Searching => Some(row),
        Dark::Lost(_) => Some(
            row.child(text("/").key("slash").a11y_hidden().font(LABEL).color(p.cap_edge))
                .child(disclosure(
                    s,
                    "details-link",
                    "Details",
                    Reveal::Details,
                    p.muted,
                    p.line,
                    p,
                )),
        ),
        Dark::NotAllowed => Some(ways_in(s, p)),
        Dark::Unreachable(_) | Dark::Allowed => None,
    }
}

fn ways_in(s: &State, p: Palette) -> El {
    let copy = widgets::button("copy-command", "Copy command", false, p, |_: &mut State| {}).on_press(
        |s: &mut State, tx: &mut Tx| {
            tx.copy(access::terminal_command());
            tx.announce(COPIED, LiveRegion::Polite);
            s.reveal = Some(Reveal::Copied);
        },
    );
    let allow = widgets::button("allow-access", "Allow access", true, p, access::allow);
    row()
        .key("links")
        .pt(8.0)
        .pb(4.0)
        .gap(10.0)
        .child(widgets::only_if(s.access != Access::Asking, allow))
        .child(copy)
}

fn disclosure(s: &State, key: &str, words: &str, reveal: Reveal, ink: Color, rule: Color, p: Palette) -> El {
    col()
        .key(key.to_owned())
        .role("button")
        .label(words.to_owned())
        .expanded(s.reveal == Some(reveal))
        .controls(REVEALED)
        .pb(3.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], rule)
        .hover_border(p.muted)
        .on_press(widgets::press(move |s: &mut State| s.toggle(reveal)))
        .child(text(words.to_uppercase()).font(TAB).color(ink))
}

fn revealed(s: &State, dark: &Dark, p: Palette) -> Option<El> {
    match (dark, s.reveal) {
        (Dark::NotAllowed, Some(Reveal::Copied)) => Some(line(REVEALED, None, COPIED, p)),
        (Dark::NotAllowed, _) => Some(line(REVEALED, None, s.access.message(), p)),
        (Dark::Unreachable(why), _) => Some(line(REVEALED, None, why, p)),
        (Dark::Lost(lost), Some(Reveal::Details)) => Some(line(
            REVEALED,
            Some(format!("{:02}:{:02}", lost.at.hour, lost.at.minute)),
            &lost.reason,
            p,
        )),
        (Dark::Searching | Dark::Lost(_), Some(Reveal::Hints)) => Some(hints(p)),
        _ => None,
    }
}

fn line(key: &str, time: Option<String>, reason: &str, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .pt(2.0)
        .gap(10.0)
        .items_center()
        .children(time.map(|time| text(time).key("time").font(DETAIL).color(p.faint)))
        .child(
            text(reason.to_owned())
                .key("reason")
                .max_w(TEXT_WIDTH)
                .font(DETAIL)
                .color(p.muted)
                .align(Align::Center)
                .wrap(),
        )
}

fn hints(p: Palette) -> El {
    col()
        .key(REVEALED)
        .pt(4.0)
        .gap(8.0)
        .items_center()
        .children(HINTS.iter().enumerate().map(|(i, hint)| {
            row()
                .key(format!("hint-{i}"))
                .gap(10.0)
                .items_center()
                .child(
                    text(format!("{:02}", i + 1))
                        .key("n")
                        .a11y_hidden()
                        .font(DETAIL)
                        .color(p.faint),
                )
                .child(text(*hint).key("t").font(BODY).color(p.muted))
        }))
}

fn stage(s: &State, dark: &Dark, column: f32) -> El {
    let lit = matches!(dark, Dark::Searching);
    let drawing = keyboard::resting(s.role_shown(), Board::fitting(column), |id| {
        lit && (id.starts_with("Key") || id.starts_with("Digit") || LIGHT.contains(&id))
    });
    el().key("stage").inert().a11y_hidden().child(if lit {
        drawing
    } else {
        drawing.layer_opacity(DIMMED)
    })
}
