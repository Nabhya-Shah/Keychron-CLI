use crate::ui::color;

const KBD_WIDTH: usize = 10;
const KBD_HEIGHT: usize = 4;

static LAYOUT: [[Option<&'static str>; KBD_WIDTH]; KBD_HEIGHT] = [
    [Some("1"),  Some("2"),  Some("3"),  Some("4"),  Some("5"),  Some("6"),  Some("7"),  Some("8"),  Some("9"),  Some("0")],
    [Some("Q"),  Some("W"),  Some("E"),  Some("R"),  Some("T"),  Some("Y"),  Some("U"),  Some("I"),  Some("O"),  Some("P")],
    [Some("A"),  Some("S"),  Some("D"),  Some("F"),  Some("G"),  Some("H"),  Some("J"),  Some("K"),  Some("L"),  None],
    [Some("Z"),  Some("X"),  Some("C"),  Some("V"),  Some("B"),  Some("N"),  Some("M"),  None,       None,       None],
];

pub fn render_preview(
    effect_id: u16,
    hue: u8,
    saturation: u8,
    brightness: u8,
    _speed: u8,
) -> String {
    let effect = effect_name(effect_id);
    let hex = color::hex_from_hsv(hue, saturation, brightness);

    let mut output = String::new();

    output.push_str(&format!(
        "  Effect: {} (ID {})  Color: {}  Hue:{}  Sat:{}  Bright:{}\n",
        effect, effect_id, hex, hue, saturation, brightness
    ));
    output.push_str("  ┌────────────────────────────────────────┐\n");

    for row in &LAYOUT {
        let mut line = String::from("  │");
        for cell in row.iter() {
            if let Some(key) = cell {
                if effect_id == 4 {
                    let col_idx = row.iter().position(|c| c.as_deref() == Some(*key)).unwrap_or(0);
                    let col_hue = col_idx as u8 * 15;
                    let cell_str = format!(
                        "{}{}{}",
                        color::ansi_fg_color(col_hue, saturation, brightness),
                        key,
                        color::reset_style()
                    );
                    line.push_str(&cell_str);
                    line.push(' ');
                } else {
                    let cell_str = format!(
                        "{}{}{}",
                        color::ansi_fg_color(hue, saturation, brightness),
                        key,
                        color::reset_style()
                    );
                    line.push_str(&cell_str);
                    line.push(' ');
                }
            } else {
                line.push_str("  ");
            }
        }
        line.push('│');
        output.push_str(&line);
        output.push('\n');
    }

    output.push_str("  └────────────────────────────────────────┘\n");
    output
}

fn effect_name(id: u16) -> &'static str {
    match id {
        0 => "None",
        1 => "SOLID_COLOR",
        2 => "BREATHING",
        3 => "BAND_SPIRAL_VAL",
        4 => "CYCLE_ALL",
        5 => "CYCLE_LEFT_RIGHT",
        6 => "CYCLE_UP_DOWN",
        7 => "RAINBOW_MOVING_CHEVRON",
        8 => "CYCLE_OUT_IN",
        9 => "CYCLE_OUT_IN_DUAL",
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
