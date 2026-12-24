use std::sync::{Arc, Mutex, MutexGuard};

use eclipse_protocol::{Model, Profile, Reply, Request, Simulator};

use crate::{Error, Port, Transport};

#[derive(Debug)]
struct Keyboard {
    simulator: Simulator,
    model: &'static Model,
    plugged_in: Option<u64>,
    connections: u64,
    ignore_next_write: bool,
    forbidden: bool,
}

#[derive(Debug, Clone)]
pub struct SimulatedPort {
    keyboard: Arc<Mutex<Keyboard>>,
}

#[derive(Debug)]
pub struct Frozen<'a> {
    keyboard: MutexGuard<'a, Keyboard>,
}

impl Frozen<'_> {
    pub fn unplug(mut self) {
        self.keyboard.plugged_in = None;
    }

    pub fn select(mut self, profile: Profile) {
        self.keyboard.simulator.answer(&Request::SelectProfile(profile));
    }
}

impl SimulatedPort {
    pub fn plugged_in(simulator: Simulator, model: &'static Model) -> SimulatedPort {
        SimulatedPort {
            keyboard: Arc::new(Mutex::new(Keyboard {
                simulator,
                model,
                plugged_in: Some(0),
                connections: 0,
                ignore_next_write: false,
                forbidden: false,
            })),
        }
    }

    pub fn unplug(&self) {
        self.lock().plugged_in = None;
    }

    pub fn plug_in(&self) {
        let mut keyboard = self.lock();
        keyboard.connections += 1;
        keyboard.plugged_in = Some(keyboard.connections);
    }

    pub fn ignore_next_write(&self) {
        self.lock().ignore_next_write = true;
    }

    pub fn forbid(&self, forbidden: bool) {
        self.lock().forbidden = forbidden;
    }

    pub fn freeze(&self) -> Frozen<'_> {
        Frozen {
            keyboard: self.lock(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Keyboard> {
        self.keyboard.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Port for SimulatedPort {
    type Transport = SimulatedKeyboard;

    fn open(&mut self) -> Result<Option<SimulatedKeyboard>, Error> {
        let keyboard = self.lock();
        if keyboard.forbidden && keyboard.plugged_in.is_some() {
            return Err(Error::NotAllowed("/dev/hidraw0".to_owned()));
        }
        Ok(keyboard.plugged_in.map(|connection| SimulatedKeyboard {
            keyboard: Arc::clone(&self.keyboard),
            connection,
            model: keyboard.model,
        }))
    }
}

#[derive(Debug)]
pub struct SimulatedKeyboard {
    keyboard: Arc<Mutex<Keyboard>>,
    connection: u64,
    model: &'static Model,
}

impl Transport for SimulatedKeyboard {
    fn send(&self, request: &Request) -> Result<Reply, Error> {
        let mut keyboard = self.keyboard.lock().unwrap_or_else(|e| e.into_inner());
        if keyboard.plugged_in != Some(self.connection) {
            return Err(Error::NotConnected);
        }
        let reply = if request.writes() && keyboard.ignore_next_write {
            keyboard.ignore_next_write = false;
            keyboard.simulator.clone().answer(request)
        } else {
            keyboard.simulator.answer(request)
        };
        reply.answering(request).map_err(Error::Reply)
    }

    fn product_string(&self) -> &str {
        self.model.hardware_name
    }

    fn model(&self) -> Option<&'static Model> {
        Some(self.model)
    }
}
