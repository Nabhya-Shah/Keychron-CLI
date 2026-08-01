# Keychron K10 Pro CTL

Native Linux CLI tool for Keychron K10 Pro key remapping, macros, and LED control. Replaces the Chromium-dependent Keychron Launcher web app with a single native binary.

## Features

- **Keymap management** — Read, write, and reset the 4-layer keymap to/from JSON files
- **Macro support** — Export and import macros with full encode/decode of the VIA binary format
- **LED control** — Get/set LED effects, brightness, speed, hue, and saturation via the VIA protocol
- **LED presets** — Pre-configured lighting profiles (sunset, ocean, matrix, rainbow, minimal)
- **EEPROM save** — Persist LED settings to the keyboard's non-volatile memory
- **Raw HID fallback** — Direct HID access for advanced per-key RGB (requires SRGBmods firmware)

## Supported Hardware

| Mode | VID:PID | Status |
|------|---------|--------|
| Wired (stock) | `3434:02a1` | Supported |
| Wired (SRGBmods) | `3434:02a0` | Partial (raw HID per-key RGB, untested) |
| Bluetooth | `3434:0280` | Not yet supported |

## Requirements

- Linux (tested on Cachy OS / Arch)
- Rust toolchain (rustup, stable)
- hidapi system library: `sudo pacman -S hidapi-libusb`
- udev rules for non-root HID access (see below)

## Installation

```bash
git clone https://github.com/<your-username>/keychron-k10-pro-ctl.git
cd keychron-k10-pro-ctl
cargo build --release
sudo cp target/release/keychron-k10-pro-ctl /usr/local/bin/keychron
```

### udev Rules

```bash
sudo cp assets/99-keychron-k10-pro.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Add your user to the input group:

```bash
sudo gpasswd -a $USER input
```

## Usage

### Device Info

```bash
keychron info
```

Prints VIA protocol version, layer count, and device info.

### Keymap

```bash
keychron keymap get                           # Export to stdout
keychron keymap get -o /path/to/keymap.json    # Export to file
keychron keymap set /path/to/keymap.json       # Upload from file
keychron keymap reset                          # Reset to firmware defaults
```

### Macros

```bash
keychron macro get                             # Export to stdout
keychron macro set /path/to/macros.json        # Upload from file
```

### LED Control

```bash
keychron led get                               # Show current settings
keychron led list                              # List available effects
keychron led set --effect breathing --hue 21 --brightness 220
keychron led set --effect 5                    # Numeric ID also works
keychron led save                              # Save to EEPROM
keychron led preset sunset                     # Apply a preset
```

#### Available Presets

| Preset   | Effect       | Description               |
|----------|--------------|---------------------------|
| sunset   | Breathing    | Warm orange pulse (hue 21)|
| ocean    | Breathing    | Deep blue slow pulse      |
| matrix   | Breathing    | Cyan breathing (hue 120)  |
| rainbow  | Cycle All    | Full rainbow cycle        |
| minimal  | Solid Color  | Dim static white          |

#### Hue Reference (0-255)

| Value | Color  |
|-------|--------|
| 0     | Red    |
| 21    | Orange |
| 85    | Green  |
| 170   | Blue   |
| 213   | Magenta|

## Project Structure

```
keychron-k10-pro-ctl/
├── Cargo.toml
├── README.md
├── ROADMAP.md
├── ISSUES.md
├── .gitignore
├── assets/
│   └── 99-keychron-k10-pro.rules
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── commands/
│   │   ├── info.rs
│   │   ├── keymap.rs
│   │   ├── macro.rs
│   │   └── led.rs
│   ├── config/
│   │   ├── keymap.rs
│   │   └── macro.rs
│   └── device/
│       ├── hid.rs
│       └── led_hw.rs
└── tests/
    ├── keymap_tests.rs
    └── macro_tests.rs
```

## Known Limitations

See [ISSUES.md](./ISSUES.md) for the full list.

- **Effect ID mapping is incomplete.** The stock firmware supports effects that our tool does not correctly name. `keychron led get` may report incorrect effect names. See [ISSUES.md](./ISSUES.md#-critical-effect-id-mapping-does-not-match-firmware).
- **Bluetooth mode not supported.**
- **SRGBmods raw HID per-key RGB is scaffolded but untested.**
- **No shell completions or man pages yet.**

## License

MIT
