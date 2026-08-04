use crate::ui::color;

pub struct Slider {
    pub label: &'static str,
    pub value: u8,
    pub min: u8,
    pub max: u8,
    pub active: bool,
}

impl Slider {
    pub fn new(label: &'static str, value: u8, min: u8, max: u8) -> Self {
        Self {
            label,
            value,
            min,
            max,
            active: false,
        }
    }

    pub fn render(&self, width: usize) -> String {
        let range = (self.max as f64 - self.min as f64).max(1.0);
        let ratio = (self.value as f64 - self.min as f64) / range;
        let filled = (ratio * (width as f64)).round() as usize;
        let empty = width.saturating_sub(filled);

        let prefix = if self.active {
            format!(">> {}: ", self.label)
        } else {
            format!("   {}: ", self.label)
        };

        let bar_char = if self.active { '█' } else { '▓' };

        let bar_content = format!(
            "{}{}{}",
            color::ansi_bg_color(self.value, 200, 255),
            bar_char.to_string().repeat(filled),
            color::reset_style()
        );
        let _ = empty;

        format!("{}{:>5}  {}", prefix, self.value, bar_content)
    }

    pub fn increment(&mut self, amount: i8) {
        let new_val = self.value as i16 + amount as i16;
        self.value = new_val.clamp(self.min as i16, self.max as i16) as u8;
    }
}

pub fn render_sliders(
    hue: u8,
    saturation: u8,
    brightness: u8,
    speed: u8,
    active_idx: usize,
    width: usize,
) -> String {
    let mut sliders = [
        Slider::new("HUE", hue, 0, 255),
        Slider::new("SAT", saturation, 0, 255),
        Slider::new("BRIGHT", brightness, 0, 255),
        Slider::new("SPEED", speed, 0, 255),
    ];

    sliders[active_idx].active = true;

    let bar_width = width.saturating_sub(30).max(10);
    sliders
        .iter()
        .map(|s| s.render(bar_width))
        .collect::<Vec<_>>()
        .join("\n")
}
