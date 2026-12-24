use std::path::{Path, PathBuf};

use rune::rune_json::{JsonError, JsonWriter};

use eclipse_protocol::{Effect, MAX_LEVEL, Profile};

use crate::command::effect_id;
use crate::model::{Link, State};

const FORMAT: u64 = 1;

#[derive(Debug, Default)]
pub struct StatusFile {
    path: Option<PathBuf>,
    written: String,
}

impl StatusFile {
    pub fn for_this_session() -> StatusFile {
        let folder = cfg!(target_os = "linux")
            .then(|| std::env::var_os("XDG_RUNTIME_DIR"))
            .flatten()
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute());
        StatusFile {
            path: folder.map(|dir| dir.join("eclipse-panel.json")),
            written: String::new(),
        }
    }

    pub fn show(&mut self, status: Result<String, JsonError>) {
        let Some(path) = &self.path else { return };
        match status {
            Ok(status) if status == self.written => {}
            Ok(status) => match replace(path, &status) {
                Ok(()) => self.written = status,
                Err(e) => crate::log::line(&format!("Could not write {}: {e}", path.display())),
            },
            Err(e) => crate::log::line(&format!("Could not describe the keyboard: {e}")),
        }
    }

    pub fn remove(&mut self) {
        if let Some(path) = self.path.take()
            && let Err(e) = std::fs::remove_file(&path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            crate::log::line(&format!("Could not remove {}: {e}", path.display()));
        }
    }
}

fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    let next = path.with_extension("next");
    std::fs::write(&next, text)?;
    std::fs::rename(&next, path)
}

fn link_name(link: &Link) -> &'static str {
    match link {
        Link::Searching => "searching",
        Link::Connected => "connected",
        Link::Failed(_) => "failed",
        Link::NotAllowed(_) => "not-allowed",
    }
}

pub fn describe(s: &State) -> Result<String, JsonError> {
    let mut out = String::new();
    let mut json = JsonWriter::compact(&mut out);
    json.begin_object()?;
    json.field_u64("format", FORMAT)?;
    json.field_u64("pid", u64::from(std::process::id()))?;
    json.field_str("link", link_name(&s.link))?;
    if let Some(snapshot) = s.snapshot.as_ref().filter(|_| s.link == Link::Connected) {
        json.field_str("keyboard", snapshot.identity.name())?;
        json.field_bool("writable", snapshot.identity.writable())?;
        json.key("profiles")?;
        json.begin_array()?;
        for profile in Profile::ALL {
            json.begin_object()?;
            json.field_u64("number", u64::from(profile.number()))?;
            json.field_str("name", &s.settings.profile_name(profile))?;
            json.field_bool("in_use", s.in_use(profile))?;
            json.field_bool("active", snapshot.active == Some(profile))?;
            json.end_object()?;
        }
        json.end_array()?;
        if let Some(active) = snapshot.active {
            let l = snapshot.profile(active).settings.lighting();
            json.key("lighting")?;
            json.begin_object()?;
            json.field_str("effect", &effect_id(l.effect))?;
            json.field_u64("brightness", u64::from(l.brightness))?;
            json.field_u64("max_brightness", u64::from(MAX_LEVEL))?;
            json.field_bool("takes_color", l.effect.takes_color())?;
            json.field_bool("rainbow", l.rainbow)?;
            json.field_str(
                "color",
                &format!("#{:02x}{:02x}{:02x}", l.color.r, l.color.g, l.color.b),
            )?;
            json.end_object()?;
        }
        json.key("effects")?;
        json.begin_array()?;
        for effect in Effect::ALL.into_iter().filter(|e| *e != Effect::PER_KEY) {
            json.begin_object()?;
            json.field_str("id", &effect_id(effect))?;
            json.field_str("name", effect.label())?;
            json.end_object()?;
        }
        json.end_array()?;
    }
    json.end_object()?;
    json.finish()?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use rune::rune_json::{Value, parse_owned};

    use super::*;
    use crate::settings::Settings;

    fn shown(s: &State) -> Value {
        let text = describe(s).unwrap_or_else(|e| panic!("{e}"));
        parse_owned(&text).unwrap_or_else(|e| panic!("{text}: {e}"))
    }

    fn at<'a>(status: &'a Value, pointer: &str) -> &'a Value {
        status
            .pointer(pointer)
            .unwrap_or_else(|| panic!("{pointer} is missing"))
    }

    #[test]
    fn without_a_keyboard_only_the_link_is_told() {
        let mut s = State::new(Settings::memory());
        assert_eq!(at(&shown(&s), "/link").as_str(), Some("searching"));
        s.link = Link::NotAllowed("/dev/hidraw0".to_owned());
        let status = shown(&s);
        assert_eq!(at(&status, "/link").as_str(), Some("not-allowed"));
        assert!(status.pointer("/profiles").is_none());
    }

    #[test]
    fn a_connected_keyboard_shows_its_profiles_and_the_lighting_of_the_active_one() {
        let mut s = State::new(Settings::memory());
        crate::connected(&mut s);
        let active = s.active().unwrap_or_else(|| panic!("an active profile"));
        s.settings.set_name(active, "Work \"<b>\"");
        let status = shown(&s);
        let profile = format!("/profiles/{}", active.index());
        assert_eq!(
            at(&status, &format!("{profile}/name")).as_str(),
            Some("Work \"<b>\"")
        );
        assert_eq!(at(&status, &format!("{profile}/active")).as_bool(), Some(true));
        let lighting = s
            .snapshot
            .as_ref()
            .map(|k| k.profile(active).settings.lighting())
            .unwrap_or_else(|| panic!("connected"));
        assert_eq!(
            at(&status, "/lighting/effect").as_str(),
            Some(effect_id(lighting.effect).as_str())
        );
        assert_eq!(
            at(&status, "/lighting/brightness").as_u64(),
            Some(u64::from(lighting.brightness))
        );
    }

    #[test]
    fn the_file_follows_the_status_and_goes_with_the_app() {
        let path = std::env::temp_dir().join(format!("eclipse-status-{}.json", std::process::id()));
        let mut file = StatusFile {
            path: Some(path.clone()),
            written: String::new(),
        };
        file.show(Ok("one".to_owned()));
        file.show(Ok("two".to_owned()));
        assert_eq!(std::fs::read_to_string(&path).ok().as_deref(), Some("two"));
        file.remove();
        assert!(!path.exists());
        file.show(Ok("three".to_owned()));
        assert!(!path.exists());
    }
}
