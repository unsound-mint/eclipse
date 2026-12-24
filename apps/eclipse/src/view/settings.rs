use rune::{El, Span, TextStyle, col, row, text};

use crate::model::State;
use crate::settings::Role;
use crate::theme::Palette;
use crate::tray::TRAY;
use crate::updater::{Update, VERSION};
use crate::view::widgets::{self, BODY, LABEL, ROW};

const TITLE: TextStyle = TextStyle::new(34.0, 700.0).tracking(-1.36).lh(40.0);

pub fn view(s: &State, p: Palette) -> El {
    let this = Role::of_this_computer();
    let target = s.settings.profile_for(this).map_or_else(
        || {
            format!(
                "No profile is used with {} yet. Mark one in Edit profile.",
                this.label()
            )
        },
        |profile| {
            format!(
                "Selects “{}”, the profile used with {}, whenever the keyboard appears.",
                s.settings.profile_name(profile),
                this.label()
            )
        },
    );
    widgets::dialog(
        "settings-dialog",
        "Settings",
        col()
            .key("body")
            .w_full()
            .child(text("Settings").key("title").font(TITLE).color(p.text))
            .child(
                col()
                    .key("this-computer")
                    .w_full()
                    .pt(22.0)
                    .child(col().key("heading").pb(4.0).child(widgets::caption("This computer", p)))
                    .child(widgets::setting(
                        "auto",
                        "Switch profile when the keyboard connects",
                        &target,
                        widgets::toggle("auto-toggle", s.settings.auto_switch(), p, |s: &mut State| {
                            let on = !s.settings.auto_switch();
                            s.settings.set_auto_switch(on);
                            if on && let Some(target) = s.settings.target().get() {
                                s.select_profile(target);
                            }
                        })
                        .label("Switch profile when the keyboard connects"),
                        p,
                    ))
                    .child(widgets::setting(
                        "login",
                        "Open at login",
                        &s.login.problem.clone().unwrap_or_else(|| {
                            format!("Starts Eclipse in the {TRAY} so the switch above happens without opening this window.")
                        }),
                        widgets::toggle(
                            "login-toggle",
                            s.login.on,
                            p,
                            crate::login::toggle,
                        )
                        .label("Open at login"),
                        p,
                    )),
            )
            .child(
                col()
                    .key("keyboard-section")
                    .w_full()
                    .pt(26.0)
                    .child(col().key("heading").pb(14.0).child(widgets::caption("Keyboard", p)))
                    .child(keyboard(s, p))
                    .child(backups(s, p)),
            )
            .child(
                col()
                    .key("eclipse")
                    .w_full()
                    .pt(26.0)
                    .child(col().key("heading").pb(4.0).child(widgets::caption("Eclipse", p)))
                    .child(widgets::setting(
                        "update",
                        &format!("Version {VERSION}"),
                        &update_detail(s.updater.status()),
                        update_control(s.updater.status(), p),
                        p,
                    )),
            )
            .child(
                col()
                    .key("actions")
                    .w_full()
                    .pt(26.0)
                    .items_end()
                    .child(widgets::done(p)),
            ),
        p,
    )
}

fn keyboard(s: &State, p: Palette) -> El {
    let Some(snapshot) = &s.snapshot else {
        return text("No keyboard connected.")
            .key("keyboard")
            .font(ROW)
            .color(p.muted);
    };
    let fw = snapshot.firmware;
    row()
        .key("keyboard")
        .w_full()
        .gap(10.0)
        .items_center()
        .child(widgets::lit_dot("connected", p))
        .child(
            text(snapshot.identity.name().to_owned())
                .key("name")
                .font(ROW)
                .color(p.text),
        )
        .child(row().key("spacer").grow(1.0))
        .child(
            text(format!("FIRMWARE {:x}.{:02x}", fw >> 8, fw & 0xff))
                .key("firmware")
                .font(LABEL)
                .color(p.muted),
        )
}

fn backups(s: &State, p: Palette) -> El {
    let (sentence, spans) = match s.settings.backup_dir() {
        Some(dir) => {
            let lead = "The first time Eclipse meets your keyboard it saves a backup to ";
            let sentence = format!("{lead}{}", dir.display());
            let path = Span::new(lead.len(), sentence.len())
                .mono()
                .size(12.0)
                .color(p.text);
            (sentence, vec![path])
        }
        None => ("Backups are off: no settings folder.".to_owned(), Vec::new()),
    };
    text(sentence)
        .key("backups")
        .w_full()
        .pt(10.0)
        .font(BODY.lh(19.0))
        .color(p.muted)
        .spans(spans)
        .wrap()
}

fn update_detail(update: &Update) -> String {
    match update {
        Update::Off if cfg!(target_os = "macos") => {
            "Updates install only in Eclipse from the disk image.".to_owned()
        }
        Update::Off => {
            "This build does not update itself. Get a new version where you got this one.".to_owned()
        }
        Update::Idle => "Eclipse looks for a new version when it starts and every six hours.".to_owned(),
        Update::Checking => "Looking for a new version…".to_owned(),
        Update::UpToDate => "This is the latest version.".to_owned(),
        Update::Downloading {
            version,
            percent: Some(percent),
        } => format!("Downloading Eclipse {version}… {percent}%"),
        Update::Downloading { version, .. } => format!("Downloading Eclipse {version}…"),
        Update::Ready(version) => {
            format!("Eclipse {version} is downloaded and checked. Restart to use it.")
        }
        Update::Manual(version) => format!(
            "Eclipse {version} is out. Eclipse cannot replace itself where it is now, so download it and drag it to Applications."
        ),
        Update::Installing(version) => format!("Installing Eclipse {version}…"),
        Update::Failed(why) => format!("The update failed: {why}"),
    }
}

fn update_control(update: &Update, p: Palette) -> El {
    match update {
        Update::Ready(_) => {
            widgets::button("update-button", "Restart to update", true, p, |s: &mut State| {
                s.install_update()
            })
        }
        Update::Manual(_) => widgets::button("update-button", "Download", true, p, |s: &mut State| {
            s.install_update()
        }),
        Update::Idle | Update::UpToDate | Update::Failed(_) => {
            widgets::button("update-button", "Check for updates", false, p, |s: &mut State| {
                s.check_for_updates()
            })
        }
        Update::Off | Update::Checking | Update::Downloading { .. } | Update::Installing(_) => {
            row().key("update-button")
        }
    }
}
