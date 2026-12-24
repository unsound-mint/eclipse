# Development

## Toolchain

`rust-toolchain.toml` pins Rust 1.99.1 with clippy and rustfmt; `rustup` installs it on the first `cargo` command. The first build compiles Rune from its pinned git revision and takes a few minutes; later builds take seconds. Node is needed only for the `commit-msg` hook.

Run `cargo xtask setup` once per clone to install the Git hooks: `commit-msg` checks the Conventional Commit subject and `pre-push` runs `cargo xtask verify`.

## Running the app

`cargo run -p eclipse` opens the panel and puts an icon in the menu bar (the notification area on Windows). Closing the window keeps the app in the menu bar; Quit in its menu, or ⌘Q, ends it. `--background` starts without a window.

The app keeps its settings and the first backup of each keyboard in the platform's settings folder: `~/Library/Application Support/dev.eclipse-panel.app/` on macOS. **Settings** shows the backup folder on every platform. A backup is the list of replies in the fixture format, one `name hex` line each.

Errors go to `eclipse.log` in the same folder, one line each with a UTC timestamp. Past 1 MB the app renames it to `eclipse.old.log` and starts a new one. Headless runs (`--snap`, `--tree` and the other scene flags) write no log.

"Open at login" registers a login item that starts the app with `--background`. On Windows it is a `Run` registry value for the running executable. On macOS it needs the bundle: `cargo xtask bundle` builds `target/bundle/Eclipse.app` with a LaunchAgent in `Contents/Library/LaunchAgents/` and the app icon, made from `apps/eclipse/assets/icon.png` with `sips` and `iconutil`; move it to `/Applications`, open it from there, then turn the switch on. From `cargo run` **Settings** shows an error instead. The bundle is signed ad hoc, so macOS may ask to approve it in System Settings → General → Login Items. A released `.dmg` is signed with Developer ID ([Release](release.md)).

## Seeing the UI without a keyboard

`cargo xtask snap` renders each scene to `target/snaps/<scene>.png` from the replies recorded in `crates/eclipse-protocol/tests/fixtures/onionite-87-ansi-bl.replies`. A headless run never opens the keyboard. `cargo run -p eclipse -- --tree target/tree.json --scene keys` writes the accessibility tree of a scene to that JSON file instead.

## Reading a keyboard

`cargo run -p eclipse-hid --example read` prints the version, the timing, the active profile and the settings and keymaps of every Profile. It sends read commands only. To record a new fixture, copy a backup file from the settings folder.

## The keyboard is not found

The window says "Your keyboard is in the dark." and "SEARCHING USB" until a device with vendor `0x342d` and product `0xe40f` or `0xe410` shows its `0xFF01` collection. Only the USB cable connection has been tried. If the vendor's web panel is open in a browser, close it, since it holds the same interface.
