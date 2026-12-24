# Control a running Eclipse from the command line

**Status:** accepted, 2026-12-24.

Desktop bars, launchers and window manager shortcuts on Linux change settings by running a program, and they show state by reading a file or a program's output. Only one program can hold the keyboard's `0xFF01` interface comfortably: two readers take each other's replies. So a second tool that talks to the keyboard on its own is not an option while Eclipse runs.

`eclipse --profile 2 --brightness 3 --effect solid --color ffbe00` hands its flags to the Eclipse that is already open and ends. Rune's `single_instance` carries them, so there is no socket or protocol of our own. When no Eclipse is open, the same command starts one in the background. A change that finds no keyboard waits for the next one that connects.

On Linux, Eclipse keeps what a bar shows in `$XDG_RUNTIME_DIR/eclipse-panel.json`: whether a keyboard is connected, its Profiles, and the lighting of the active Profile. The file is replaced in one step when something changes and removed when Eclipse quits, so a bar can watch it and needs no polling. A crash leaves it behind; `pid` lets a reader notice that. `format` is 1; it changes when a field changes meaning or goes away, not when one is added.

## Consequences

- A command goes through the same state and worker as a click, so it follows the same rules: nothing is written to a model nobody has checked, and a change that did not reach the keyboard shows as **Not saved**.
- A wrong flag is refused whole, with exit code 2. A command that was handed over always ends with 0, because it passes the flags to a process of its own and does not wait for an answer; the log has the reason when Eclipse ignored one.
- Lighting commands change the active Profile and make it the one being edited.
- Arguments without one of the four flags are ignored, since macOS and developer tools add their own.
- Rune starts an app again when it quits within five seconds of a launch it handed over and no window was shown. Quitting from the tray right after a command therefore brings Eclipse back once.
- `--effect` does not offer Per key: which design to show is not something a flag can say yet.

## Considered options

- A D-Bus service: the usual choice for a Linux desktop, but a new dependency and an interface to keep stable, for four settings.
- A socket with requests and replies: gives a command an answer, but it is a second protocol to design and test on three systems.
- A separate command line tool on `eclipse-hid`: reads the keyboard at the same time as the app, and each gets the other's replies.
