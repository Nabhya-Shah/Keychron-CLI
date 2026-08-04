use crate::ui::color;
use crate::ui::keyboard_preview;
use crate::ui::layout::{ALL_EFFECTS, PRESETS};
use crate::device::{KeyboardHandle, DeviceError, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use crossterm::execute;
use crossterm::terminal::{self, enable_raw_mode, disable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use std::io::Write;

enum Mode {
    Browse,
    Tune,
}

struct State {
    mode: Mode,
    effect_idx: usize,
    hue: u8,
    saturation: u8,
    brightness: u8,
    speed: u8,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Mode::Browse,
            effect_idx: 0,
            hue: 0,
            saturation: 255,
            brightness: 199,
            speed: 100,
        }
    }
}

pub fn run() -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let proto = protocol.detect_lighting_protocol()
        .ok_or_else(|| DeviceError::Protocol("No lighting protocol detected".into()))?;
    let current = protocol.read_lighting_values(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let mut state = State {
        hue: current.hue,
        saturation: current.saturation,
        brightness: current.brightness,
        speed: current.speed,
        effect_idx: ALL_EFFECTS
            .iter()
            .position(|(_, id)| *id == current.effect_id)
            .unwrap_or(0),
        ..Default::default()
    };

    let mut stdout = std::io::stdout();

    execute!(
        stdout,
        EnterAlternateScreen,
        terminal::Clear(terminal::ClearType::All),
    )?;
    enable_raw_mode()?;

    let result = run_tui(&mut state);

    disable_raw_mode()?;
    execute!(
        stdout,
        LeaveAlternateScreen,
    )?;
    stdout.flush()?;

    result
}

fn render(state: &State) -> String {
    let (_, effect_id) = ALL_EFFECTS[state.effect_idx];

    let mut buf = String::new();
    buf.push_str(&format!(
        "{}{}{}\n",
        color::ansi_fg_color(state.hue, state.saturation, 255),
        "Keychron K10 Pro - LED Control",
        color::reset_style()
    ));
    buf.push('\n');

    buf.push_str("Presets:\n");
    buf.push(' ');
    for (i, (name, desc)) in PRESETS.iter().enumerate() {
        let label = if i == state.effect_idx % PRESETS.len() {
            format!("[{name}]", name = color::ansi_fg_color(0, 0, 255))
        } else {
            name.to_string()
        };
        buf.push_str(&format!("{label} ({desc})  "));
    }
    buf.push_str("\n\n");

    buf.push_str("Effects (up/down to browse):\n");
    let start = state.effect_idx.saturating_sub(2);
    let end = (start + 6).min(ALL_EFFECTS.len());
    for (idx, (name, id)) in ALL_EFFECTS.iter().enumerate() {
        if idx < start || idx >= end {
            continue;
        }
        if idx == state.effect_idx {
            buf.push_str(&format!(
                "  {}{}{}> {}{} ({})\n",
                color::ansi_fg_color(0, 0, 255),
                name,
                color::reset_style(),
                color::ansi_fg_color(state.hue, state.saturation, 255),
                color::reset_style(),
                id
            ));
        } else {
            buf.push_str(&format!("    {name} ({id})\n"));
        }
    }
    buf.push('\n');

    buf.push_str("Parameters (tab to tune, arrows to adjust):\n");
    let bar_width = 30;
    let sliders = [("HUE", state.hue), ("SAT", state.saturation), ("BRIGHT", state.brightness), ("SPEED", state.speed)];
    for (label, val) in &sliders {
        let filled = (*val as f64 / 255.0 * bar_width as f64).round() as usize;
        let empty = bar_width - filled;
        let hex = if *label == "HUE" {
            format!(" {}", color::hex_from_hsv(*val, state.saturation, 255))
        } else {
            String::new()
        };
        buf.push_str(&format!(
            "  {}: {}{}{:>5}{}\n",
            label,
            color::ansi_bg_color(*val, 200, 255),
            "█".repeat(filled),
            "░".repeat(empty),
            val,
        ));
        buf.push_str(&hex);
        buf.push('\n');
    }
    buf.push_str(&format!("{}\n", color::reset_style()));

    buf.push_str("\nKeyboard Preview:\n");
    buf.push_str(&keyboard_preview::render_preview(
        effect_id,
        state.hue,
        state.saturation,
        state.brightness,
        state.speed,
    ));

    buf.push('\n');
    let mode_str = match state.mode {
        Mode::Browse => "Browse",
        Mode::Tune => "Tune",
    };
    buf.push_str(&format!(
        "Mode: {mode_str}  [Tab] Browse/Tune  [Space] Apply  [S] Save  [Q] Quit\n"
    ));

    buf
}

fn run_tui(state: &mut State) -> Result<()> {
    loop {
        let screen = render(state);

        execute!(
            std::io::stdout(),
            terminal::Clear(terminal::ClearType::All),
            crossterm::cursor::MoveTo(0, 0)
        )?;
        print!("{screen}");
        std::io::stdout().flush()?;

        let event = event::read()
            .map_err(|e| DeviceError::IoFailed(e.to_string()))?;

        if let Event::Key(KeyEvent { code, .. }) = event {
            match code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Tab | KeyCode::Char('\t') => {
                    state.mode = match state.mode {
                        Mode::Browse => Mode::Tune,
                        Mode::Tune => Mode::Browse,
                    };
                }
                KeyCode::Up => {
                    if matches!(state.mode, Mode::Browse) {
                        if state.effect_idx > 0 {
                            state.effect_idx -= 1;
                        }
                    } else {
                        state.hue = state.hue.saturating_add(1);
                    }
                }
                KeyCode::Down => {
                    if matches!(state.mode, Mode::Browse) {
                        if state.effect_idx < ALL_EFFECTS.len() - 1 {
                            state.effect_idx += 1;
                        }
                    } else {
                        state.hue = state.hue.saturating_sub(1);
                    }
                }
                KeyCode::Left => {
                    if matches!(state.mode, Mode::Tune) {
                        state.saturation = state.saturation.saturating_sub(5);
                    }
                }
                KeyCode::Right => {
                    if matches!(state.mode, Mode::Tune) {
                        state.saturation = state.saturation.saturating_add(5);
                    }
                }
                KeyCode::Char(' ') => {
                    apply_to_keyboard(state)?;
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    apply_to_keyboard(state)?;
                    save_to_keyboard()?;
                }
                KeyCode::Char('o') | KeyCode::Char('O') => {
                    if matches!(state.mode, Mode::Browse) {
                        state.mode = Mode::Tune;
                    }
                }
                _ => {}
            }
        }
    }

    Ok(())
}

fn apply_to_keyboard(state: &State) -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let proto = protocol.detect_lighting_protocol()
        .ok_or_else(|| DeviceError::Protocol("No lighting protocol detected".into()))?;

    let (_, effect_id) = ALL_EFFECTS[state.effect_idx];
    let mut vals = protocol.read_lighting_values(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    vals.effect_id = effect_id;
    vals.hue = state.hue;
    vals.saturation = state.saturation;
    vals.brightness = state.brightness;
    vals.speed = state.speed;

    protocol.write_lighting_values(&proto, &vals)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let readback = protocol.read_lighting_values(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    if readback.effect_id != effect_id {
        return Err(DeviceError::Protocol(format!(
            "Firmware rejected effect ID {} ({}). Current effect remains: {} ({}).",
            effect_id, crate::commands::led::effect_name(effect_id),
            readback.effect_id, crate::commands::led::effect_name(readback.effect_id)
        )));
    }

    println!("Applied to keyboard");
    Ok(())
}

fn save_to_keyboard() -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let proto = protocol.detect_lighting_protocol()
        .ok_or_else(|| DeviceError::Protocol("No lighting protocol detected".into()))?;

    protocol.save_lighting(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    Ok(())
}
