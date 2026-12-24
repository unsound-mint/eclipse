pub mod keyboard;
pub mod keys;
pub mod lighting;
pub mod live_test;
pub mod profile;
pub mod profile_menu;
pub mod settings;
pub mod start;
pub mod widgets;

use rune::{Cx, El, HasPopup, ScrollSpec, Spring, col, el, icon, row, text};

use crate::model::{Dialog, Saving, State, Tab};
use crate::theme::{self, Palette, palette};
use widgets::{BODY, LABEL, NAME, TAB, WORDMARK};

const COLUMN: f32 = 835.0;
const MARGIN: f32 = 40.0;
const HAZE_HEIGHT: f32 = 380.0;
pub const HEADER_HEIGHT: f32 = 64.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    cx.keyboard_focus_only();
    let p = palette();
    let window = cx.window_size();
    let keys_shown = s.tab == Tab::Keys && s.snapshot.is_some();
    let drawer = if keys_shown && s.live_test {
        live_test::WIDTH
    } else {
        0.0
    };
    let column = (window.0 - drawer - MARGIN * 2.0).min(COLUMN);
    col()
        .key(widgets::ROOT)
        .w_full()
        .h_full()
        .fill(p.bg)
        .focusable(true)
        .focus_on_press()
        .on_physical_input(crate::tester::on_input)
        .child(
            row()
                .key("frame")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(
                    match s.snapshot {
                        Some(_) => main().child(haze()).child(page(s, p, column)),
                        None => main().child(start::view(s, p, window, column)),
                    }
                    .child(header(s, p, cx.titlebar_inset())),
                )
                .child(
                    row()
                        .key("drawer")
                        .h_full()
                        .animated_width(drawer, Spring::new(0.32, 0.0))
                        .clip_x()
                        .children((drawer > 0.0).then(|| live_test::drawer(s, p))),
                ),
        )
        .children((keys_shown && !s.live_test).then(|| live_test::handle(p, window)))
        .children(dialog(s, p))
}

fn main() -> El {
    col().key("main").grow(1.0).min_w(0.0).h_full()
}

fn haze() -> El {
    el().key("haze")
        .absolute(0.0, 0.0)
        .w_full()
        .h(HAZE_HEIGHT)
        .inert()
        .radial_gradient([0.5, 60.0 / HAZE_HEIGHT], [400.0, 320.0], theme::haze())
}

fn page(s: &State, p: Palette, column: f32) -> El {
    col()
        .key("page")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .key("content")
                .w_full()
                .items_center()
                .pt(HEADER_HEIGHT + 16.0)
                .pb(48.0)
                .child(
                    col()
                        .key("column")
                        .w(column)
                        .gap(16.0)
                        .child(notice(s, p))
                        .children(read_only(s, p))
                        .child(match s.tab {
                            Tab::Keys => keys::view(s, p, column),
                            Tab::Lighting => lighting::view(s, p, column),
                        }),
                ),
        )
}

fn dialog(s: &State, p: Palette) -> Option<El> {
    Some(match s.dialog.as_ref()? {
        Dialog::Profile { profile, name } => profile::view(s, *profile, name, p),
        Dialog::ProfileMenu => profile_menu::view(s, p),
        Dialog::Settings => settings::view(s, p),
    })
}

fn header(s: &State, p: Palette, traffic_lights: f32) -> El {
    let bar = row()
        .key("header")
        .absolute(0.0, 0.0)
        .w_full()
        .h(HEADER_HEIGHT)
        .px(MARGIN)
        .pl(MARGIN.max(traffic_lights + 20.0))
        .window_drag()
        .gap(40.0)
        .items_center()
        .child(
            text("ECLIPSE")
                .key("brand")
                .label("Eclipse")
                .font(WORDMARK)
                .color(p.text),
        );
    if s.snapshot.is_none() {
        return bar.child(row().key("spacer").grow(1.0)).child(
            row()
                .key("controls")
                .gap(20.0)
                .items_center()
                .children(start::status(s, p))
                .child(gear(p)),
        );
    }
    bar.child(
        widgets::tabs(
            "tabs",
            28.0,
            TAB,
            p.muted,
            [(Tab::Keys, "Keys"), (Tab::Lighting, "Lighting")]
                .into_iter()
                .map(|(tab, label)| {
                    let f: Box<dyn Fn(&mut State)> = Box::new(move |s: &mut State| s.tab = tab);
                    (format!("tab-{tab:?}"), label.to_owned(), s.tab == tab, f)
                })
                .collect(),
            p,
        )
        .label("Sections"),
    )
    .child(row().key("spacer").grow(1.0))
    .child(
        row()
            .key("controls")
            .gap(12.0)
            .items_center()
            .child(not_saved(s, p))
            .child(profile_trigger(s, p))
            .child(gear(p)),
    )
}

fn gear(p: Palette) -> El {
    widgets::round("settings", "Settings", 34.0, p)
        .on_press(widgets::press(|s: &mut State| s.open_settings()))
        .child(icon(&widgets::GEAR, 15.0).color(p.muted))
}

fn profile_trigger(s: &State, p: Palette) -> El {
    let live = s.active() == Some(s.editing);
    let name = s.settings.profile_name(s.editing);
    theme::pill()
        .into_iter()
        .fold(
            row()
                .key(profile_menu::TRIGGER)
                .role("button")
                .label(format!("Profile: {name}"))
                .has_popup(HasPopup::Menu)
                .expanded(s.dialog == Some(Dialog::ProfileMenu))
                .controls(profile_menu::MENU)
                .h(34.0)
                .pl(14.0)
                .pr(12.0)
                .gap(10.0)
                .items_center()
                .radius(17.0)
                .fill(p.panel)
                .hover_fill(p.raised),
            El::box_shadow,
        )
        .on_press(widgets::press(|s: &mut State| s.open_profile_menu()))
        .children(live.then(|| widgets::lit_dot("live", p)))
        .child(text("PROFILE").key("label").font(LABEL).color(p.muted))
        .child(text(name).key("name").font(NAME).color(p.text))
        .child(icon(&widgets::CHEVRON_DOWN, 14.0).color(p.muted))
}

fn not_saved(s: &State, p: Palette) -> El {
    match &s.saving {
        Saving::Failed(why) => widgets::badge("saving", "Not saved", p.bad, p).help(why.clone()),
        _ => row().key("saving"),
    }
}

fn notice(s: &State, p: Palette) -> El {
    let Some(message) = s.notice.clone() else {
        return row().key("notice");
    };
    row()
        .key("notice")
        .w_full()
        .padding(12.0)
        .radius(10.0)
        .fill(p.raised)
        .border(1.0, p.bad)
        .child(text(message).key("text").font(BODY).color(p.text).wrap())
}

fn read_only(s: &State, p: Palette) -> Option<El> {
    let snapshot = s.snapshot.as_ref().filter(|snap| !snap.identity.writable())?;
    let notice = row()
        .key("read-only")
        .w_full()
        .padding(12.0)
        .radius(10.0)
        .fill(p.raised)
        .border(1.0, p.warn)
        .child(
            text(snapshot.identity.read_only_notice())
                .key("text")
                .font(BODY)
                .color(p.text)
                .wrap(),
        );
    Some(notice)
}
