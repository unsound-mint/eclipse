use eclipse_protocol::{Action, Layer, key_in_slot};
use rune::{El, Span, Tx, col, el, icon, row, text, text_input};

use crate::labels;
use crate::model::{Group, State};
use crate::settings::Role;
use crate::theme::{self, Palette};
use crate::view::keyboard::{self, Board};
use crate::view::widgets::{self, BODY, FIELD, GROUP, HEADLINE, MONO, OVERLINE, SHORTCUT, TAB};

pub const SEARCH: &str = "search-input";

const SHORTCUT_HINT: &str = if cfg!(target_os = "macos") {
    "⌘F"
} else {
    "Ctrl F"
};

const SHORTCUT_KEYS: [&str; 2] = if cfg!(target_os = "macos") {
    ["⌘", "F"]
} else {
    ["Ctrl", "F"]
};

pub fn view(s: &State, p: Palette, width: f32) -> El {
    let board = Board::fitting(width);
    col()
        .key("keys")
        .w(width)
        .child(
            row()
                .key("board-row")
                .w_full()
                .justify_center()
                .child(keyboard::on_layout(s, p, || keyboard::view(s, board))),
        )
        .child(toolbar(s, p))
        .child(below(s, p))
}

fn toolbar(s: &State, p: Palette) -> El {
    row()
        .key("toolbar")
        .w_full()
        .pt(20.0)
        .gap(20.0)
        .items_center()
        .child(
            row()
                .key("layer")
                .role("radiogroup")
                .label("Layer")
                .gap(18.0)
                .items_center()
                .child(layer_tab(s, p, Layer::Base, "Base layer"))
                .child(el().key("divider").size(1.0, 12.0).fill(p.line))
                .child(layer_tab(s, p, Layer::Fn, "Fn layer")),
        )
        .child(row().key("spacer").grow(1.0))
        .child(hint(s, p))
}

fn layer_tab(s: &State, p: Palette, layer: Layer, label: &str) -> El {
    let on = s.layer == layer;
    text(label.to_uppercase())
        .key(format!("layer-{layer:?}"))
        .role("radio")
        .label(label.to_owned())
        .checked(on)
        .font(TAB)
        .color(if on { p.text } else { p.faint })
        .on_press(widgets::press(move |s: &mut State| s.layer = layer))
}

fn hint(s: &State, p: Palette) -> El {
    let (said, aside) = if s.layer == Layer::Fn {
        (
            "Keys on this layer work while you hold Fn, the Dark Project key.",
            "",
        )
    } else if !s.writable() {
        (
            "Click a key to see what it sends.",
            " Lit keys differ from the factory layout.",
        )
    } else {
        (
            "Click a key to change what it sends.",
            " Lit keys differ from the factory layout.",
        )
    };
    let line = format!("{said}{aside}");
    text(line.clone())
        .key("hint")
        .font(BODY)
        .color(p.muted)
        .spans(vec![Span::new(said.len(), line.len()).color(p.faint)])
}

fn below(s: &State, p: Palette) -> El {
    let below = col().key("below").w_full().pt(36.0).gap(10.0);
    let Some(slot) = s.selected else {
        let line = if s.writable() {
            "Click any key on the keyboard above to change what it sends."
        } else {
            "Click any key on the keyboard above to see what it sends."
        };
        return below
            .child(text("Pick a key").key("headline").font(HEADLINE).color(p.muted))
            .child(text(line).key("empty").font(BODY).color(p.muted));
    };
    let role = s.role_shown();
    let current = s.action(slot);
    let factory = s.factory_action(slot);
    let shown = |action: Option<Action>| action.map_or_else(|| "—".to_owned(), |a| labels::describe(a, role));
    let fn_context = (s.layer == Layer::Fn).then(|| {
        let id = key_in_slot(slot).map_or("?", |k| k.id);
        text(format!("FN + {}", keyboard::physical_label(id).to_uppercase()))
            .key("context")
            .font(TAB)
            .color(p.faint)
    });
    let restore = (current != factory && s.writable()).then(|| {
        row().key("restore-row").child(widgets::link(
            "restore",
            "Restore to",
            Some(&shown(factory)),
            p,
            move |s: &mut State| {
                if let Some(action) = s.factory_action(slot) {
                    s.assign(slot, action);
                }
            },
        ))
    });
    below
        .children(fn_context)
        .child(text(shown(current)).key("headline").font(HEADLINE).color(p.text))
        .children(restore)
        .children(
            current
                .and_then(|a| labels::note(a, role))
                .map(|note| text(note).key("note").font(BODY).color(p.warn).wrap()),
        )
        .child(pick(s, p, slot, current, role))
}

fn pick(s: &State, p: Palette, slot: usize, current: Option<Action>, role: Role) -> El {
    let query = s.search.text.trim().to_lowercase();
    let found = labels::search(&query, role);
    col()
        .key("pick")
        .w_full()
        .pt(18.0)
        .gap(16.0)
        .child(
            row()
                .key("filter")
                .w_full()
                .gap(24.0)
                .items_center()
                .child(search_field(s, p))
                .child(if query.is_empty() {
                    group_tabs(s, p)
                } else {
                    text(count(found.iter().map(|(_, a)| a.len()).sum()))
                        .key("count")
                        .font(MONO)
                        .color(p.muted)
                }),
        )
        .child(if query.is_empty() {
            choices(s, p, slot, current, role)
        } else {
            widgets::only_if(s.writable(), results(p, slot, current, role, &query, found))
        })
}

fn count(n: usize) -> String {
    match n {
        0 => "NO KEY MATCHES".to_owned(),
        1 => "1 RESULT IN ALL GROUPS".to_owned(),
        n => format!("{n} RESULTS IN ALL GROUPS"),
    }
}

fn search_field(s: &State, p: Palette) -> El {
    let look = theme::search_field(s.search.focused);
    look.shadows
        .into_iter()
        .fold(
            row()
                .key("search")
                .w(240.0)
                .h(34.0)
                .pl(12.0)
                .pr(6.0)
                .gap(9.0)
                .items_center()
                .radius(17.0)
                .fill(look.fill),
            El::box_shadow,
        )
        .child(icon(&widgets::SEARCH, 14.0).color(p.muted))
        .child(
            text_input(&s.search, FIELD)
                .key(SEARCH)
                .label("Search keys")
                .grow(1.0)
                .min_w(0.0)
                .single_line()
                .color(p.text)
                .caret_color(p.accent)
                .placeholder("Search any key…", p.faint)
                .shortcut_hint(SHORTCUT_HINT)
                .on_edit(|s: &mut State| &mut s.search),
        )
        .child(if s.search.text.is_empty() {
            row()
                .key("shortcut")
                .a11y_hidden()
                .gap(3.0)
                .items_center()
                .children(SHORTCUT_KEYS.into_iter().enumerate().map(|(i, key)| {
                    row()
                        .key(format!("kbd-{i}"))
                        .h(20.0)
                        .min_w(20.0)
                        .px(5.0)
                        .center()
                        .radius(5.0)
                        .fill(p.raised)
                        .box_shadow(theme::ring(0x2a2a2aff))
                        .child(text(key).font(SHORTCUT).color(p.muted))
                }))
        } else {
            row()
                .key("clear")
                .role("button")
                .label("Clear search")
                .help("Clear search")
                .size(22.0, 22.0)
                .center()
                .radius(11.0)
                .fill(theme::clear_button())
                .hover_fill(p.line)
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.clear_search();
                    tx.focus(SEARCH, false);
                })
                .child(icon(&widgets::CROSS, 8.0).color(theme::control_ink()))
        })
}

fn group_tabs(s: &State, p: Palette) -> El {
    widgets::tabs(
        "groups",
        16.0,
        GROUP,
        p.faint,
        Group::ALL
            .into_iter()
            .map(|g| {
                let f: Box<dyn Fn(&mut State)> = Box::new(move |s: &mut State| s.group = g);
                (format!("group-{g:?}"), g.label().to_owned(), s.group == g, f)
            })
            .collect(),
        p,
    )
    .label("Key groups")
    .grow(1.0)
    .min_w(0.0)
}

fn choices(s: &State, p: Palette, slot: usize, current: Option<Action>, role: Role) -> El {
    let choices = row().key("choices").w_full().gap(8.0).flex_wrap().children(
        labels::choices(s.group, role)
            .into_iter()
            .enumerate()
            .map(|(i, action)| {
                widgets::chip(
                    format!("choice-{i}"),
                    labels::choice(action, role),
                    current == Some(action),
                    p,
                    move |s: &mut State| s.assign(slot, action),
                )
                .help(labels::describe(action, role))
            }),
    );
    widgets::only_if(s.writable(), choices)
}

fn results(
    p: Palette,
    slot: usize,
    current: Option<Action>,
    role: Role,
    query: &str,
    found: Vec<(Group, Vec<Action>)>,
) -> El {
    row()
        .key("results")
        .w_full()
        .gaps(16.0, 36.0)
        .flex_wrap()
        .children(found.into_iter().map(|(group, actions)| {
            col()
                .key(format!("found-{group:?}"))
                .gap(10.0)
                .child(
                    text(group.label().to_uppercase())
                        .key("group")
                        .font(OVERLINE)
                        .color(p.faint),
                )
                .child(
                    row()
                        .key("pills")
                        .gap(8.0)
                        .flex_wrap()
                        .children(actions.into_iter().enumerate().map(|(i, action)| {
                            let on = current == Some(action);
                            let choice = labels::choice(action, role);
                            let label = if choice.to_lowercase().contains(query) {
                                choice
                            } else {
                                labels::describe(action, role)
                            };
                            let mark = mark(&label, query);
                            widgets::pill(format!("result-{i}"), on, p)
                                .label(label.clone())
                                .help(labels::describe(action, role))
                                .on_press(widgets::press(move |s: &mut State| s.assign(slot, action)))
                                .child(widgets::marked(label, mark, on, p))
                        })),
                )
        }))
}

fn mark(label: &str, query: &str) -> Option<std::ops::Range<usize>> {
    let lower = label.to_lowercase();
    if lower.len() != label.len() {
        return None;
    }
    lower.find(query).map(|start| start..start + query.len())
}
