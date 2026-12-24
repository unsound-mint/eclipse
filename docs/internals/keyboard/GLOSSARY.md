# Keyboard glossary

The words the code uses for a Dark Project keyboard and its configuration. Code in `crates/` and `apps/eclipse` uses them as written here.

- **Keyboard**: one connected Dark Project keyboard of the vendor's common family, reached through its configuration interface. Its Model says which one it is; a Keyboard whose name is in no Model is an unknown model.
- **Model**: one keyboard of the common family, known by the exact name it reports over USB, with a display name and a physical layout. The Onionite V2 is one Model. See the [keyboard family](protocol.md#keyboard-family).
- **Checked model**: a Model someone has tried the app on with a real keyboard. The app writes only to a checked model and only reads the others ([Keyboard ADR 0003](adr/0003-write-only-to-models-someone-has-checked.md)).
- **Request**: one command the app sends, a 255-byte feature report with report id 7. Its first byte is the command; `0x8x` reads, `0x0x` writes.
- **Checked command**: a kind of Request someone has sent to a real keyboard and checked against its recorded replies. The commands the app reads and writes keymaps, Profile settings and the Active profile with are checked; the per-key colours, macro, repeat mode, snap tap and sleep and debounce commands are not. The app writes only with checked commands, and sends an unchecked read only when the user opens what it reads ([Keyboard ADR 0004](adr/0004-write-only-commands-someone-has-checked.md)).
- **Reply**: the feature report the keyboard returns for the last Request. Its first byte echoes the command. A Reply that answers another Request is refused.
- **Profile**: one of the three complete configurations stored on the keyboard, numbered 1 to 3. Exactly one is active, and the keyboard keeps it when it moves to another computer.
- **Active profile**: the Profile the keyboard uses right now.
- **Layer**: the Base layer (keys as pressed) or the Fn layer (keys pressed while Fn is held). Each Profile has both.
- **Keymap**: what every Slot of one Layer of one Profile does: 96 codes, 96 kinds, and a tail the app copies back unchanged.
- **Slot**: the position of a physical key in a Keymap. `layout.rs` maps each **Physical key**, named by its W3C `code` (`AltLeft`, `KeyM`, `Fn`), to its Slot.
- **Action**: what a Slot does: a key (a HID usage), a combo (modifiers plus a usage), a media key, a mouse button, a profile step, a macro, a firmware function, or nothing.
- **Firmware function**: an Action the keyboard performs itself, such as Fn, the Windows mode and the Mac mode. The app shows unknown ones by number.
- **Factory keymap**: what a Layer holds out of the box. Keys that differ from it are marked in the panel.
- **Profile settings**: the per-Profile record that holds the Lighting, the debounce time and settings the app does not read yet, such as the polling rate and input latency. The app writes the parts it does not change back as it read them.
- **Lighting**: the Effect, brightness, speed, direction and colour of one Profile, the part of its Profile settings the Lighting tab edits.
- **Effect**: one of the fifteen lighting animations, from Wave to Per-key.
- **Per-key colours**: one colour for every Slot of the keyboard, used when the Effect is Per-key. A key's LED has the same index as its Slot.
- **Colour slot**: one of the five Per-key colours designs each Profile stores, numbered 1 to 5. The lighting record names the one in use.
- **Macro**: a recorded list of at most 80 Macro events, played when a key's Action is a macro. The keyboard stores up to 10, numbered 1 to 10.
- **Macro event**: one key or mouse button going down or up in a Macro, with the delay in milliseconds before it, at most 32767.
- **Repeat mode**: how a key that plays a Macro repeats it: once, a set number of times, on and off with each press, or for as long as the key is held. Each Slot of each Layer has one.
- **Snap tap**: a Profile's on/off switch and its list of up to 40 key pairs, each with a kind byte whose meaning is unknown. The usual meaning of the name is that the last key pressed of a held pair wins; no keyboard has confirmed it here.
- **Mac layout**: the panel's preset that swaps the left Alt and Windows keys in one Profile ([Keyboard ADR 0002](adr/0002-a-mac-layout-in-a-profile-not-the-firmware-mac-mode.md)).
- **Role**: the computer a Profile is for, Windows or Mac, kept on this computer only. On Linux the app calls the Windows Role Linux. Each Role belongs to at most one Profile.
- **Profile name**: what the panel calls a Profile, kept on this computer only: the name the user gave it, else its Role, else "Profile" and its number.
- **Profile in use**: a Profile that has a Role, a Profile name of its own, keys that differ from the Factory keymap, or is the Active profile. The others are free, and New profile takes the first free one.
- **Auto switch**: selecting the Profile whose Role matches this computer whenever the Keyboard connects.
