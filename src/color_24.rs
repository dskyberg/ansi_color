//! Module for handling 24 bit color (RGB) ANSI escape codes.
//! Use this for most terminals.
use crate::{ESC, color::Color, color_type::ColorType, rgb::RGB};

fn color_to_rgb(color: Color) -> RGB {
    match color {
        Color::Black => RGB(0, 0, 0),
        Color::DarkRed => RGB(128, 0, 0),
        Color::DarkGreen => RGB(0, 128, 0),
        Color::Olive => RGB(128, 128, 0),
        Color::DarkBlue => RGB(0, 0, 128),
        Color::Magenta => RGB(128, 0, 128),
        Color::Teal => RGB(0, 128, 128),
        Color::Silver => RGB(192, 192, 192),
        Color::Gray => RGB(128, 128, 128),
        Color::Red => RGB(255, 0, 0),
        Color::Green => RGB(0, 255, 0),
        Color::Yellow => RGB(255, 255, 0),
        Color::Blue => RGB(0, 0, 255),
        Color::Pink => RGB(255, 0, 255),
        Color::Aqua => RGB(0, 255, 255),
        Color::White => RGB(255, 255, 255),
        Color::RGB(rgb) => rgb,
        _ => RGB(0, 0, 0),
    }
}

pub struct Color24;
impl ColorType for Color24 {
    fn fg(color: Color) -> String {
        let rgb = color_to_rgb(color);
        format!("{ESC}38;2;{};{};{}m", rgb.0, rgb.1, rgb.2)
    }

    fn bg(color: Color) -> String {
        let rgb = color_to_rgb(color);
        format!("{ESC}48;2;{};{};{}m", rgb.0, rgb.1, rgb.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reset;

    #[test]
    fn fg_green() {
        assert_eq!(
            format!("{}hello{}", Color24::fg(Color::Green), reset()),
            "\x1b[38;2;0;255;0mhello\x1b[0m"
        );
    }
    #[test]
    fn fg_rgb() {
        let rgb = RGB(178, 92, 39);
        let c = Color::RGB(rgb);
        assert_eq!(
            format!("{}hello{}", Color24::fg(c), reset()),
            "\x1b[38;2;178;92;39mhello\x1b[0m"
        );
    }
    #[test]
    fn bg_green() {
        assert_eq!(
            format!("{}hello{}", Color24::bg(Color::Green), reset()),
            "\x1b[48;2;0;255;0mhello\x1b[0m"
        );
    }
    #[test]
    fn bg_rgb() {
        let rgb = RGB(178, 92, 39);
        let c = Color::RGB(rgb);
        assert_eq!(
            format!("{}hello{}", Color24::bg(c), reset()),
            "\x1b[48;2;178;92;39mhello\x1b[0m"
        );
    }
}
