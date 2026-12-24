use eclipse_protocol::{Layer, Profile};
use rune::{Color, El, TextEdit, Tx, col, el, row, text, text_input};

use crate::model::{Dialog, State};
use crate::presets;
use crate::settings::Role;
use crate::theme::{self, Palette};
use crate::view::widgets::{self, HEADLINE, LABEL};

const USED_WITH: &str = "Picks the key names shown on the caps.";

const MAC_LAYOUT: &str =
    "⌘ Command next to the space bar, ⌥ Option outside it. The right Alt stays ⌥ for Polish letters.";

const MAC_FUNCTION_ROW: &str = "F1 to F12 do what they do on a Mac: brightness, Mission Control, Spotlight, dictation, Do Not Disturb, media and volume. Fn + F1 to F12 gives plain F-keys.";

pub fn view(s: &State, profile: Profile, name: &TextEdit, p: Palette) -> El {
    let Some(snapshot) = &s.snapshot else {
        return el().key("backdrop");
    };
    let state = snapshot.profile(profile);
    let mac = presets::has_mac_layout(&state.base);
    let function_row = presets::has_mac_function_row(&state.base, &state.fn_layer);
    let base_changes = presets::changed_keys(&state.base, Layer::Base);
    let fn_changes = presets::changed_keys(&state.fn_layer, Layer::Fn);
    let role = s.settings.role(profile);
    let shown = s.settings.profile_name(profile);
    let writable = s.writable();
    widgets::dialog(
        "profile-dialog",
        "Edit profile",
        col()
            .key("body")
            .w_full()
            .child(widgets::caption(
                &format!("Profile {} on the keyboard", profile.number()),
                p,
            ))
            .child(
                row()
                    .key("name-field")
                    .w_full()
                    .pt(10.0)
                    .pb(12.0)
                    .gap(12.0)
                    .items_center()
                    .border_sides([0.0, 0.0, 1.0, 0.0], p.cap_edge)
                    .child(
                        text_input(name, HEADLINE)
                            .key("name")
                            .label("Name")
                            .grow(1.0)
                            .min_w(0.0)
                            .single_line()
                            .autofocus()
                            .color(p.text)
                            .caret_color(p.accent)
                            .placeholder(shown, p.faint)
                            .on_edit_opt(|s: &mut State| match &mut s.dialog {
                                Some(Dialog::Profile { name, .. }) => Some(name.as_mut()),
                                _ => None,
                            })
                            .on_submit(|s: &mut State, tx: &mut Tx| {
                                s.close_dialog();
                                widgets::settle(s, tx);
                            }),
                    )
                    .child(
                        text("RENAME")
                            .key("hint")
                            .a11y_hidden()
                            .font(LABEL)
                            .color(p.cap_edge),
                    ),
            )
            .child(
                col()
                    .key("rows")
                    .w_full()
                    .pt(8.0)
                    .child(widgets::setting(
                        "roles-row",
                        "Used with",
                        USED_WITH,
                        roles(profile, role, p),
                        p,
                    ))
                    .child(widgets::setting(
                        "mac",
                        "Mac layout",
                        MAC_LAYOUT,
                        widgets::only_if(
                            writable,
                            widgets::toggle("mac-toggle", mac, p, move |s: &mut State| {
                                s.set_mac_layout(profile, !mac);
                            })
                            .label("Mac layout"),
                        ),
                        p,
                    ))
                    .child(widgets::setting(
                        "mac-function-row",
                        "Mac function row",
                        MAC_FUNCTION_ROW,
                        widgets::only_if(
                            writable,
                            widgets::toggle(
                                "mac-function-row-toggle",
                                function_row,
                                p,
                                move |s: &mut State| {
                                    s.set_mac_function_row(profile, !function_row);
                                },
                            )
                            .label("Mac function row"),
                        ),
                        p,
                    ))
                    .child(widgets::setting(
                        "keys-row",
                        "Keys",
                        &summary(base_changes, fn_changes),
                        if writable && base_changes + fn_changes > 0 {
                            action(
                                "factory",
                                "Restore factory keys",
                                p.text,
                                Some(p.cap_edge),
                                move |s: &mut State| s.restore_factory_keys(profile),
                            )
                        } else {
                            row().key("factory")
                        },
                        p,
                    )),
            )
            .child(
                row()
                    .key("actions")
                    .w_full()
                    .pt(22.0)
                    .items_center()
                    .children(writable.then(|| {
                        action("remove", "Remove profile", p.bad, None, move |s: &mut State| {
                            s.remove_profile(profile)
                        })
                    }))
                    .child(row().key("spacer").grow(1.0))
                    .child(widgets::done(p)),
            ),
        p,
    )
}

fn roles(profile: Profile, role: Option<Role>, p: Palette) -> El {
    row()
        .key("roles")
        .role("radiogroup")
        .label("Used with")
        .padding(3.0)
        .gap(2.0)
        .radius(18.0)
        .fill(p.well)
        .border(1.0, p.line)
        .children(Role::ALL.into_iter().map(|r| {
            let on = role == Some(r);
            let segment = row()
                .key(format!("role-{}", r.label()))
                .role("radio")
                .label(r.label())
                .checked(on)
                .h(30.0)
                .px(14.0)
                .center()
                .radius(15.0)
                .on_press(widgets::press(move |s: &mut State| s.toggle_role(profile, r)))
                .child(
                    text(r.label().to_uppercase())
                        .font(LABEL)
                        .color(if on { p.ink } else { p.muted }),
                );
            if on {
                segment.fill(p.accent).box_shadow(theme::glow(16.0, 0xfff4e266))
            } else {
                segment.hover_fill(p.raised)
            }
        }))
}

fn action(
    key: &str,
    label: &str,
    color: Color,
    underline: Option<Color>,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let link = col()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .pb(3.0)
        .on_press(widgets::press(f))
        .child(text(label.to_uppercase()).font(LABEL).color(color));
    match underline {
        Some(line) => link.border_sides([0.0, 0.0, 1.0, 0.0], line).hover_border(color),
        None => link,
    }
}

fn summary(base: usize, fn_layer: usize) -> String {
    match (base, fn_layer) {
        (0, 0) => "Every key matches the factory layout.".to_owned(),
        (b, 0) => format!("{b} {} from the factory layout.", keys_differ(b)),
        (0, f) => format!("{f} Fn-layer {} from the factory layout.", keys_differ(f)),
        (b, f) => format!(
            "{b} {} and {f} Fn-layer {} differ from the factory layout.",
            plural(b),
            plural(f)
        ),
    }
}

fn keys_differ(n: usize) -> &'static str {
    if n == 1 { "key differs" } else { "keys differ" }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "key" } else { "keys" }
}
