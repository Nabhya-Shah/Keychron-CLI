# Roadmap

## Phase 1: Device Discovery & HID Basics — Complete

**Status:** Done

- Rust CLI scaffold with `clap` subcommands (info, keymap, macro, led)
- `via-protocol` crate integrated for VIA communication
- Custom HID device layer as fallback
- Verified against hardware: VIA protocol v11, 4 layers, QmkRgbMatrix lighting channel

## Phase 2: Keymap Support — Complete

**Status:** Done

- Read current keymap via VIA dynamic keymap buffer protocol
- Write keymap from JSON file back to keyboard
- Keymap reset to firmware defaults
- Human-readable keycode names (KC_ESC, KC_A, etc.)
- Round-trip: read → edit → write → verify
- 5 unit tests for keycode mapping and round-trip serialization

## Phase 3: Macro Support — Complete

**Status:** Done

- 16 macros, 1002-byte buffer
- Macro get/set with binary format encode/decode
- Null-delimited sequences, ASCII delay strings
- 5 unit tests for macro encode/decode round-trip

## Phase 4: LED Control — Working (effect mapping needs correction)

**Status:** Functional, but effect ID→name mapping is incorrect

- Get/set LED effect, brightness, speed, hue, saturation
- Effect list with QMK RGB Matrix effect names
- Preset system (sunset, ocean, matrix, rainbow, minimal)
- EEPROM save (persists across reboots)
- Readback verification (detects firmware rejection of unsupported effects)
- Numeric effect IDs accepted via CLI

**Known Issues:**
- The `effect_name()` mapping does not match the K10 Pro stock firmware's effect table. `keychron led get` reports wrong names for effects set via the physical key or Keychron Launcher.
- The stock firmware supports more effects than 0-22. See [ISSUES.md](./ISSUES.md#-critical-effect-id-mapping-does-not-match-firmware).

## Phase 5: Advanced LED (Per-Key RGB) — Planned

**Status:** Scaffolded, not implemented

- Raw HID protocol for per-key RGB control (`led_hw.rs` has the protocol structure)
- Requires SRGBmods firmware to be flashed
- Would enable effects like Solid Reactive Multinexus with custom colors
- Currently blocked on SRGBmods firmware flash and protocol verification

## Phase 6: Polish — In Progress

**Status:** Partially done

- [x] Error messages
- [x] `--help` text (via clap)
- [ ] Shell completions (fish/bash/zsh)
- [x] udev rule file included
- [x] README
- [x] ISSUES tracking
- [ ] Man pages

## Future Phases

### Phase 7: Bluetooth Support
- VID:PID `3434:0280` for Bluetooth mode
- Profile switching between wired and BT modes

### Phase 8: Profile Management
- Multiple keymap/LED/macro profiles
- Profile switching via CLI or keyboard shortcuts

### Phase 9: Firmware Flashing
- Integration with dfu-util for K10 Pro bootloader mode
- Automated download and flash of stock and SRGBmods firmware

### Phase 10: Effect Mapping Correction
- Capture actual firmware effect table via hardware testing
- Correct `effect_name()` and `parse_effect_name()` to match real behavior
- Validate color handling per effect type
