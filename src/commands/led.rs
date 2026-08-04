use crate::device::{KeyboardHandle, DeviceError, Result};

pub fn get() -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let proto = protocol.detect_lighting_protocol()
        .ok_or_else(|| DeviceError::Protocol("No lighting protocol detected".into()))?;
    let vals = protocol.read_lighting_values(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;
    println!("Lighting protocol: {proto:?}");
    println!("Effect: {} ({})", vals.effect_id, effect_name(vals.effect_id));
    println!("Brightness: {}", vals.brightness);
    println!("Speed: {}", vals.speed);
    println!("Hue: {}", vals.hue);
    println!("Saturation: {}", vals.saturation);
    Ok(())
}

pub fn list() -> Result<()> {
    println!("Available effects (23 total, IDs 0-22):");
    println!();
    for id in 0..=22u16 {
        println!("  {:>2}: {}", id, effect_name(id));
    }
    Ok(())
}

pub fn set(
    effect: String,
    brightness: Option<u8>,
    speed: Option<u8>,
    hue: Option<u8>,
    saturation: Option<u8>,
) -> Result<()> {
    if let Some(p) = find_preset(&effect) {
        let b = brightness.unwrap_or(p.brightness);
        let s = speed.unwrap_or(p.speed);
        let h = hue.unwrap_or(p.hue);
        let sat = saturation.unwrap_or(p.saturation);
        println!("Applying preset: {} ({})", p.name, p.description);
        return set(p.effect.to_string(), Some(b), Some(s), Some(h), Some(sat));
    }

    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let proto = protocol.detect_lighting_protocol()
        .ok_or_else(|| DeviceError::Protocol("No lighting protocol detected".into()))?;

    let effect_id = if let Some(id) = effect.parse::<u16>().ok() {
        id
    } else {
        parse_effect_name(&effect)
            .ok_or_else(|| DeviceError::Protocol(format!("Unknown effect: '{effect}'. Use `keychron led list` to see available effects.")))?
    };

    let mut vals = protocol.read_lighting_values(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    vals.effect_id = effect_id;
    if let Some(b) = brightness {
        vals.brightness = b;
    }
    if let Some(s) = speed {
        vals.speed = s;
    }
    if let Some(h) = hue {
        vals.hue = h;
    }
    if let Some(sat) = saturation {
        vals.saturation = sat;
    }

    protocol.write_lighting_values(&proto, &vals)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    let readback = protocol.read_lighting_values(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;

    if readback.effect_id != effect_id {
        return Err(DeviceError::Protocol(format!(
            "Firmware rejected effect ID {} ({}). Current effect remains: {} ({}).\n\
             Effect ID {} may not be supported by the current firmware.",
            effect_id, effect_name(effect_id),
            readback.effect_id, effect_name(readback.effect_id),
            effect_id
        )));
    }

    println!("LED set to: {} ({})", effect_id, effect_name(effect_id));
    Ok(())
}

pub fn save() -> Result<()> {
    let handle = KeyboardHandle::open()?;
    let protocol = &handle.protocol;
    let proto = protocol.detect_lighting_protocol()
        .ok_or_else(|| DeviceError::Protocol("No lighting protocol detected".into()))?;

    protocol.save_lighting(&proto)
        .map_err(|e| DeviceError::Protocol(e.to_string()))?;
    println!("Lighting settings saved to EEPROM");
    Ok(())
}

pub fn preset(name: String) -> Result<()> {
    let preset = find_preset(&name)
        .ok_or_else(|| DeviceError::Protocol(format!("Unknown preset: {name}. Available: {}", available_presets().join(", "))))?;
    println!("Applying preset: {} ({})", preset.name, preset.description);
    set(
        preset.effect.to_string(),
        Some(preset.brightness),
        Some(preset.speed),
        Some(preset.hue),
        Some(preset.saturation),
    )
}

struct Preset {
    name: &'static str,
    description: &'static str,
    effect: &'static str,
    brightness: u8,
    speed: u8,
    hue: u8,
    saturation: u8,
}

fn available_presets() -> Vec<&'static str> {
    BUILTIN_PRESETS.iter().map(|p| p.name).collect()
}

fn find_preset(name: &str) -> Option<&'static Preset> {
    BUILTIN_PRESETS.iter().find(|p| p.name == name)
}

const BUILTIN_PRESETS: &[Preset] = &[
    Preset {
        name: "sunset",
        description: "Warm orange breathing",
        effect: "breathing",
        brightness: 220,
        speed: 100,
        hue: 21,
        saturation: 255,
    },
    Preset {
        name: "ocean",
        description: "Deep blue slow pulse",
        effect: "breathing",
        brightness: 180,
        speed: 80,
        hue: 170,
        saturation: 255,
    },
    Preset {
        name: "matrix",
        description: "Typing heatmap (cyan)",
        effect: "typing_heatmap",
        brightness: 200,
        speed: 100,
        hue: 120,
        saturation: 255,
    },
    Preset {
        name: "rainbow",
        description: "Full rainbow cycle",
        effect: "cycle_all",
        brightness: 255,
        speed: 120,
        hue: 0,
        saturation: 0,
    },
    Preset {
        name: "minimal",
        description: "Dim static white",
        effect: "solid_color",
        brightness: 60,
        speed: 0,
        hue: 0,
        saturation: 0,
    },
];

fn effect_name(id: u16) -> &'static str {
    match id {
        0  => "None",
        1  => "SOLID_COLOR",
        2  => "BREATHING",
        3  => "BAND_SPIRAL_VAL",
        4  => "CYCLE_ALL",
        5  => "CYCLE_LEFT_RIGHT",
        6  => "CYCLE_UP_DOWN",
        7  => "RAINBOW_MOVING_CHEVRON",
        8  => "CYCLE_OUT_IN",
        9  => "CYCLE_OUT_IN_DUAL",
        10 => "CYCLE_PINWHEEL",
        11 => "CYCLE_SPIRAL",
        12 => "DUAL_BEACON",
        13 => "RAINBOW_BEACON",
        14 => "JELLYBEAN_RAINDROPS",
        15 => "PIXEL_RAIN",
        16 => "TYPING_HEATMAP",
        17 => "DIGITAL_RAIN",
        18 => "REACTIVE_SIMPLE",
        19 => "REACTIVE_MULTIWIDE",
        20 => "REACTIVE_MULTINEXUS",
        21 => "SPLASH",
        22 => "SOLID_SPLASH",
        _ => "Unknown",
    }
}

fn parse_effect_name(name: &str) -> Option<u16> {
    let lower = name.to_lowercase();
    let lower_underscore = lower.replace(' ', "_");
    let map = [
        ("none", 0u16),
        ("solid_color", 1),
        ("breathing", 2),
        ("band_spiral_val", 3),
        ("cycle_all", 4),
        ("cycle_left_right", 5),
        ("cycle_up_down", 6),
        ("rainbow_moving_chevron", 7),
        ("cycle_out_in", 8),
        ("cycle_out_in_dual", 9),
        ("cycle_pinwheel", 10),
        ("cycle_spiral", 11),
        ("dual_beacon", 12),
        ("rainbow_beacon", 13),
        ("jellybean_raindrops", 14),
        ("pixel_rain", 15),
        ("typing_heatmap", 16),
        ("digital_rain", 17),
        ("reactive_simple", 18),
        ("reactive_multiwide", 19),
        ("reactive_multinexus", 20),
        ("splash", 21),
        ("solid_splash", 22),
    ];
    for (k, v) in map {
        if lower == k || lower_underscore == k {
            return Some(v);
        }
    }
    find_preset(name).and_then(|p| parse_effect_name(p.effect))
}
