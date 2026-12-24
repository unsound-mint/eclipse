use crate::keymap::Keymap;
use crate::macros::RepeatModes;
use crate::profile_settings::ProfileSettings;
use crate::recording::Recording;
use crate::reply::Reply;
use crate::request::{Layer, PAYLOAD_LEN, Profile, Request};

#[derive(Debug, Clone)]
pub struct Simulator {
    recorded: Recording,
    active: Profile,
    settings: [ProfileSettings; 3],
    keymaps: [[Keymap; 2]; 3],
    staged_base: Option<(Profile, Keymap)>,
    written: Vec<(Request, Reply)>,
}

impl Simulator {
    pub fn from_recording(recording: &Recording) -> Option<Simulator> {
        let read = |request: Request| recording.reply(&request);
        let active = read(Request::ReadActiveProfile)?.active_profile()?;
        read(Request::ReadVersion)?;
        read(Request::ReadTiming)?;
        let settings = Profile::ALL.map(|p| read(Request::ReadSettings(p)).map(|r| r.profile_settings()));
        let keymaps =
            Profile::ALL.map(|p| Layer::ALL.map(|l| read(Request::ReadKeymap(p, l)).map(|r| r.keymap())));
        let [Some(s1), Some(s2), Some(s3)] = settings else {
            return None;
        };
        let [[Some(b1), Some(f1)], [Some(b2), Some(f2)], [Some(b3), Some(f3)]] = keymaps else {
            return None;
        };
        Some(Simulator {
            recorded: recording.clone(),
            active,
            settings: [s1, s2, s3],
            keymaps: [[b1, f1], [b2, f2], [b3, f3]],
            staged_base: None,
            written: Vec::new(),
        })
    }

    pub fn answer(&mut self, request: &Request) -> Reply {
        let recorded = |read: &Request| self.recorded.reply(read).unwrap_or_else(|| blank(read));
        match request {
            Request::ReadVersion => recorded(request),
            Request::ReadActiveProfile => recorded(request).with_active_profile(self.active),
            Request::ReadSettings(profile) => {
                Reply::echo(request, self.settings[profile.index()].write_payload())
            }
            Request::ReadKeymap(profile, layer) => {
                recorded(request).with_keymap(&self.keymaps[profile.index()][side(*layer)])
            }
            Request::ReadTiming
            | Request::ReadPerKeyColours(..)
            | Request::ReadMacro(_)
            | Request::ReadRepeatModes(..)
            | Request::ReadSnapTap(_) => self.written(request).unwrap_or_else(|| recorded(request)),
            Request::SelectProfile(profile) => {
                self.active = *profile;
                Reply::echo(request, request.encode())
            }
            Request::WriteSettings(settings) => {
                self.settings[self.active.index()] = settings.stored_in(self.active);
                Reply::echo(request, request.encode())
            }
            Request::WriteKeymap(profile, Layer::Base, keymap) => {
                self.staged_base = Some((*profile, (**keymap).clone()));
                Reply::echo(request, request.encode())
            }
            Request::WriteKeymap(profile, Layer::Fn, keymap) => {
                self.keymaps[profile.index()][side(Layer::Fn)] = (**keymap).clone();
                if let Some((staged, base)) = self.staged_base.take()
                    && staged == *profile
                {
                    self.keymaps[profile.index()][side(Layer::Base)] = base;
                }
                Reply::echo(request, request.encode())
            }
            Request::WritePerKeyColours(profile, slot, chunk, _) => self.keep(
                Request::ReadPerKeyColours(*profile, *slot, *chunk),
                request,
                request.encode(),
            ),
            Request::WriteMacro(id, _) => self.keep(Request::ReadMacro(*id), request, request.encode()),
            Request::WriteRepeatModes(profile, layer, _) => self.keep(
                Request::ReadRepeatModes(*profile, *layer),
                request,
                request.encode(),
            ),
            Request::WriteSnapTap(profile, snap_tap) => {
                self.keep(Request::ReadSnapTap(*profile), request, snap_tap.reply_payload())
            }
            Request::WriteTiming(timing) => {
                let stored = self.answer(&Request::ReadTiming).with_timing(*timing);
                self.keep(Request::ReadTiming, request, *stored.as_bytes())
            }
        }
    }

    fn written(&self, read: &Request) -> Option<Reply> {
        self.written
            .iter()
            .find(|(written, _)| written == read)
            .map(|(_, reply)| reply.clone())
    }

    fn keep(&mut self, read: Request, write: &Request, stored: [u8; PAYLOAD_LEN]) -> Reply {
        let reply = Reply::echo(&read, stored);
        self.written.retain(|(written, _)| *written != read);
        self.written.push((read, reply));
        Reply::echo(write, write.encode())
    }
}

fn blank(read: &Request) -> Reply {
    match read {
        Request::ReadRepeatModes(profile, layer) => {
            Reply::echo(read, RepeatModes::default().write_payload(*profile, *layer))
        }
        _ => Reply::echo(read, read.encode()),
    }
}

fn side(layer: Layer) -> usize {
    match layer {
        Layer::Base => 0,
        Layer::Fn => 1,
    }
}
