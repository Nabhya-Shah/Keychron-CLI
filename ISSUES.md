# Known Issues

This file tracks bugs, limitations, and open questions. Resolved items are noted as such.

---

## ✅ Resolved: Effect ID Mapping Fixed

**Status:** Fixed (2026-08-04)

### Problem

The `effect_name()` function used the QMK standard RGB Matrix enum ordering, which does not match the K10 Pro stock firmware's actual effect table. The Keychron Launcher website uses a custom ordering. For example:

- The tool reported ID 2 as "Alphas Mods" — it is actually **BREATHING**
- The tool reported ID 3 as "Gradient Up Down" — it is actually **BAND_SPIRAL_VAL**
- The tool reported ID 20 as "Dual Beacon" — it is actually **REACTIVE_MULTINEXUS**

### Fix

Updated `effect_name()` and `parse_effect_name()` in `src/commands/led.rs` to use the Keychron Launcher's effect ordering (23 effects, IDs 0-22). The full corrected mapping:

| ID | Name |
|----|------|
| 0  | None |
| 1  | SOLID_COLOR |
| 2  | BREATHING |
| 3  | BAND_SPIRAL_VAL |
| 4  | CYCLE_ALL |
| 5  | CYCLE_LEFT_RIGHT |
| 6  | CYCLE_UP_DOWN |
| 7  | RAINBOW_MOVING_CHEVRON |
| 8  | CYCLE_OUT_IN |
| 9  | CYCLE_OUT_IN_DUAL |
| 10 | CYCLE_PINWHEEL |
| 11 | CYCLE_SPIRAL |
| 12 | DUAL_BEACON |
| 13 | RAINBOW_BEACON |
| 14 | JELLYBEAN_RAINDROPS |
| 15 | PIXEL_RAIN |
| 16 | TYPING_HEATMAP |
| 17 | DIGITAL_RAIN |
| 18 | REACTIVE_SIMPLE |
| 19 | REACTIVE_MULTIWIDE |
| 20 | REACTIVE_MULTINEXUS |
| 21 | SPLASH |
| 22 | SOLID_SPLASH |

### Verification

All 23 effects were tested against the physical keyboard. Both named effects (`breathing`, `reactive_multinexus`, etc.) and numeric IDs (0-22) set correctly and read back with the proper name. Unsupported IDs (23+) are properly rejected with a clear error message.

---

## 🟡 Medium: Color Behavior on Reactive Effects

**Status:** Observed, not investigated

The `REACTIVE_*` effects (IDs 18-20) appear white by default when set from the Keychron Launcher. Setting hue/saturation via `keychron led set --effect reactive_multinexus --hue X --saturation Y` changes the color of the reactive flash, but the base (idle) color is always white/dark. This may be expected firmware behavior, or the firmware may need a different command sequence to set both base and reactive colors.

**What would help:** Testing with SRGBmods firmware, which may expose more color control options.

---

## 🟡 Medium: SRGBmods Firmware Support Untested

**Status:** Open

The raw HID per-key RGB path in `src/device/led_hw.rs` is scaffolded but has never been tested because the SRGBmods firmware has not been flashed. Until tested:

- The `check_firmware()` function in `led_hw.rs` assumes PID `0x02A0` and may have incorrect protocol details.
- The `set_all_leds`, `set_key_led`, `set_direct_mode`, and `set_keyboard_mode` functions are unverified.
- Batch size (9), LED count (108), and endpoint addressing are based on SRGBmods documentation and may need adjustment.

---

## 🟢 Low: No Shell Completions

**Status:** Planned

The CLI uses `clap` with derive macros, which can generate fish, bash, and zsh completions. This has not been implemented yet.

---

## 🟢 Low: No Man Pages

**Status:** Planned

---

## 🟢 Low: Bluetooth Mode Not Supported

**Status:** Planned

The keyboard enumerates as VID:PID `3434:0280` in Bluetooth mode. The current code only opens wired mode (`3434:02a1`). Supporting BT would require:

- Detecting and opening the BT HID interface.
- Handling the different VIA usage page/usage or raw HID interface.
- Profile switching between wired and BT saved settings.

---

## 🟢 Low: No Automated Firmware Flashing

**Status:** Planned

Flashing the bootloader (Fn+J+Z) requires `dfu-util`. An automated flash command would:

- Download the correct firmware binary.
- Put the keyboard in bootloader mode.
- Run `dfu-util` with the correct arguments.
- Verify the flash succeeded.

---

## 🟢 Low: No udev Rule Installer Script

**Status:** Partial

The `assets/99-keychron-k10-pro.rules` file exists but there is no installer script. Users must manually copy it to `/etc/udev/rules.d/`.

---

## 🟢 Low: Cargo.lock Committed

**Status:** Open

`Cargo.lock` is currently committed. Since this is a binary CLI tool (not a library), pinning dependencies is acceptable, but the lockfile could be gitignored for a cleaner repo if desired.

---

## 🟢 Low: No Effect Name on `led set` Output Color

**Status:** Observed

When changing hue/saturation while keeping the same effect (e.g., `keychron led set --effect breathing --hue 120`), the color updates correctly. But there is no way to preview the color from the CLI. A future enhancement could show a color swatch or hex representation.
