use std::process::{Command, Output, Stdio};

use rune::LiveRegion;

use crate::model::{Reveal, State};

const RULE: &str = include_str!("../linux/70-eclipse.rules");
const RULE_FILE: &str = "/etc/udev/rules.d/70-eclipse.rules";
const DISMISSED: i32 = 126;
const REJECTED: &str = "Not authorized";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Access {
    #[default]
    Refused,
    Asking,
    Dismissed,
    Rejected,
    Failed(String),
    Allowed,
}

impl Access {
    pub fn message(&self) -> &'static str {
        match self {
            Access::Refused => "If no password window opens, copy the command and run it in a terminal.",
            Access::Asking => {
                "Waiting for the password. If no window opened, copy the command and run it in a terminal."
            }
            Access::Dismissed => "Nothing was changed.",
            Access::Rejected => "The password was not accepted. Click Allow access to try again.",
            Access::Failed(_) => "That did not work. Copy the command and run it in a terminal instead.",
            Access::Allowed => "Access is allowed.",
        }
    }
}

pub fn terminal_command() -> String {
    format!(
        "echo '{}' | sudo tee {RULE_FILE} && sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw",
        RULE.trim_end()
    )
}

fn script() -> String {
    format!(
        "umask 022 && echo '{}' > {RULE_FILE} && udevadm control --reload && udevadm trigger --subsystem-match=hidraw",
        RULE.trim_end()
    )
}

fn outcome(answer: std::io::Result<Output>) -> Access {
    let output = match answer {
        Ok(output) => output,
        Err(e) => return Access::Failed(format!("pkexec: {e}")),
    };
    match output.status.code() {
        Some(0) => Access::Allowed,
        Some(DISMISSED) => Access::Dismissed,
        _ => {
            let said = String::from_utf8_lossy(&output.stderr);
            if said.contains(REJECTED) {
                return Access::Rejected;
            }
            let why = said.lines().map(str::trim).find(|line| !line.is_empty());
            Access::Failed(why.map_or_else(
                || output.status.to_string(),
                |line| line.trim_end_matches('.').to_owned(),
            ))
        }
    }
}

fn ask() -> Access {
    outcome(
        Command::new("pkexec")
            .args(["--disable-internal-agent", "/bin/sh", "-c", &script()])
            .stdin(Stdio::null())
            .output(),
    )
}

fn answered(s: &mut State, access: Access) -> bool {
    if s.access != Access::Asking {
        return false;
    }
    if s.reveal == Some(Reveal::Copied) {
        s.reveal = None;
    }
    s.access = access;
    true
}

pub fn allow(s: &mut State) {
    let Some(app) = s.app.clone() else { return };
    s.access = Access::Asking;
    s.reveal = None;
    let spawned = std::thread::Builder::new()
        .name("eclipse-access".into())
        .spawn(move || {
            let access = ask();
            if let Access::Failed(why) = &access {
                crate::log::line(&format!("Could not add the udev rule: {why}"));
            }
            app.update(move |s, tx| {
                if answered(s, access) {
                    tx.announce(s.access.message(), LiveRegion::Polite);
                }
            });
        });
    if let Err(e) = spawned {
        s.access = Access::Failed(e.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_commands_write_the_packaged_rule_whole() {
        let rule = RULE.trim_end();
        assert!(!rule.contains(['\'', '\n']));
        for command in [terminal_command(), script()] {
            assert!(command.contains(&format!("echo '{rule}'")));
            assert!(command.contains(RULE_FILE));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_closed_window_a_wrong_password_and_a_failure_are_told_apart() {
        use std::os::unix::process::ExitStatusExt;
        let answer = |code: i32, said: &str| {
            outcome(Ok(Output {
                status: std::process::ExitStatus::from_raw(code << 8),
                stdout: Vec::new(),
                stderr: said.into(),
            }))
        };
        assert_eq!(answer(0, ""), Access::Allowed);
        assert_eq!(
            answer(126, "Error executing command as another user: Request dismissed"),
            Access::Dismissed
        );
        assert_eq!(
            answer(
                127,
                "Error executing command as another user: Not authorized\n\nThis incident has been reported.\n"
            ),
            Access::Rejected
        );
        assert_eq!(
            answer(127, "\nError: No authentication agent found.\n"),
            Access::Failed("Error: No authentication agent found".into())
        );
    }

    #[test]
    fn a_system_without_pkexec_points_at_the_command() {
        let missing = outcome(Err(std::io::ErrorKind::NotFound.into()));
        assert!(missing.message().contains("Copy the command"));
    }

    #[test]
    fn an_answer_replaces_the_copied_line_but_not_a_newer_state() {
        let mut s = State::new(crate::settings::Settings::memory());
        s.access = Access::Asking;
        s.reveal = Some(Reveal::Copied);
        assert!(answered(&mut s, Access::Dismissed));
        assert_eq!((&s.access, s.reveal), (&Access::Dismissed, None));

        s.access = Access::Refused;
        assert!(!answered(&mut s, Access::Dismissed));
        assert_eq!(s.access, Access::Refused);
    }
}
