use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eclipse_protocol::Profile;
use rune::prefs::Prefs;

pub const APP_ID: &str = "dev.eclipse-panel.app";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Windows,
    Mac,
}

impl Role {
    pub const ALL: [Role; 2] = [Role::Windows, Role::Mac];

    pub fn label(self) -> &'static str {
        match self {
            Role::Windows if cfg!(target_os = "linux") => "Linux",
            Role::Windows => "Windows",
            Role::Mac => "Mac",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Role::Windows => "windows",
            Role::Mac => "mac",
        }
    }

    fn from_key(key: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.key() == key)
    }

    pub fn of_this_computer() -> Role {
        if cfg!(target_os = "macos") {
            Role::Mac
        } else {
            Role::Windows
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AutoTarget(Arc<Mutex<Option<Profile>>>);

impl AutoTarget {
    pub fn get(&self) -> Option<Profile> {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn set(&self, profile: Option<Profile>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = profile;
    }
}

#[derive(Debug)]
pub struct Settings {
    prefs: Prefs,
    roles: [Option<Role>; 3],
    names: [Option<String>; 3],
    auto_switch: bool,
    target: AutoTarget,
}

impl Settings {
    pub fn load() -> Settings {
        Self::from_prefs(Prefs::open(APP_ID))
    }

    pub fn memory() -> Settings {
        Self::from_prefs(Prefs::memory())
    }

    fn from_prefs(prefs: Prefs) -> Settings {
        let defaults = [Some(Role::Windows), Some(Role::Mac), None];
        let roles = Profile::ALL.map(|p| match prefs.get::<String>(&role_key(p)) {
            Some(key) => Role::from_key(&key),
            None => defaults[p.index()],
        });
        let names = Profile::ALL.map(|p| prefs.get::<String>(&name_key(p)).and_then(|n| custom_name(&n)));
        let auto_switch = prefs.get::<bool>("auto_switch").unwrap_or(false);
        let settings = Settings {
            prefs,
            roles,
            names,
            auto_switch,
            target: AutoTarget::default(),
        };
        settings.target.set(settings.compute_target());
        settings
    }

    pub fn target(&self) -> AutoTarget {
        self.target.clone()
    }

    pub fn role(&self, profile: Profile) -> Option<Role> {
        self.roles[profile.index()]
    }

    pub fn set_role(&mut self, profile: Profile, role: Option<Role>) {
        for other in Profile::ALL {
            if other != profile && role.is_some() && self.roles[other.index()] == role {
                self.roles[other.index()] = None;
                self.save_role(other);
            }
        }
        self.roles[profile.index()] = role;
        self.save_role(profile);
        self.target.set(self.compute_target());
    }

    fn save_role(&mut self, profile: Profile) {
        let value = self.roles[profile.index()].map_or("", Role::key).to_owned();
        if let Err(e) = self.prefs.set(&role_key(profile), &value) {
            crate::log::line(&format!("Could not save the profile role: {e:?}"));
        }
    }

    pub fn name(&self, profile: Profile) -> Option<&str> {
        self.names[profile.index()].as_deref()
    }

    pub fn set_name(&mut self, profile: Profile, name: &str) {
        let name = custom_name(name);
        if self.names[profile.index()] == name {
            return;
        }
        let value = name.clone().unwrap_or_default();
        self.names[profile.index()] = name;
        if let Err(e) = self.prefs.set(&name_key(profile), &value) {
            crate::log::line(&format!("Could not save the profile name: {e:?}"));
        }
    }

    pub fn auto_switch(&self) -> bool {
        self.auto_switch
    }

    pub fn set_auto_switch(&mut self, on: bool) {
        self.auto_switch = on;
        if let Err(e) = self.prefs.set("auto_switch", &on) {
            crate::log::line(&format!("Could not save auto switch: {e:?}"));
        }
        self.target.set(self.compute_target());
    }

    pub fn profile_for(&self, role: Role) -> Option<Profile> {
        Profile::ALL
            .into_iter()
            .find(|p| self.roles[p.index()] == Some(role))
    }

    fn compute_target(&self) -> Option<Profile> {
        if self.auto_switch {
            self.profile_for(Role::of_this_computer())
        } else {
            None
        }
    }

    pub fn backup_dir(&self) -> Option<PathBuf> {
        folder(&self.prefs).map(|dir| dir.join("backups"))
    }

    pub fn profile_name(&self, profile: Profile) -> String {
        match (self.name(profile), self.role(profile)) {
            (Some(name), _) => name.to_owned(),
            (None, Some(role)) => role.label().to_owned(),
            (None, None) => format!("Profile {}", profile.number()),
        }
    }
}

pub fn log_file() -> Option<PathBuf> {
    folder(&Prefs::open(APP_ID)).map(|dir| dir.join("eclipse.log"))
}

fn folder(prefs: &Prefs) -> Option<PathBuf> {
    prefs.path().and_then(Path::parent).map(Path::to_path_buf)
}

fn role_key(profile: Profile) -> String {
    format!("role.{}", profile.number())
}

fn name_key(profile: Profile) -> String {
    format!("name.{}", profile.number())
}

fn custom_name(name: &str) -> Option<String> {
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(n: u8) -> Profile {
        Profile::new(n).unwrap_or(crate::model::FIRST_PROFILE)
    }

    #[test]
    fn a_role_belongs_to_one_profile_at_a_time() {
        let mut settings = Settings::memory();
        settings.set_role(profile(3), Some(Role::Mac));
        assert_eq!(settings.role(profile(2)), None);
        assert_eq!(settings.profile_for(Role::Mac), Some(profile(3)));
    }

    #[test]
    fn a_profile_is_named_by_its_own_name_then_its_role_then_its_number() {
        let mut settings = Settings::memory();
        assert_eq!(settings.profile_name(profile(2)), "Mac");
        assert_eq!(settings.profile_name(profile(3)), "Profile 3");
        settings.set_name(profile(2), "  Work Mac ");
        assert_eq!(settings.profile_name(profile(2)), "Work Mac");
        settings.set_name(profile(2), "   ");
        assert_eq!(settings.name(profile(2)), None);
        assert_eq!(settings.profile_name(profile(2)), "Mac");
    }

    #[test]
    fn the_auto_target_follows_the_switch_and_this_computers_role() {
        let mut settings = Settings::memory();
        assert_eq!(settings.target().get(), None);
        settings.set_auto_switch(true);
        let expected = settings.profile_for(Role::of_this_computer());
        assert_eq!(settings.target().get(), expected);
    }
}
