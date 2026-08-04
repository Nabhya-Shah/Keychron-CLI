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

## Phase 4: LED Control — Complete

**Status:** Done

- Get/set LED effect, brightness, speed, hue, saturation
- Effect list with all 23 effects (correct Keychron Launcher mapping)
- Preset system (sunset, ocean, matrix, rainbow, minimal)
- EEPROM save (persists across reboots)
- Readback verification (detects firmware rejection of unsupported effects)
- Numeric effect IDs accepted via CLI
- Effect names match Keychron Launcher website exactly

**Notes:**
- All 23 effects (IDs 0-22) are supported on stock firmware.
- Effect mapping was corrected after comparing against the Keychron Launcher website and physical keyboard behavior. See [ISSUES.md](./ISSUES.md) #effect-id-mapping.
- SRGBmods-only effects (reactive per-key RGB) are not yet supported. See Phase 5.

## Phase 5: Advanced LED (Per-Key RGB) — Planned

**Status:** Scaffolded, not implemented

- Raw HID protocol for per-key RGB control (`led_hw.rs` has the protocol structure)
- Requires SRGBmods firmware to be flashed
- Would enable individual key color programming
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
