# Agent instructions

This file is the repo law for agents and contributors: what the project is for, the commands, where code goes, and when to stop and ask. How code is written is in [CODING_STANDARDS.md](CODING_STANDARDS.md). All documentation is indexed in [docs/README.md](docs/README.md).

## Project thesis

Eclipse is a desktop panel for Dark Project keyboards of the vendor's common family, and it replaces the vendor's web panel. It is verified on the Onionite V2 and the Fuji 87 ANSI UA. It remaps keys on both layers of each Profile, sets the lighting, and lets one keyboard move between a Windows PC and a Mac without Karabiner: each computer gets a Profile, and the app selects it when the keyboard connects. It talks to the keyboard directly over HID, and everything it changes is stored on the keyboard.

It is Rust end to end: a pure protocol crate, a thin hidapi crate, and a [Rune](https://github.com/anomalyco/rune) app with a menu bar icon ([root ADR 0001](docs/internals/system/adr/0001-a-native-rust-app-on-rune.md)).

## General rules

- The keyboard is real hardware that belongs to the owner. Never add a Request for the bootloader, a firmware write or a factory reset ([Keyboard ADR 0001](docs/internals/keyboard/adr/0001-never-send-commands-that-can-brick-the-keyboard.md)). When you test against a connected keyboard, read; write only what the task asks for, and put back what you changed.
- Read [CONTEXT-MAP.md](CONTEXT-MAP.md) and the [Keyboard glossary](docs/internals/keyboard/GLOSSARY.md) before naming anything. Code uses the glossary's words.
- Protocol knowledge is code in `crates/eclipse-protocol` with a test against the recorded replies in `tests/fixtures/`. A byte offset that is not in a test is a guess.
- Before using a Rune API you have not seen in this repo, read it at the pinned revision: `~/.cargo/git/checkouts/rune-*/<rev>/docs/api-index.md` lists every builder, and `examples/` shows them in use. Do not invent APIs.
- No prose comments in code. A workaround for someone else's bug keeps a `VENDOR:` comment ([root ADR 0004](docs/internals/system/adr/0004-keep-only-comments-about-other-peoples-defects.md)).
- A new version replaces the old one in the same change: no `V2`, no re-export kept for compatibility (the `principle-no-shims` skill).
- Work by task type with the `playbook-*` skills: bug fix, feature, refactoring, investigation, prototype, perf issue, hillclimb. When you lead other agents, `playbook-orchestrate` gives each one a playbook and a brief.
- The `principle-*` skills and `benchmark-checklist` do not load on their own. When a playbook, a skill or a review names one, read `.agents/skills/<name>/SKILL.md`.
- Before Git: the `babysit-git` skill. For prose: the `unslop` skill.

## Commands

| Command | Does |
| --- | --- |
| `cargo run -p eclipse` | opens the panel; it finds the keyboard within a second of it being plugged in |
| `cargo run -p eclipse -- --background` | starts in the menu bar without a window, as the login item does |
| `cargo run -p eclipse -- --profile 2 --brightness 3` | changes the keyboard through the Eclipse that is open, or starts one in the background ([root ADR 0006](docs/internals/system/adr/0006-control-a-running-eclipse-from-the-command-line.md)) |
| `cargo run -p eclipse-hid --example read` | prints the settings of every Profile and the keys changed from the factory; reads only |
| `cargo xtask verify` | `cargo fmt --check`, the comment check, `cargo clippy -D warnings` and `cargo test`: the same steps as CI. The pre-push hook runs it |
| `cargo xtask snap` | renders every UI scene from the recorded replies to `target/snaps/*.png`, without a window or a keyboard |
| `cargo xtask comments` | fails on a prose comment |
| `cargo xtask setup` | installs the `commit-msg` and `pre-push` Git hooks |
| `cargo xtask bundle` | Linux: a release build with its desktop entry, icons and udev rule in `target/bundle/eclipse-panel/usr`, and the same as a `.tar.gz`. macOS: a release build packed as `target/bundle/Eclipse.app`, ad-hoc signed, with the LaunchAgent that Open at login registers |
| `cargo xtask release` | macOS: a universal `Eclipse-<version>.dmg`, signed with Developer ID, notarized and stapled ([docs/operations/release.md](docs/operations/release.md)). The tag workflow runs it; locally it needs the certificate and the notary profile |
| `cargo xtask update-key <file>` | makes a new update signing key: the secret to `<file>`, the public half to `apps/eclipse/update-key.pub`. Only when replacing a lost or leaked key ([root ADR 0005](docs/internals/system/adr/0005-update-in-place-from-signed-github-releases.md)) |
| `cargo run -p eclipse -- --tree target/tree.json --scene keys` | writes the accessibility tree of a scene to `target/tree.json`, for checking keys, labels and roles |

The scenes are `keys`, `live-test`, `key-search`, `fn-layer`, `lighting`, `per-key`, `profile`, `profile-menu`, `settings`, `update-ready`, `unchecked`, `searching`, `lost`, `unavailable` and `not-allowed` (`apps/eclipse/src/main.rs`). Build the change, then run `cargo xtask verify`, plus `cargo xtask snap` and a look at the pictures when you touched the UI.

## Where things go

| You are adding | It goes in |
| --- | --- |
| a command, a record layout or an Action kind | `crates/eclipse-protocol/src/`, with a test in `tests/` against the fixture replies |
| how the app reaches the keyboard | `crates/eclipse-hid` |
| talking to the keyboard from the app | a `Command` in `apps/eclipse/src/device.rs`, run on the worker thread; the UI never calls hidapi |
| app state and what a click changes | `apps/eclipse/src/model.rs` |
| a screen or a control | `apps/eclipse/src/view/`; shared controls in `view/widgets.rs`, colours in `theme.rs` |
| a preset keymap change | `apps/eclipse/src/presets.rs` |
| a setting kept on this computer | `apps/eclipse/src/settings.rs`, stored with `rune::prefs` |
| the menu bar icon and menu | `apps/eclipse/src/tray.rs` |
| finding, downloading and installing a new version of Eclipse | `apps/eclipse/src/updater.rs`; the signed manifest in `xtask/src/update.rs` |
| a flag that changes the keyboard from a terminal | `apps/eclipse/src/command.rs` |
| what desktop bars read about the keyboard on Linux | `apps/eclipse/src/status.rs` |
| getting permission to open the keyboard on Linux | `apps/eclipse/src/access.rs` |
| the desktop entry, tray icon and udev rule on Linux | `apps/eclipse/linux/`, installed by `linux_bundle` in `xtask`; the Arch package in `packaging/arch/` |
| starting at login | `apps/eclipse/src/login.rs`, and the bundle in `xtask` |
| a UI state worth a picture | a scene in `apps/eclipse/src/main.rs` and its name in `xtask/src/main.rs` |
| a repository task | a subcommand in `xtask/src/main.rs` |
| a release | a `v<version>` tag on `master`; `.github/workflows/release.yml` builds and publishes it |
| a term | the [Keyboard glossary](docs/internals/keyboard/GLOSSARY.md) |
| a decision worth remembering | an ADR (the `domain-modeling` skill) |
| something about the protocol the code cannot show | [docs/internals/keyboard/protocol.md](docs/internals/keyboard/protocol.md) |
| how a user does something | a section in [docs/user/](docs/user), in the product's voice |
| a setup or debugging procedure | `docs/operations/` |

## Autonomy

The owner reviews after the fact, so an agent does not wait for permission on work that a revert can undo. Make the call, do the work, then say what you did and why. Ask first only when a step cannot be undone or reaches outside this repository. What a feature does and who it is for comes from the owner; how it is built is yours.

### On your own

Read anything; run every command in the Commands table; edit code, tests, docs and skills; tighten a lint; read from a connected keyboard; create commits when the user asked for the change. The owner commits straight to `master`.

These are yours too. The commit body says why, and nothing waits for approval:

- Adding, removing or changing the version of a dependency, or moving the pinned Rune revision.
- A new ADR that supersedes an older one.

If the repo's rules and the task disagree, do the version that keeps the rule and finish it. End your reply with the disagreement and what you recommend changing.

### Ask first

- Writing to a connected keyboard anything the task did not ask for.
- Loosening a check in `xtask/`, `.github/`, `.claude/settings.json`, `.claude/hooks/` or the `[workspace.lints]` table. When your change fails a check that is right, fix the change.

### Never

- Never send the bootloader, firmware-write or factory-reset commands, or add a way to.
- Never `--no-verify`, `git commit -n`, `core.hooksPath` or another hook bypass. `.claude/hooks/block-no-verify.mjs` blocks them. A failing hook is work: fix the cause.
- Never weaken a check to make your own change pass: no deleted or ignored test, no `#[allow]` without a `reason`.
- Never commit secrets, keyboard backups from someone else's keyboard, or anything under `target/`.
- Never rewrite an ADR's decision: write a new ADR that supersedes it.
- Never force-push or rewrite published history unless the user asks.
