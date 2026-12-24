use rune::login_item::{LoginItemOptions, LoginItemStatus, set_enabled_with, status_with};

use crate::BACKGROUND;
use crate::model::State;
use crate::settings::APP_ID;

pub const AGENT_PLIST: &str = "dev.eclipse-panel.app.agent.plist";

const WAITS_FOR_APPROVAL: &str = "The system has Eclipse switched off in its own list of login apps. Allow it there to open Eclipse at login.";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Login {
    pub on: bool,
    pub problem: Option<String>,
}

fn options() -> LoginItemOptions {
    LoginItemOptions::new()
        .app_id(APP_ID)
        .display_name("Eclipse")
        .arg(BACKGROUND)
        .macos_agent_plist(AGENT_PLIST)
}

fn shown(status: LoginItemStatus) -> Login {
    Login {
        on: status.is_enabled(),
        problem: (status == LoginItemStatus::RequiresApproval).then(|| WAITS_FOR_APPROVAL.to_owned()),
    }
}

fn apply(on: bool) -> Login {
    match set_enabled_with(on, &options()) {
        Ok(status) => shown(status),
        Err(e) => {
            let problem = format!("Could not change Open at login: {e}");
            crate::log::line(&problem);
            Login {
                on: !on,
                problem: Some(problem),
            }
        }
    }
}

fn run(s: &mut State, work: impl FnOnce() -> Login + Send + 'static) {
    let Some(app) = s.app.clone() else { return };
    let spawned = std::thread::Builder::new()
        .name("eclipse-login-item".into())
        .spawn(move || {
            let login = work();
            app.update(move |s, _| s.login = login);
        });
    if let Err(e) = spawned {
        s.login.problem = Some(format!("Could not reach the login settings: {e}"));
    }
}

pub fn refresh(s: &mut State) {
    run(s, || shown(status_with(&options())));
}

pub fn toggle(s: &mut State) {
    let on = !s.login.on;
    run(s, move || apply(on));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_login_item_the_system_holds_back_is_not_shown_as_on() {
        let login = shown(LoginItemStatus::RequiresApproval);
        assert!(!login.on);
        assert!(login.problem.is_some());
        assert_eq!(
            shown(LoginItemStatus::Enabled),
            Login {
                on: true,
                problem: None
            }
        );
        assert_eq!(shown(LoginItemStatus::Disabled), Login::default());
    }
}
