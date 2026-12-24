use std::ffi::{CStr, CString};
use std::fmt;
use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::thread;
use std::time::Duration;

use eclipse_protocol::{
    CONFIG_USAGE_PAGE, Model, PAYLOAD_LEN, PRODUCT_IDS, REPORT_ID, Reply, ReplyError, Request, VENDOR_ID,
};
use hidapi::{DeviceInfo, HidApi, HidDevice, HidError};

const REPORT_LEN: usize = PAYLOAD_LEN + 1;
const FIRST_WAIT: Duration = Duration::from_millis(20);
const RETRY_WAIT: Duration = Duration::from_millis(40);
const ATTEMPTS: usize = 6;

#[derive(Debug)]
pub enum Error {
    Hid(HidError),
    Reply(ReplyError),
    NotConnected,
    NotAllowed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Hid(e) => write!(f, "HID: {e}"),
            Error::Reply(e) => write!(f, "{e}"),
            Error::NotConnected => write!(f, "the keyboard is not connected"),
            Error::NotAllowed(path) => write!(f, "{path}: permission denied"),
        }
    }
}

impl std::error::Error for Error {}

impl From<HidError> for Error {
    fn from(e: HidError) -> Self {
        Error::Hid(e)
    }
}

pub trait Transport {
    fn send(&self, request: &Request) -> Result<Reply, Error>;

    fn product_string(&self) -> &str;

    fn model(&self) -> Option<&'static Model>;
}

pub trait Port {
    type Transport: Transport;

    fn open(&mut self) -> Result<Option<Self::Transport>, Error>;
}

pub struct Bus {
    api: HidApi,
}

impl fmt::Debug for Bus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bus").finish_non_exhaustive()
    }
}

impl Bus {
    pub fn new() -> Result<Bus, Error> {
        Ok(Bus { api: HidApi::new()? })
    }
}

impl Bus {
    fn keyboard(&self, info: &DeviceInfo) -> Result<Keyboard, Error> {
        let path = info.path().to_owned();
        let product_string = info.product_string().unwrap_or_default().to_owned();
        let model = Model::find(info.product_id(), &product_string);
        let device = self.api.open_path(&path).map_err(|e| refused(&path, e))?;
        Ok(Keyboard {
            device,
            path,
            product_string,
            model,
        })
    }
}

impl Port for Bus {
    type Transport = Keyboard;

    fn open(&mut self) -> Result<Option<Keyboard>, Error> {
        self.api.reset_devices()?;
        for product_id in PRODUCT_IDS {
            self.api.add_devices(VENDOR_ID, product_id)?;
        }
        let mut problem = None;
        for info in self
            .api
            .device_list()
            .filter(|d| d.usage_page() == CONFIG_USAGE_PAGE)
        {
            match self.keyboard(info) {
                Ok(keyboard) => return Ok(Some(keyboard)),
                Err(e) => problem = problem.or(Some(e)),
            }
        }
        problem.map_or(Ok(None), Err)
    }
}

fn refused(path: &CStr, error: HidError) -> Error {
    let path = path.to_string_lossy();
    match OpenOptions::new().read(true).write(true).open(&*path) {
        Err(e) if cfg!(target_os = "linux") && e.kind() == ErrorKind::PermissionDenied => {
            Error::NotAllowed(path.into_owned())
        }
        _ => Error::Hid(error),
    }
}

pub struct Keyboard {
    device: HidDevice,
    path: CString,
    product_string: String,
    model: Option<&'static Model>,
}

impl fmt::Debug for Keyboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Keyboard")
            .field("path", &self.path)
            .field("product_string", &self.product_string)
            .finish_non_exhaustive()
    }
}

impl Transport for Keyboard {
    fn send(&self, request: &Request) -> Result<Reply, Error> {
        let mut report = [0u8; REPORT_LEN];
        report[0] = REPORT_ID;
        report[1..].copy_from_slice(&request.encode());
        self.device.send_feature_report(&report)?;
        thread::sleep(FIRST_WAIT);
        let mut last = None;
        for _ in 0..ATTEMPTS {
            let mut answer = [0u8; REPORT_LEN];
            answer[0] = REPORT_ID;
            let len = self.device.get_feature_report(&mut answer)?;
            match Reply::from_report(&answer[..len.min(REPORT_LEN)]).and_then(|r| r.answering(request)) {
                Ok(reply) => return Ok(reply),
                Err(e) => last = Some(e),
            }
            thread::sleep(RETRY_WAIT);
        }
        Err(last.map_or(Error::NotConnected, Error::Reply))
    }

    fn product_string(&self) -> &str {
        &self.product_string
    }

    fn model(&self) -> Option<&'static Model> {
        self.model
    }
}

#[cfg(feature = "sim")]
pub mod sim;
