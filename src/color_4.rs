//! Module for handling 3 bit and 4 bit (8 colors) ANSI escape codes.
//! Use this on terminals that do not support 24-bit color.
use crate::{ESC, color::Color, color_type::ColorType};

pub struct Color4;
impl Color4 {
    fn color_to_bg(color: Color) -> u8 {
        match color {
            Color::Black => 40,
            Color::DarkRed => 41,
            Color::DarkGreen => 42,
            Color::Olive => 43,
            Color::DarkBlue => 44,
            Color::Magenta => 45,
            Color::Teal => 46,
            Color::Silver => 47,
            Color::Gray => 100,
            Color::Red => 101,
            Color::Green => 102,
            Color::Yellow => 103,
            Color::Blue => 104,
            Color::Pink => 105,
            Color::Aqua => 106,
            Color::White => 107,
            _ => 0,
        }
    }

    fn color_to_fg(color: Color) -> u8 {
        match color {
            Color::Black => 30,
            Color::DarkRed => 31,
            Color::DarkGreen => 32,
            Color::Olive => 33,
            Color::DarkBlue => 34,
            Color::Magenta => 35,
            Color::Teal => 36,
            Color::Silver => 37,
            Color::Gray => 90,
            Color::Red => 91,
            Color::Green => 92,
            Color::Yellow => 93,
            Color::Blue => 94,
            Color::Pink => 95,
            Color::Aqua => 96,
            Color::White => 97,
            _ => 0,
        }
    }
}
impl ColorType for Color4 {
    fn fg(color: Color) -> String {
        format!("{ESC}{}m", Self::color_to_fg(color))
    }

    fn bg(color: Color) -> String {
        format!("{ESC}{}m", Self::color_to_bg(color))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reset;
    use crate::rgb::RGB;

    #[test]
    fn fg_from_rgb_red() {
        assert_eq!(
            format!("{}hello{}", Color4::fg(Color::RGB(RGB(255, 0, 0))), reset()),
            "\x1b[0mhello\x1b[0m"
        );
    }
    #[test]
    fn fg_green() {
        assert_eq!(
            format!("{}hello{}", Color4::fg(Color::Green), reset()),
            "\x1b[92mhello\x1b[0m"
        );
    }

    #[test]
    fn bg_green() {
        assert_eq!(
            format!("{}hello{}", Color4::bg(Color::Green), reset()),
            "\x1b[102mhello\x1b[0m"
        );
    }

    #[test]
    fn show_colors() {
        println!(
            "{} 0 {} 1 {} 2 {} 3 {} 4 {} 5 {} 6 {} 7 {}",
            Color4::bg(Color::Black),
            Color4::bg(Color::DarkRed),
            Color4::bg(Color::DarkGreen),
            Color4::bg(Color::Olive),
            Color4::bg(Color::DarkBlue),
            Color4::bg(Color::Magenta),
            Color4::bg(Color::Teal),
            Color4::bg(Color::Silver),
            reset()
        );
        println!(
            "{} 0 {} 1 {} 2 {} 3 {} 4 {} 5 {} 6 {} 7 {}",
            Color4::bg(Color::Gray),
            Color4::bg(Color::Red),
            Color4::bg(Color::Green),
            Color4::bg(Color::Yellow),
            Color4::bg(Color::Blue),
            Color4::bg(Color::Pink),
            Color4::bg(Color::Aqua),
            Color4::bg(Color::White),
            reset()
        );
    }
}
