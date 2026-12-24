<div align="center">

<img src="docs/user/icon.png" width="112" alt="Eclipse app icon: a solar eclipse on a black keycap">

# Eclipse: Dark Project keyboard software for Mac

Remap keys, set the RGB lighting and give each computer its own profile.<br>
A native app for the Onionite V2 and the Fuji 87 ANSI UA that keeps your keys and lighting on the keyboard itself.

[![Latest release](https://img.shields.io/github/v/release/patryksztuczka/eclipse?style=flat-square&label=release&color=111111)](https://github.com/patryksztuczka/eclipse/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/patryksztuczka/eclipse/ci.yml?branch=master&style=flat-square&label=CI)](https://github.com/patryksztuczka/eclipse/actions/workflows/ci.yml)
![macOS 13 or later](https://img.shields.io/badge/macOS-13%2B-111111?style=flat-square)

**[Download for macOS](https://github.com/patryksztuczka/eclipse/releases/latest)** · [User guide](docs/user/eclipse.md) · [Supported keyboards](#supported-keyboards)

</div>

<img src="docs/user/keys.png" alt="Eclipse on macOS remapping a Dark Project Onionite V2 keyboard: the left Alt key now sends Command, and changed keys are lit white">

Eclipse replaces the Dark Project web panel. It was built for moving one Onionite V2 between a Mac and a Windows PC, with ⌘ next to the space bar on the first and the factory layout on the second, without running Karabiner.

The keyboard stores the changes, so a remapped key also works on a computer that has never seen Eclipse.

## Remap any key

Click a key, then click what it should send: a letter, a modifier, a media key, a mouse action. Both the base layer and the Fn layer can be changed. Keys that differ from the factory layout are lit white, and each has a button to restore it.

On a Mac profile, one switch turns F1 to F12 into the Mac function row, with brightness, Mission Control, Spotlight and volume.

## Set the RGB lighting

<img src="docs/user/lighting.png" alt="RGB lighting settings for a Dark Project keyboard in Eclipse, with the rainbow Wave effect shown on every key">

Pick an effect, brightness, speed, direction and colour. Each profile keeps its own lighting. Per-key colours are shown but cannot be edited yet.

## One keyboard for Mac and Windows

<img src="docs/user/profile.png" alt="Editing a Mac keyboard profile in Eclipse, with switches for the Mac layout and the Mac function row">

The keyboard holds three profiles. Mark one as Mac and one as Windows, and turn on **Mac layout** to swap Command and Option. With **Switch profile when the keyboard connects**, Eclipse selects the right one when you plug the keyboard in.

The right Alt stays Option, so `ą ć ę ł ń ó ś ź ż` are typed on a Mac the way AltGr types them on Windows. The [guide has the steps](docs/user/eclipse.md#typing-polish-letters-on-a-mac).

## Test every key

<img src="docs/user/live-test.png" alt="Live key test in Eclipse listing the Polish letters typed with the right Option key">

Open **Live test** and press something. It shows the character your computer typed and the key that sent it.

## Install

1. Download the `.dmg` from the [latest release](https://github.com/patryksztuczka/eclipse/releases/latest). It is notarized by Apple and runs on Apple silicon and Intel Macs with macOS 13 or later.
2. Drag Eclipse to Applications and open it.
3. Plug the keyboard in with its USB cable. Its keys appear within a second.

Eclipse updates itself from GitHub Releases. There is no Windows download yet: the code builds on Windows in CI, but nobody has run it there.

On Linux, build it yourself. On Arch Linux, `makepkg -si` in [`packaging/arch`](packaging/arch) installs Eclipse as `eclipse-panel` together with the udev rule it needs to reach the keyboard. Elsewhere, `cargo xtask bundle` builds the same files; [Development](docs/operations/development.md#linux) lists what it needs.

## Supported keyboards

| Dark Project keyboard | What Eclipse does |
| --- | --- |
| Onionite V2 (87 keys, ANSI) | reads and changes everything described above |
| Fuji 87 ANSI UA | reads and changes everything described above |
| Other Onionite and Fuji models, Violet, Midnight, Daylight, Bushido, Celestial, Delta | recognises and reads them, changes nothing |

The last row is read-only on purpose. Eclipse writes only to [models someone has checked](docs/internals/keyboard/adr/0003-write-only-to-models-someone-has-checked.md), because a wrong byte could leave you with a keymap you did not ask for. ISO models are read too, but have no keyboard picture yet.

Have one of these? [Open an issue](https://github.com/patryksztuczka/eclipse/issues/new) with its name. A recording from your keyboard is the first step to supporting it.

## Questions

### Does a Dark Project keyboard work on a Mac?

Yes, as a normal USB keyboard, but in its factory layout ⌥ Option sits next to the space bar and ⌘ Command outside it. Turn on **Mac layout** in Eclipse to swap them.

### Do I need Karabiner-Elements?

Not for remapping single keys or swapping Command and Option. The keyboard does that itself.

### Does Eclipse have to stay open?

No. Remaps and lighting stay on the keyboard. Only automatic profile switching needs Eclipse running, and **Open at login** keeps it in the menu bar.

### Can it brick my keyboard?

Eclipse has no command for firmware updates, the bootloader or a factory reset, [by rule](docs/internals/keyboard/adr/0001-never-send-commands-that-can-brick-the-keyboard.md). It also saves a copy of the keyboard's settings the first time it connects.

### Does it work over 2.4 GHz?

No. Connect the USB cable to change settings. Only the cable connection has been tried.

## Build from source

Eclipse is written in Rust with [Rune](https://github.com/anomalyco/rune) and talks to the keyboard over USB HID.

```sh
cargo run -p eclipse     # open the app
cargo xtask verify       # format, lint and test, as CI does
cargo xtask snap         # picture of every screen, no keyboard needed
```

| Path | What is in it |
| --- | --- |
| [`apps/eclipse`](apps/eclipse) | the app: window, menu bar icon, background worker |
| [`crates/eclipse-protocol`](crates/eclipse-protocol) | the keyboard's wire format, tested against recorded replies |
| [`crates/eclipse-hid`](crates/eclipse-hid) | finds the keyboard and talks to it |
| [`xtask`](xtask) | repository tasks |

Start with [Development](docs/operations/development.md), the [protocol notes](docs/internals/keyboard/protocol.md) and [AGENTS.md](AGENTS.md). Everything else is in the [docs index](docs/README.md).

## License

[MIT](LICENSE). The bundled Geist fonts are under the [SIL Open Font License](apps/eclipse/assets/fonts/OFL.txt).

---

Eclipse is an independent project. It is not made or endorsed by Dark Project.
