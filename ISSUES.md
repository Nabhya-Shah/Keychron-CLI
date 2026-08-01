# Known Issues

This file tracks bugs, limitations, and open questions. Fixed items are moved to [ROADMAP.md](./ROADMAP.md).

---

## 🔴 Critical: Effect ID Mapping Does Not Match Firmware

**Status:** Open  
**Discovered:** 2026-08-01  
**Reporter:** User testing against stock K10 Pro firmware

### Symptoms

- `keychron led get` reports incorrect effect names. For example:
  - When the keyboard is physically set to **Solid Splash** (via the light key or Keychron Launcher), the tool reads back **"Rainbow Beacon"** (ID 21).
  - When set to **Reactive Multinexus**, the tool reads back **"Dual Beacon"** (ID 20).
- The effect list shown by `keychron led list` does not match what the Keychron Launcher website or the physical keyboard buttons produce.
- The `keychron led set --effect <name>` command sets the wrong visual effect because the internal ID→name map is wrong.

### Root Cause

The `effect_name()` and `parse_effect_name()` functions in `src/commands/led.rs` were based on an assumed QMK RGB Matrix standard enum ordering. The K10 Pro stock firmware uses a **different, custom effect table**. The Keychron Launcher (keychron.com) and the physical backlight key both work correctly because they use Keychron's own mapping, not the QMK standard.

Additionally, the stock firmware supports **more than effects 0-22**. The Keychron Launcher exposes effects like Reactive Multinexus, Splash, Starlight, etc., which means these effects are present in the stock firmware — they just use different IDs than we assumed.

### What Needs to Happen

1. **Capture the actual firmware effect table.** The only reliable way is to:
   - Use the Keychron Launcher or physical keyboard buttons to set each effect by name.
   - Run `keychron led get` after each change and record the reported ID.
   - Build a corrected `id → name` map from real hardware data.
2. **Update `effect_name()` and `parse_effect_name()`** with the verified mapping.
3. **Verify color handling.** When the user changes effects via the physical button, does the hue/saturation persist correctly? Or does each effect have a fixed color? The Keychron Launcher appears to allow color changes on some effects but not others.

### Workaround (Current)

- Use the physical backlight key or the Keychron Launcher website to change effects.
- Do not rely on `keychron led get` for accurate effect names until the mapping is corrected.
- Do not use `keychron led set --effect <name>` for effects beyond ID 22 until the mapping is fixed.

---

## 🟡 Medium: Color Behavior Inconsistent Across Effects

**Status:** Open  
**Discovered:** 2026-08-01

### Symptoms

- When setting an effect via `keychron led set`, the hue/saturation from the previous effect sometimes persist, producing unexpected colors (e.g., cyan when the user expects red or white).
- Some effects (e.g., Rainbow Pinwheels) ignore hue/saturation entirely, which is expected for rainbow/cycle effects but is not communicated to the user.
- When the user selects "Reactive Multinexus" from the Keychron Launcher, it appears white by default — suggesting that reactive/splash effects may have fixed colors in the stock firmware, or the Launcher sets specific hue/saturation values that we haven't replicated.

### What Needs to Happen

- Document which effects respect hue/saturation and which ignore it.
- Determine if reactive/splash effects have fixed colors on stock firmware or if they accept custom hue/saturation via VIA.

---

## 🟡 Medium: SRGBmods Firmware Support Untested

**Status:** Open

The raw HID per-key RGB path in `src/device/led_hw.rs` is scaffolded but has never been tested because the SRGBmods firmware has not been flashed. Until tested:

- The `check_firmware()` function in `led_hw.rs` assumes PID `0x02A0` and may have incorrect protocol details.
- The `set_all_leds`, `set_key_led`, `set_direct_mode`, and `set_keyboard_mode` functions are unverified.
- Batch size, LED count (108), and endpoint addressing are based on SRGBmods documentation and may need adjustment.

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

`Cargo.lock` is currently committed. For a library, this is discouraged. Since this is a binary/CLI tool, it's debatable, but the lockfile should either be removed or gitignored for a cleaner repo.
