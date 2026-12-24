# Protocol

What the code in `crates/eclipse-protocol` cannot show. Everything here comes from the vendor's web panel (software.darkproject.eu). Transport, Commands in use and Traps are checked against firmware 20.28 and used by the code. [Known from the vendor's panel, not yet checked](#known-from-the-vendors-panel-not-yet-checked) is read from the vendor's JavaScript only, and no keyboard has confirmed it.

## Keyboard family

The vendor's panel drives about 25 models with one class, `CommonKeyboardSeries`. All of them use USB vendor `0x342D` and one of two products.

| Product | Models |
| --- | --- |
| `0xE40F` | about 20 wired models: Violet, Midnight, Daylight, Bushido, Celestial, Delta, Fuji and Onionite, in ANSI, ISO, UA and FR variants |
| `0xE410` | the wireless Onionite, over its cable |

- No command returns a model number. The vendor tells the models on `0xE40F` apart only by the USB product string, which must equal the model's hardware name exactly. Two examples: `DPKB_ONIONITE_87_ANSI_BL` and `ALU87A Onionite V2 Stealth`.
- A hardware name that contains `ISO` switches the vendor's panel to the ISO layout.
- The 2.4 GHz dongle is out of scope. It is product `0xE411` on usage page `0xFF60`, with product string `ONIONITE87_2.4G` or `ONIONITE87_BL_2.4G`. The vendor drives it through another class and another protocol: output report 1, with commands 7 (lighting), 24 (keys), 25 (macros), 36 (snap tap) and 13 (version).
- Other Dark Project families speak other protocols: Witmod `0x0416:0xC345`, Gamma 87 `0x1CA4:0x0101`, Dpone (vendor `0x1A2C`), KD98 TFT (`0x05AC`), ALU85A and Terra Nova (`0x0C45`), Terra Nostra (`0xFEFE`).

## Transport

- Requests go out as feature reports with report id 7 and 255 bytes of payload, on the `0xFF01` collection (interface 2). The answer is read back with a get-feature report; the keyboard needs about 20 ms, and `eclipse-hid` retries six times, 40 ms apart.
- Opening this collection on macOS needs no Input Monitoring permission. The `0xFF00` collection sends an input report `0xF1` when the active profile changes, but reading it would need that permission, so the app polls the active profile every 700 ms instead.
- Fn held alone sends no input report on any interface: the boot keyboard (interface 0), every collection of interface 1 including `0xFF00`, and `0xFF01`. Fn + F1 on a layer that maps it to F1 arrives as a plain F1 on interface 0. Checked on firmware 20.28 by reading every collection while Fn was pressed, held and released.
- A reply's byte *n* is the write payload's byte *n − 1*: a read returns the record shifted by one behind the echoed command.

## Commands in use

| Command | Request | Reply |
| --- | --- | --- |
| `0x81` | active profile | byte 1: profile number, 1 to 3, as `0x01` sends it |
| `0x82 p` | settings of profile *p*: lighting, debounce and more | the record, written back with `0x02` |
| `0x83 p l` | keymap of profile *p*, layer *l* (1 base, 2 Fn) | 248 keymap bytes from byte 7 |
| `0x88` | version | vendor, product, firmware at bytes 9, 11 and 13 |
| `0x8B` | timing | byte 1 sleep minutes, byte 2 debounce ms |
| `0x01 p` | select profile *p* | |
| `0x02` | write a profile's settings | |
| `0x03 p l` | write a keymap | |

A command moves here from the unchecked table below when the code decodes it and a test checks it against recorded replies. The app never sends `0x30`, `0x32` or `0x01 0xFF` ([Keyboard ADR 0001](adr/0001-never-send-commands-that-can-brick-the-keyboard.md)).

## Known from the vendor's panel, not yet checked

Offsets in `[n]` count the payload from the command byte, without the report id. The vendor waits 100 ms between a request and its reply.

The rows marked "unchecked" are `Request` variants, but none is a checked command ([Keyboard ADR 0004](adr/0004-write-only-commands-someone-has-checked.md)). The simulator answers and stores them, and the worker refuses every one of their writes. The only one the app sends is the `0x8A` read, when the Lighting tab shows a Profile whose Effect is Per-key. A reply is accepted only when it echoes the header of its read: the macro id, the layer and profile, or the profile, colour slot and chunk. A snap tap reply is checked by its command byte alone. No keyboard has confirmed these echoes, so a keyboard that does not send them back fails the read instead of showing the wrong record.

| Command | Direction | Does | Payload | In the code |
| --- | --- | --- | --- | --- |
| `0x84` / `0x04` | read / write | macro repeat mode per key | `[1]` layer, 0 base or 1 Fn; `[2]` profile; write: 2 bytes per slot from `[7]` | unchecked |
| `0x85` / `0x05` | read / write | macro contents | `[1]` macro id; events from `[7]` (read reply: byte 8 counting the report id), 3 bytes each | unchecked |
| `0x89` / `0x09` | read / write | snap tap | `[1]` profile; write: `[2]` enabled, triplets from `[7]`; read: enabled, then triplets | unchecked |
| `0x8A` / `0x0A` | read / write | per-key colours | `[1]` profile; `[2]` custom slot 1..5; `[3]` chunk 1..2; 192 data bytes from `[7]` | unchecked |
| `0x0B` | write | sleep and debounce | `[1]` sleep, `[2]` debounce; units unconfirmed | unchecked |
| `0x8B` | read | timing, battery | reply byte 3 battery level, byte 4 wireless module version, on wireless models | not decoded |

A recording names these reads as the owner's record script does: `p1c2x1` for profile 1, colour slot 2, chunk 1; `p1r0` and `p1r1` for the repeat modes of the Base and Fn layers; `m3` for macro 3; `p1snap` for snap tap. A backup holds none of them.

### Macro repeat mode (`0x84` / `0x04`)

- The layer here is 0-based, unlike `0x83`. The vendor sends one report per layer.
- Each slot holds two bytes: `00 01` no repeat, `00 N` repeat N times (N ≤ 255), `00 00` toggle, `FF FF` while held.
- The vendor's write looks misaligned for the Fn layer. It fills a 512-byte array with a stride of 192 bytes per layer but sends a stride of 256. Do not copy it as it is.

### Macro contents (`0x85` / `0x05`)

- At most 10 macros, one report each, no paging. At most 80 events per macro.
- An event is `[delay high | 0x80 when key down, delay low, code]`.
- Codes are HID usages. Mouse buttons use 183 left, 184 right, 185 middle, 186 forward, 187 back, and 192 and 193 for scroll.
- The vendor's encoder writes an event count at index 0, then overwrites it with the first event. This looks like a vendor bug.

### Snap tap (`0x89` / `0x09`)

- A triplet is (type, key 1 usage, key 2 usage). The meaning of the type byte is unknown.
- A read lists triplets until key 1 is 0. The protocol has room for 40; the vendor's UI offers 20.
- Toggling snap tap on the keyboard sends an unsolicited input report `0xF0` on the `0xFF00` collection, with byte 5 set to 0 or 1. Reading it needs Input Monitoring, as for `0xF1`.

### Per-key colours (`0x8A` / `0x0A`)

- The colours form a 512-byte array. For LED index *i*, red is at `[i]`, green at `[96 + i]`, blue at `[192 + i]`. The vendor maps each key to an LED index per model.
- Chunk 1 carries bytes 0..191, all red and green. Chunk 2 carries bytes 192..383, blue and then zeros.
- Byte 52 of the profile settings picks the slot: 1..5 when the Effect is Per-key (14), else 0. Each profile can keep five per-key designs. The Lighting tab reads this byte to choose which design to show.

### Profile settings bytes the app does not read yet

Offsets in the profile settings (`0x82` / `0x02`):

- `[7]`: polling rate, an index into 0, 125, 250, 500 and 1000 Hz.
- `[87]`: input latency, an index into 0, 2, 8 and 12.
- Reply byte 86 may be a colour count for Breathing and Rain. Unsure.

The vendor hides polling rate and latency for the Onionite (`PerformanceFlag` false), so its firmware may not support them.

### Action kinds

What the vendor's panel puts in a keymap's kind byte:

| Kind | Action | Code |
| --- | --- | --- |
| 0 | disabled | |
| 1 | key | HID usage |
| 3 | consumer | media 0..7; Windows shortcuts 8, 15, 16, 17 |
| 5 | macro | macro id |
| 6 | firmware function | 0 is Fn |
| 8 | profile step | 0 next, 4 previous |
| 9 | mouse | 1 left, 2 right, 3 middle, 4 back, 5 forward, 6 and 7 scroll, 8 DPI |
| `0xE0` \| modifiers | combo | HID usage; modifier bit 0 Ctrl, 1 Shift, 2 Alt, 3 Win |

Kind 11 is not in the vendor's panel (see [Traps](#traps)).

### Not in the vendor's panel

The vendor's panel for this family has no command to read or set the Windows or Mac mode (Fn+W, Fn+M), no Win lock command, and no separate report-rate command.

## Traps

- `0x02` stores the settings in the active profile, whatever profile number the record carries. Seen on a Fuji 87 ANSI UA, firmware 20.28: a record numbered 2 replaced the settings of profile 3 while profile 3 was active, and profile 2 kept its own. The worker therefore reads the active profile right before each `0x02` write and drops the write when the keyboard has moved to another profile. `0x03` does go to the profile it names.
- The settings hold 8 colours: red at `[58..65]`, green at `[66..73]`, blue at `[74..81]`. The byte at `[37 + effect]` picks one of them, or is 8 for rainbow. A Fuji 87 ANSI UA with 7 there shows white, its eighth colour; 1 to 6 are inferred from that. The vendor's panel writes only 0 or 8 to this byte and never reads it back.
- A `0x03` write to a profile's base layer is acknowledged but not kept until a `0x03` write to the same profile's Fn layer follows it. The vendor's panel always writes both. The worker writes the Fn layer back after every base layer write.
- A `0x83` reply carries the 192 keymap bytes and then 56 bytes left over from an earlier reply, often the start of the Fn layer. They are not part of the keymap.
- The factory Fn layer in the vendor's JavaScript differs from what a new keyboard holds at Space, Insert and Home. `factory.rs` keeps the layer read from an untouched keyboard.
- Action kind 11 appears on Fn + 1, 2, 3 and 4 with codes 1, 2, 3 and 6 and is not in the vendor panel. It is shown as an unknown action and left alone.
- Speed is stored inverted (`5 − level`), and the breathing effect needs a flag the others leave at 8. `lighting.rs` hides both.
