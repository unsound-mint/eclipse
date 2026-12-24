use std::process::ExitCode;

use eclipse_hid::{Bus, Port, Transport};
use eclipse_protocol::{KEYS, Layer, Profile, Request, factory_keymap};

#[allow(clippy::print_stdout)]
fn main() -> ExitCode {
    let keyboard = match Bus::new().and_then(|mut bus| bus.open()) {
        Ok(Some(keyboard)) => keyboard,
        Ok(None) => {
            eprintln!("no Dark Project keyboard is connected");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "{}: {}",
        keyboard.product_string(),
        keyboard
            .model()
            .map_or("not a known model", |model| model.display_name)
    );
    let started = std::time::Instant::now();
    let read = || -> Result<(), eclipse_hid::Error> {
        let version = keyboard.send(&Request::ReadVersion)?.version();
        let timing = keyboard.send(&Request::ReadTiming)?.timing();
        let active = keyboard.send(&Request::ReadActiveProfile)?.active_profile();
        println!(
            "firmware {:04x}, debounce {} ms, active {:?}",
            version.firmware, timing.debounce_ms, active
        );
        for profile in Profile::ALL {
            let lighting = keyboard
                .send(&Request::ReadSettings(profile))?
                .profile_settings()
                .lighting();
            println!("profile {}: {:?}", profile.number(), lighting);
            for layer in Layer::ALL {
                let keymap = keyboard.send(&Request::ReadKeymap(profile, layer))?.keymap();
                let factory = factory_keymap(layer, &keymap);
                let remapped: Vec<String> = KEYS
                    .iter()
                    .filter(|k| keymap.action(k.slot) != factory.action(k.slot))
                    .filter_map(|k| keymap.action(k.slot).map(|a| format!("{}={a:?}", k.id)))
                    .collect();
                println!("  {layer:?}, changed from the factory: {}", remapped.join(" "));
            }
        }
        Ok(())
    };
    match read() {
        Ok(()) => {
            println!("read in {:?}", started.elapsed());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
