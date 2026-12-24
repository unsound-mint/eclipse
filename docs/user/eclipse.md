# Using Eclipse

Eclipse sets up a Dark Project keyboard over its USB cable. Everything you change is stored on the keyboard at once and keeps working on any computer, with or without Eclipse.

## Installing

Download `Eclipse-<version>.dmg` from the project's GitHub Releases, open it and drag Eclipse to Applications. It runs on macOS 13 or later, on Apple silicon and Intel Macs. Open it from Applications; the first time, macOS asks whether to open an app downloaded from the internet.

On Linux there is no download yet. On Arch Linux and its relatives, build the package: `git clone https://github.com/patryksztuczka/eclipse`, then `makepkg -si` in `eclipse/packaging/arch`. It adds Eclipse to the app launcher, the `eclipse-panel` command, and the rule that lets your account reach the keyboard. A Linux build does not update itself; build the package again for a new version.

## Connecting the keyboard

Plug the keyboard into the computer with its USB cable. Until it shows up, Eclipse shows an eclipse over a darkened keyboard and **Searching USB** at the top right. Within a second of the keyboard connecting, its keys, lighting and Profiles open.

If it does not show up, click **Not showing up?** for three things to try. Use a data cable, because some USB-C cables only charge. Plug it straight into the computer, not into a hub or a monitor. Or unplug it, wait a moment and plug it back in.

When the keyboard goes away while Eclipse is open, the window says **The keyboard went dark.** Plug it back in and you are where you left off, since everything you changed is already on the keyboard. **Details** shows when it was lost and what the computer reported.

On Linux the window may say **Linux is hiding the keyboard.** The keyboard is plugged in, but your account is not allowed to use it yet. Click **Allow access** and enter an administrator password. Eclipse adds one small file that allows it, then connects by itself, now and every time after. If no password window opens, click **Copy command** and run the command once in a terminal. With the Arch package you never see this, because it brings the rule along.

If Eclipse cannot reach USB devices at all, it says so and shows the reason. Quit Eclipse and open it again; if that does not help, restart the computer.

## Updates

Eclipse looks for a new version when it starts and every six hours after that, downloads it and checks that it comes from this project. **Settings** shows the version you run. When a new one is ready, **Restart to update** there or in the menu bar icon's menu installs it and starts Eclipse again. If Eclipse was opened at login, the new version starts in the menu bar without a window, as at login. **Check for updates** looks right away.

If Eclipse cannot replace itself, for example when you opened it straight from the disk image, it offers **Download** instead: open the new disk image and drag Eclipse to Applications again.

## Which keyboards it writes to

Eclipse recognises the Dark Project keyboards that the vendor's own panel drives: Onionite, Violet, Midnight, Daylight, Bushido, Celestial, Delta and Fuji.

So far Eclipse has been tried only on the Onionite V2 and the Fuji 87 ANSI UA. With any other model it reads and shows everything but changes nothing on the keyboard, and a yellow box says so. It does not switch Profiles on such a keyboard either. It cannot draw ISO keyboards yet, so the Keys tab shows no picture for them.

## Keys

Open the **Keys** tab and click a key on the picture. Below it, in large type, is what the key sends now, followed by what it can send instead, grouped as Modifiers, Letters & symbols, Navigation, F-keys, Media, Mouse and Special. Click one and the keyboard has it a moment later. If the keyboard does not keep a change, the header says **Not saved**; hover it to see why.

To find something without going through the groups, type in **Search any key…** (⌘F, or Ctrl+F on Windows and Linux). It looks in every group at once: "up" finds ↑ Up, Page Up, Volume up and Scroll up. Click a result to give it to the key. The × clears the search.

On a profile used with a Mac, Media also offers what a Mac keyboard has on its top row: **Brightness down**, **Brightness up**, **Mission Control**, **Spotlight**, **Dictation** and **Do Not Disturb**. Brightness sends F14 or F15, which macOS reads as display brightness; it changes the built-in display and Apple displays, and other monitors do not follow it. Mission Control sends ⌃↑ and Spotlight ⌘Space, macOS's own shortcuts. Dictation and Do Not Disturb send F18 and F19, which macOS does not know until you tell it once:

- Dictation: System Settings → Keyboard → Dictation → Shortcut → Customize, then press the key.
- Do Not Disturb: System Settings → Keyboard → Keyboard Shortcuts → Mission Control → Turn Do Not Disturb On/Off, then press the key.

To get the whole row at once, open the profile's **Edit profile** and turn on **Mac function row**. F1 to F12 then do what they do on a Mac (brightness, Mission Control, Spotlight, dictation, Do Not Disturb, previous, play/pause, next, mute, volume down, volume up), and Fn + F1 to F12 gives plain F-keys. Turning it off puts both layers' F-keys back as they came from the factory.

A key that differs from the factory layout is drawn as a white key. **Restore to** under the name puts the selected key back.

The picture names modifiers the way the Profile's computer does: Win and Alt on a Profile marked **Windows**, ⌘ Cmd and ⌥ Opt on one marked **Mac**. A Profile with no mark uses the names of the computer Eclipse runs on.

**Fn layer** shows what each key does while you hold Fn, the key with the Dark Project logo right of the right Alt.

## Profiles

The keyboard holds three Profiles. The menu at the top right shows the one it uses now; open it to switch to another. Switching changes the keyboard at once, and the Keys and Lighting tabs then show that Profile.

**New profile** in the same menu takes a free slot and opens it for editing. The menu shows how many slots are free; when all three are in use, **New profile** is dimmed.

The pencil beside a Profile in the menu opens it for editing:

- **Name**: the large title at the top; type over it to rename. It is what the menu and the menu bar icon call the Profile. Leave it empty and the Profile is called **Mac** or **Windows** after the computer it is used with, or **Profile 1** to **Profile 3**.
- **Used with**: Windows or Mac. Each one belongs to one Profile.
- **Mac layout**: puts ⌘ Command next to the space bar and ⌥ Option outside it.
- **Restore factory keys**: resets both layers of the Profile. Lighting is not touched.
- **Remove profile**: restores its keys, forgets its name and computer, and frees the slot. If the keyboard was using it, Eclipse switches to another Profile.

The name and the computer a Profile is used with are kept on this computer, not on the keyboard.

## Typing Polish letters on a Mac

1. Leave the keyboard's own Mac mode off: press Fn + W once. (Fn + M turns it on, and it moves Command onto the right Alt, which breaks Polish letters.)
2. Pick the Profile you want for the Mac in the menu at the top right, press the pencil beside it, choose **Mac** under **Used with** and turn on **Mac layout**. Command now sits next to the space bar and Option outside it, as on a Mac keyboard. The right Alt stays Option, so with the macOS **Polski** input source it types `ą ć ę ł ń ó ś ź ż` the same way AltGr does on Windows.
3. Mark another Profile as **Windows** and leave its keys alone.

Turn **Mac layout** off to put the two keys back.

## Switching between computers

The keyboard remembers which Profile it uses when you plug it into another computer. Open **Settings** (the gear at the top right) and turn on **Switch profile when the keyboard connects**: Eclipse then selects this computer's Profile whenever the keyboard appears, for example the Mac Profile when you plug it into the Mac. Turn on **Open at login** so that happens without opening the window.

On a computer without Eclipse, switch Profiles from the keyboard: give a key on the Fn layer the **Next profile** action (Keys tab, Fn layer, Special).

The menu bar icon (in the system tray on Windows and Linux) lists the Profiles in use and switches between them without opening the window.

## Lighting

**Lighting** sets the effect, brightness, speed, direction and colour of the Profile you are editing. Each Profile keeps its own lighting. Pick a colour from the swatches, or the rainbow swatch at the end to cycle through all colours. Effects that pick their own colours, such as **Color cycle**, dim the swatches.

When a Profile uses the **Per key** effect, the Lighting tab reads its key colours from the keyboard and tints each key on the picture in its colour. A key with no colour stays grey. Eclipse cannot change these colours yet, so set them in the vendor's panel. If the keyboard does not answer, the picture stays grey and a line above it says so.

## From a terminal or a shortcut

Eclipse also takes changes as a command, which is handy for a keyboard shortcut or a script. The command goes to the Eclipse that is open. If none is open, it starts one without a window first. With no keyboard connected, the change waits for the next one.

```sh
eclipse-panel --profile 2
eclipse-panel --effect solid --color ffbe00
eclipse-panel --brightness 0
```

| Flag | Takes |
| --- | --- |
| `--profile` | 1, 2 or 3 |
| `--brightness` | 0 (off) to 4 |
| `--effect` | a name from the Lighting tab in small letters with hyphens, such as `sine-wave` |
| `--color` | a colour as `rrggbb`, or `rainbow` |

Lighting flags change the Profile the keyboard is using, or the one named by `--profile` in the same command.

On Linux, Eclipse also keeps the keyboard's state in `$XDG_RUNTIME_DIR/eclipse-panel.json` for desktop bars to show.

## Live test

The **Live test** tab on the right edge of the Keys tab opens a panel that lists each key you press while the window is in front: the character this computer typed, the key that sent it, and its code. The key lights up on the picture while you hold it. Use it to check a remap or a Polish letter without opening another program. Eclipse listens only while the panel is open; close it with the arrow at its top.

## Restoring the factory layout

**Restore factory keys** in the Profile's editor resets both layers of one Profile. Lighting is not touched. The first time Eclipse meets your keyboard it saves a copy of everything on it; **Settings** shows the folder.
