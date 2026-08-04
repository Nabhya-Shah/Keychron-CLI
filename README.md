# Keychron K10 Pro CTL

Native Linux CLI tool for Keychron K10 Pro key remapping, macros, and LED control. Replaces the Chromium-dependent Keychron Launcher web app with a single native binary.

## Features

- **Keymap management** — Read, write, and reset the 4-layer keymap to/from JSON files
- **Macro support** — Export and import macros with full encode/decode of the VIA binary format
- **LED control** — Get/set LED effects, brightness, speed, hue, and saturation via the VIA protocol
- **LED presets** — Pre-configured lighting profiles (sunset, ocean, matrix, rainbow, minimal)
- **EEPROM save** — Persist LED settings to the keyboard's non-volatile memory
- **LED list** — Shows all 23 effects with their IDs in Keychron Launcher order

## Supported Hardware

| Mode | VID:PID | Status |
|------|---------|--------|
| Wired (stock) | `3434:02a1` | Fully supported |
| Wired (SRGBmods) | `3434:02a0` | Partially scaffolded (raw HID per-key RGB, untested) |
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
keychron led list                              # List all 23 available effects
keychron led set --effect breathing --hue 21 --brightness 220
keychron led set --effect 20                    # REACTIVE_MULTINEXUS by ID
keychron led save                              # Save to EEPROM
keychron led preset sunset                     # Apply a preset
```

#### Available Presets

| Preset   | Effect           | Description              |
|----------|------------------|--------------------------|
| sunset   | BREATHING        | Warm orange pulse (hue 21) |
| ocean    | BREATHING        | Deep blue slow pulse     |
| matrix   | TYPING_HEATMAP   | Cyan typing heatmap      |
| rainbow  | CYCLE_ALL        | Full rainbow cycle       |
| minimal  | SOLID_COLOR      | Dim static white         |

#### Hue Reference (0-255)

| Value | Color  |
|-------|--------|
| 0     | Red    |
| 21    | Orange |
| 85    | Green  |
| 120   | Cyan   |
| 170   | Blue   |
| 213   | Magenta|

#### Effect IDs

Effect names match the Keychron Launcher website exactly. Use either the name or numeric ID:

```bash
keychron led set --effect breathing          # Same as --effect 2
keychron led set --effect reactive_multinexus # Same as --effect 20
```

## Project Structure

```
keychron-k10-pro-ctl/
├── Cargo.toml
├── Cargo.lock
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

- **SRGBmods raw HID per-key RGB** is scaffolded but untested (requires flashing modified firmware).
- **Reactive effects** may have fixed base colors on stock firmware.
- **Bluetooth mode** not yet supported.

## License

MIT
