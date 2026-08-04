use crossterm::terminal;

pub struct ScreenLayout {
    pub width: u16,
    pub height: u16,
}

impl ScreenLayout {
    pub fn current() -> Self {
        let (w, h) = terminal::size().unwrap_or((80, 24));
        Self {
            width: w,
            height: h,
        }
    }

    pub fn panel_width(&self) -> u16 {
        let half = self.width / 2;
        half.saturating_sub(2)
    }

    pub fn preview_x(&self) -> u16 {
        self.width / 2 + 1
    }

    pub fn available_list_height(&self) -> u16 {
        self.height.saturating_sub(8)
    }
}

pub const ALL_EFFECTS: &[(&str, u16)] = &[
    ("None", 0),
    ("SOLID_COLOR", 1),
    ("BREATHING", 2),
    ("BAND_SPIRAL_VAL", 3),
    ("CYCLE_ALL", 4),
    ("CYCLE_LEFT_RIGHT", 5),
    ("CYCLE_UP_DOWN", 6),
    ("RAINBOW_MOVING_CHEVRON", 7),
    ("CYCLE_OUT_IN", 8),
    ("CYCLE_OUT_IN_DUAL", 9),
    ("CYCLE_PINWHEEL", 10),
    ("CYCLE_SPIRAL", 11),
    ("DUAL_BEACON", 12),
    ("RAINBOW_BEACON", 13),
    ("JELLYBEAN_RAINDROPS", 14),
    ("PIXEL_RAIN", 15),
    ("TYPING_HEATMAP", 16),
    ("DIGITAL_RAIN", 17),
    ("REACTIVE_SIMPLE", 18),
    ("REACTIVE_MULTIWIDE", 19),
    ("REACTIVE_MULTINEXUS", 20),
    ("SPLASH", 21),
    ("SOLID_SPLASH", 22),
];

pub const PRESETS: &[(&str, &str)] = &[
    ("sunset", "Warm orange breathing"),
    ("ocean", "Deep blue slow pulse"),
    ("matrix", "Typing heatmap (cyan)"),
    ("rainbow", "Full rainbow cycle"),
    ("minimal", "Dim static white"),
];
