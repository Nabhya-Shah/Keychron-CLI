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
    println!("Available effects (K10 Pro stock firmware supports 0-22):");
    println!();
    println!("Stock-supported effects:");
    for id in 0..=22u16 {
        println!("  {:>2}: {}", id, effect_name(id));
    }
    println!();
    println!("Requires SRGBmods firmware (flash before using):");
    for (id, name) in SRGBMODS_ONLY_EFFECTS {
        println!("  {:>2}: {}", id, name);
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
        parse_effect_name(&effect).or_else(|| {
            check_srgbmods_effect(&effect).map(|(id, _)| id)
        }).ok_or_else(|| DeviceError::Protocol(format!(
            "Unknown effect: '{effect}'. Use `keychron led list` to see available effects."
        )))?
    };

    if effect_id > 22 {
        let srgb_name = check_srgbmods_effect(&effect)
            .map(|(_, n)| n.to_string())
            .unwrap_or_else(|| effect_name(effect_id).to_string());
        return Err(DeviceError::Protocol(format!(
            "Effect '{srgb_name}' (ID {effect_id}) is not supported by stock firmware.\n\
             It requires SRGBmods modified firmware.\n\
             Flash from: https://github.com/SRGBmods/QMK-Binaries/tree/main/QMK%2BVIA-Firmware/0.14.29-keychron\n\
             After flashing, the keyboard will enumerate as PID 0x02A0."
        )));
    }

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
             Restart the keyboard and try again. If this persists, the firmware may need updating.",
            effect_id, effect_name(effect_id),
            readback.effect_id, effect_name(readback.effect_id)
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
        description: "Cyan breathing (typing heatmap simulation)",
        effect: "breathing",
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

const SRGBMODS_ONLY_EFFECTS: &[(u16, &str)] = &[
    (23, "Flower Blooming"),
    (24, "Raindrops"),
    (25, "Jellybean Raindrops"),
    (26, "Hue Breathing"),
    (27, "Hue Pendulum"),
    (28, "Hue Wave"),
    (29, "Pixel Fractal"),
    (30, "Pixel Flow"),
    (31, "Pixel Rain"),
    (32, "Typing Heatmap"),
    (33, "Digital Rain"),
    (34, "Splash"),
    (35, "Multisplash"),
    (36, "Solid Splash"),
    (37, "Solid Multisplash"),
    (38, "Solid Reactive Simple"),
    (39, "Solid Reactive"),
    (40, "Solid Reactive Wide"),
    (41, "Solid Reactive Multiwide"),
    (42, "Solid Reactive Cross"),
    (43, "Solid Reactive Multicross"),
    (44, "Solid Reactive Nexus"),
    (45, "Solid Reactive Multinexus"),
    (46, "Starlight"),
    (47, "Starlight Smooth"),
    (48, "Starlight Dual Hue"),
    (49, "Starlight Dual Sat"),
    (50, "Riverflow"),
];

fn effect_name(id: u16) -> &'static str {
    match id {
        0 => "Off",
        1 => "Solid Color",
        2 => "Alphas Mods",
        3 => "Gradient Up Down",
        4 => "Gradient Left Right",
        5 => "Breathing",
        6 => "Band Sat",
        7 => "Band Val",
        8 => "Band Pinwheel Sat",
        9 => "Band Pinwheel Val",
        10 => "Band Spiral Sat",
        11 => "Band Spiral Val",
        12 => "Cycle All",
        13 => "Cycle Left Right",
        14 => "Cycle Up Down",
        15 => "Cycle Out In",
        16 => "Cycle Out In Dual",
        17 => "Rainbow Moving Chevron",
        18 => "Cycle Pinwheel",
        19 => "Cycle Spiral",
        20 => "Dual Beacon",
        21 => "Rainbow Beacon",
        22 => "Rainbow Pinwheels",
        23 => "Flower Blooming",
        24 => "Raindrops",
        25 => "Jellybean Raindrops",
        26 => "Hue Breathing",
        27 => "Hue Pendulum",
        28 => "Hue Wave",
        29 => "Pixel Fractal",
        30 => "Pixel Flow",
        31 => "Pixel Rain",
        32 => "Typing Heatmap",
        33 => "Digital Rain",
        34 => "Splash",
        35 => "Multisplash",
        36 => "Solid Splash",
        37 => "Solid Multisplash",
        38 => "Solid Reactive Simple",
        39 => "Solid Reactive",
        40 => "Solid Reactive Wide",
        41 => "Solid Reactive Multiwide",
        42 => "Solid Reactive Cross",
        43 => "Solid Reactive Multicross",
        44 => "Solid Reactive Nexus",
        45 => "Solid Reactive Multinexus",
        46 => "Starlight",
        47 => "Starlight Smooth",
        48 => "Starlight Dual Hue",
        49 => "Starlight Dual Sat",
        50 => "Riverflow",
        _ => "Unknown",
    }
}

fn parse_effect_name(name: &str) -> Option<u16> {
    let lower = name.to_lowercase();
    let lower_underscore = lower.replace(' ', "_");
    let map = [
        ("off", 0u16),
        ("solid_color", 1),
        ("alphas_mods", 2),
        ("gradient_up_down", 3),
        ("gradient_left_right", 4),
        ("breathing", 5),
        ("band_sat", 6),
        ("band_val", 7),
        ("band_pinwheel_sat", 8),
        ("band_pinwheel_val", 9),
        ("band_spiral_sat", 10),
        ("band_spiral_val", 11),
        ("cycle_all", 12),
        ("cycle_left_right", 13),
        ("cycle_up_down", 14),
        ("cycle_out_in", 15),
        ("cycle_out_in_dual", 16),
        ("rainbow_moving_chevron", 17),
        ("cycle_pinwheel", 18),
        ("cycle_spiral", 19),
        ("dual_beacon", 20),
        ("rainbow_beacon", 21),
        ("rainbow_pinwheels", 22),
    ];
    for (k, v) in map {
        if lower == k || lower_underscore == k {
            return Some(v);
        }
    }
    find_preset(name).and_then(|p| parse_effect_name(p.effect))
}

fn check_srgbmods_effect(name: &str) -> Option<(u16, &'static str)> {
    let lower = name.to_lowercase();
    let lower_underscore = lower.replace(' ', "_");
    for (id, n) in SRGBMODS_ONLY_EFFECTS {
        let n_lower = n.to_lowercase();
        let n_lower_us = n_lower.replace(' ', "_");
        if lower == n_lower || lower_underscore == n_lower_us {
            return Some((*id, n));
        }
    }
    None
}
