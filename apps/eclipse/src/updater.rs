use rune::{AppHandle, Tx};

use crate::model::State;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Update {
    Off,
    Idle,
    Checking,
    UpToDate,
    Downloading { version: String, percent: Option<u8> },
    Ready(String),
    Manual(String),
    Installing(String),
    Failed(String),
}

impl Update {
    pub fn busy(&self) -> bool {
        matches!(
            self,
            Update::Checking | Update::Downloading { .. } | Update::Installing(_)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refresh {
    Same,
    Changed,
    Quit,
}

pub struct Updater {
    status: Update,
    #[cfg(target_os = "macos")]
    service: Option<mac::Service>,
}

impl std::fmt::Debug for Updater {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Updater")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

impl Updater {
    pub fn showing(status: Update) -> Updater {
        Updater {
            status,
            #[cfg(target_os = "macos")]
            service: None,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn start(app: AppHandle<State>) -> Updater {
        match mac::Service::start(app) {
            Some(service) => Updater {
                status: Update::Idle,
                service: Some(service),
            },
            None => Updater::showing(Update::Off),
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn start(_: AppHandle<State>) -> Updater {
        Updater::showing(Update::Off)
    }

    pub fn status(&self) -> &Update {
        &self.status
    }

    pub fn check(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(service) = self.service.as_mut()
            && !self.status.busy()
        {
            service.check();
            self.status = Update::Checking;
        }
    }

    pub fn install(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(service) = self.service.as_mut()
            && matches!(self.status, Update::Ready(_) | Update::Manual(_))
        {
            service.install();
        }
    }

    fn refresh(&mut self) -> Refresh {
        #[cfg(target_os = "macos")]
        if let Some(service) = self.service.as_mut() {
            let (status, quit) = service.poll();
            if quit {
                return Refresh::Quit;
            }
            if status != self.status {
                self.status = status;
                return Refresh::Changed;
            }
        }
        Refresh::Same
    }
}

pub fn intercept() {
    #[cfg(target_os = "macos")]
    mac::intercept();
}

pub fn wake(s: &mut State, tx: &mut Tx) {
    let before = std::mem::discriminant(s.updater.status());
    match s.updater.refresh() {
        Refresh::Quit => tx.quit(),
        Refresh::Changed => {
            if let Update::Failed(_) = s.updater.status() {
                tx.cancel_quit();
            }
            if std::mem::discriminant(s.updater.status()) != before {
                s.publish();
            }
        }
        Refresh::Same => {}
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use rune::{AppHandle, QuitReason, Tx, Waker};
    use rune_update::config::UpdaterConfig;
    use rune_update::engine::UpdateEngine;
    use rune_update::feed::GitHubReleasesFeed;
    use rune_update::hooks::DefaultHooks;
    use rune_update::machine::View;
    use rune_update::macos::receipt::default_updates_dir;
    use rune_update::macos::{MacPlatform, MacUpdateConfig};
    use rune_update::platform::Platform;
    use rune_update::service::{Answer, MakePlatform, QuitDecision, QuitRequester, Ticket, UpdaterService};
    use rune_update::store::{FileUpdateStore, UpdateStore};
    use rune_update::transport::UreqTransport;
    use rune_update::trust::{MacTeamPolicy, SignatureMode, TrustPolicy};

    use super::{Update, VERSION};
    use crate::model::State;
    use crate::settings::APP_ID;

    const PUBLIC_KEY: &[u8; 32] = include_bytes!("../update-key.pub");

    const TEAM_ID: &str = "6AH2X3Z6Q4";

    const CANCELLED: &str = "Update cancelled";

    const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

    pub fn intercept() {
        rune_update::macos::run_if_asked(|| Some(default_updates_dir(APP_ID)));
        rune::handoff::init();
    }

    pub struct Service {
        inner: UpdaterService,
        tickets: Vec<Ticket>,
        asked: bool,
        failure: Option<(String, View)>,
        last: View,
    }

    fn repository() -> Option<(String, String)> {
        let path = env!("CARGO_PKG_REPOSITORY").strip_prefix("https://github.com/")?;
        let (owner, repo) = path.trim_end_matches('/').split_once('/')?;
        Some((owner.to_owned(), repo.to_owned()))
    }

    fn config() -> UpdaterConfig {
        let mut config = UpdaterConfig::new("Eclipse", VERSION).with_trust(TrustPolicy {
            ed25519_public_keys: vec![*PUBLIC_KEY],
            signature_mode: SignatureMode::Required,
            enforce_monotonic_sequence: true,
            mac_team: MacTeamPolicy::TeamId(TEAM_ID.to_owned()),
            ..TrustPolicy::default()
        });
        config.bundle_id = APP_ID.to_owned();
        config.check_interval = CHECK_EVERY;
        config.user_agent = Some(format!("Eclipse/{VERSION}"));
        config
    }

    impl Service {
        pub fn start(app: AppHandle<State>) -> Option<Service> {
            let (owner, repo) = repository()?;
            let config = config();
            let store: Arc<dyn UpdateStore> = Arc::new(FileUpdateStore::new(
                default_updates_dir(APP_ID).join("updater-store.json"),
            ));
            let (platform_config, platform_store) = (config.clone(), store.clone());
            let make: MakePlatform = Box::new(move || {
                let exe = std::env::current_exe().ok()?;
                let feed = Arc::new(GitHubReleasesFeed::latest_download(owner, repo));
                let engine = Arc::new(UpdateEngine::new(
                    platform_config.clone(),
                    feed,
                    Arc::new(UreqTransport::new()),
                    platform_store,
                ));
                MacPlatform::with_engine(
                    &exe,
                    platform_config,
                    MacUpdateConfig::default(),
                    engine,
                    Arc::new(DefaultHooks),
                )
                .map(|p| Arc::new(p) as Arc<dyn Platform>)
            });
            let asking = app.clone();
            let quit: QuitRequester = Arc::new(move |_, reply| {
                let reply = Arc::new(Mutex::new(Some(reply)));
                let after = asking.clone();
                asking.request_quit_then(QuitReason::Update, move |approved| {
                    if let Some(reply) = reply.lock().unwrap_or_else(|e| e.into_inner()).take() {
                        reply(if approved {
                            QuitDecision::Approved
                        } else {
                            QuitDecision::Cancelled
                        });
                    }
                    after.update(|s: &mut State, tx: &mut Tx| super::wake(s, tx));
                });
            });
            let waker: Waker = Arc::new(move || app.update(|s: &mut State, tx: &mut Tx| super::wake(s, tx)));
            let inner = UpdaterService::start(&config, make, Some(store), None, Some(quit), Some(waker));
            Some(Service {
                inner,
                tickets: Vec::new(),
                asked: false,
                failure: None,
                last: View::Starting,
            })
        }

        pub fn check(&mut self) {
            self.asked = true;
            self.failure = None;
            let ticket = self.inner.check();
            self.tickets.push(ticket);
        }

        pub fn install(&mut self) {
            self.asked = true;
            self.failure = None;
            let ticket = self.inner.install();
            self.tickets.push(ticket);
        }

        pub fn poll(&mut self) -> (Update, bool) {
            self.inner.poll();
            let state = self.inner.snapshot().state.clone();
            let mut failed = None;
            let inner = &mut self.inner;
            self.tickets.retain(|ticket| match inner.take_answer(*ticket) {
                Some(Answer::Installed(Err(why))) => {
                    failed = Some(why);
                    false
                }
                Some(_) => false,
                None => true,
            });
            if self.inner.take_handoff_quit() {
                return (Update::Installing(String::new()), true);
            }
            if state != self.last {
                if let View::Error(why) = &state {
                    crate::log::line(&format!("Update check failed: {why}"));
                    if self.asked {
                        failed = Some(why.clone());
                    }
                }
                self.last = state.clone();
            }
            if !matches!(
                state,
                View::Starting | View::Idle | View::Checking | View::Downloading(_)
            ) {
                self.asked = false;
            }
            if let Some(why) = failed.filter(|why| why != CANCELLED) {
                self.failure = Some((why, state.clone()));
            }
            if self.failure.as_ref().is_some_and(|(_, at)| *at != state) {
                self.failure = None;
            }
            if let Some((why, _)) = &self.failure {
                return (Update::Failed(why.clone()), false);
            }
            let progress = self.inner.snapshot().progress;
            let status = match state {
                View::Disabled => Update::Off,
                View::Starting | View::Idle | View::Error(_) => Update::Idle,
                View::Checking => Update::Checking,
                View::UpToDate => Update::UpToDate,
                View::Downloading(version) => Update::Downloading {
                    version,
                    percent: progress
                        .and_then(|p| p.fraction())
                        .map(|f| (f * 100.0).round() as u8),
                },
                View::Ready(version) | View::Installed(version) => Update::Ready(version),
                View::DownloadRequired(version) => Update::Manual(version),
                View::Installing(version) => Update::Installing(version),
            };
            (status, false)
        }
    }
}
