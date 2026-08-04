use crossterm::style::Color;

pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> (u8, u8, u8) {
    if s == 0 {
        return (v, v, v);
    }

    let h = h as f64 / 255.0 * 6.0;
    let s = s as f64 / 255.0;
    let v = v as f64 / 255.0;

    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    let (r, g, b) = match i as u8 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        5 => (v, p, q),
        _ => unreachable!(),
    };

    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

pub fn ansi_fg_color(h: u8, s: u8, v: u8) -> String {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    format!("\x1b[38;2;{r};{g};{b}m")
}

pub fn ansi_bg_color(h: u8, s: u8, v: u8) -> String {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    format!("\x1b[48;2;{r};{g};{b}m")
}

pub fn reset_style() -> &'static str {
    "\x1b[0m"
}

pub fn color_to_crossterm(h: u8, s: u8, v: u8) -> Color {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    Color::Rgb { r, g, b }
}

pub fn hue_to_rgb(h: u8) -> (u8, u8, u8) {
    hsv_to_rgb(h, 255, 255)
}

pub fn hex_from_hsv(h: u8, s: u8, v: u8) -> String {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    format!("#{r:02X}{g:02X}{b:02X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_at_hue_0() {
        let (r, g, b) = hsv_to_rgb(0, 255, 255);
        assert_eq!(r, 255);
        assert_eq!(g, 0);
        assert_eq!(b, 0);
    }

    #[test]
    fn green_at_hue_85() {
        let (r, g, b) = hsv_to_rgb(85, 255, 255);
        assert!(g > 200);
        assert!(r < 50);
    }

    #[test]
    fn blue_at_hue_170() {
        let (r, g, b) = hsv_to_rgb(170, 255, 255);
        assert!(b > 200);
        assert!(r < 50);
    }

    #[test]
    fn saturation_zero_is_grayscale() {
        let (r, g, b) = hsv_to_rgb(0, 0, 200);
        assert_eq!(r, g);
        assert_eq!(g, b);
        assert_eq!(r, 200);
    }

    #[test]
    fn hex_output_format() {
        let hex = hex_from_hsv(0, 255, 255);
        assert_eq!(hex, "#FF0000");
    }
}
