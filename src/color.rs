//! Named colors, with support for RGB values.
use crate::rgb::RGB;

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]

pub enum Color {
    /// <table><tr><td style="background-color: #000000; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    #[default]
    Black = 0x00,

    /// <table><tr><td style="background-color: #000080; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    DarkBlue = 0x01,

    /// <table><tr><td style="background-color: #008000; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    DarkGreen = 0x02,

    /// <table><tr><td style="background-color: #008080; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Teal = 0x03,

    /// <table><tr><td style="background-color: #800000; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    DarkRed = 0x04,

    /// <table><tr><td style="background-color: #800080; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Magenta = 0x05,

    /// <table><tr><td style="background-color: #808000; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Olive = 0x06,

    /// <table><tr><td style="background-color: #C0C0C0; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Silver = 0x07,

    /// <table><tr><td style="background-color: #808080; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Gray = 0x08,

    /// <table><tr><td style="background-color: #0000FF; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Blue = 0x09,

    /// <table><tr><td style="background-color: #00FF00; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Green = 0x0A,

    /// <table><tr><td style="background-color: #00FFFF; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Aqua = 0x0B,

    /// <table><tr><td style="background-color: #FF0000; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Red = 0x0C,

    /// <table><tr><td style="background-color: #FF00FF; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Pink = 0x0D,

    /// <table><tr><td style="background-color: #FFFF00; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    Yellow = 0x0E,

    /// <table><tr><td style="background-color: #FFFFFF; width: 20px; height: 20px; border: 1px solid #000;"></td></tr></table>
    White = 0x0F,

    /// a marker for transparent color
    Transparent = 0x10,
    RGB(RGB),
}

impl From<&str> for Color {
    fn from(s: &str) -> Self {
        if let Ok(rgb) = RGB::try_from(s) {
            Self::from(rgb)
        } else {
            match s.to_lowercase().as_str() {
                "black" => Color::Black,
                "darkblue" => Color::DarkRed,
                "darkgreen" => Color::DarkGreen,
                "teal" => Color::Teal,
                "darkred" => Color::DarkRed,
                "magenta" => Color::Magenta,
                "olive" => Color::Olive,
                "silver" => Color::Silver,
                "gray" => Color::Gray,
                "blue" => Color::Blue,
                "green" => Color::Green,
                "aqua" => Color::Aqua,
                "red" => Color::Red,
                "pink" => Color::Pink,
                "yellow" => Color::Yellow,
                "white" => Color::White,
                _ => Color::Transparent,
            }
        }
    }
}

impl From<(u8, u8, u8)> for Color {
    fn from(rgb: (u8, u8, u8)) -> Self {
        Self::from(RGB::new(rgb.0, rgb.1, rgb.2))
    }
}

impl From<RGB> for Color {
    fn from(rgb: RGB) -> Self {
        match rgb {
            RGB(0, 0, 0) => Color::Black,
            RGB(128, 0, 0) => Color::DarkRed,
            RGB(0, 128, 0) => Color::DarkGreen,
            RGB(128, 128, 0) => Color::Olive,
            RGB(0, 0, 128) => Color::DarkBlue,
            RGB(128, 0, 128) => Color::Magenta,
            RGB(0, 128, 128) => Color::Teal,
            RGB(192, 192, 192) => Color::Silver,
            RGB(128, 128, 128) => Color::Gray,
            RGB(255, 0, 0) => Color::Red,
            RGB(0, 255, 0) => Color::Green,
            RGB(255, 255, 0) => Color::Yellow,
            RGB(0, 0, 255) => Color::Blue,
            RGB(255, 0, 255) => Color::Pink,
            RGB(0, 255, 255) => Color::Aqua,
            RGB(255, 255, 255) => Color::White,
            _ => Color::RGB(rgb),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_string_red() {
        let color = Color::from("red");
        assert_eq!(color, Color::Red);
    }

    #[test]
    fn from_u8_tuple_red() {
        let color = Color::from((255, 0, 0));
        assert_eq!(color, Color::Red);
    }

    #[test]
    fn from_rgb_red() {
        let color = Color::from(RGB::new(255, 0, 0));
        assert_eq!(color, Color::Red);
    }

    #[test]
    fn from_rgb_string_red() {
        let color = Color::from("rgb(255, 0, 0)");
        assert_eq!(color, Color::Red);
    }
}
