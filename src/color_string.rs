//! Support instrumenting strings, and building for output.
//! As little copying of the target string as possible is done until the actual build.
use crate::attribute::Attribute;
use crate::color::Color;
use crate::color_4::Color4;
use crate::color_24::Color24;
use crate::color_type::ColorType;
use crate::reset;

#[derive(Debug, Clone)]
pub struct ColorString<'a> {
    attr: Option<Vec<Attribute>>,
    fg: Option<Color>,
    bg: Option<Color>,
    reset: bool,
    newline: bool,
    text: Option<&'a str>,
    use24: bool,
}

impl<'a> ColorString<'a> {
    pub fn new() -> Self {
        Self {
            attr: None,
            fg: None,
            bg: None,
            reset: false,
            newline: false,
            text: None,
            use24: true,
        }
    }

    /// build with attributes
    pub fn attrs(mut self, attrs: Vec<Attribute>) -> Self {
        self.attr = Some(attrs);
        self
    }
    /// Add attributes to a `ColorString`
    pub fn add_attrs(&mut self, attrs: Vec<Attribute>) {
        self.attr = Some(attrs);
    }

    /// Build with foreground color
    pub fn fg(mut self, fg: Color) -> Self {
        self.fg = Some(fg);
        self
    }

    /// Add foreground color to a `ColorString`
    pub fn add_fg(&mut self, fg: Color) {
        self.fg = Some(fg);
    }

    /// Build with background color
    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = Some(bg);
        self
    }

    /// Add background color to a `ColorString`
    pub fn add_bg(&mut self, bg: Color) {
        self.bg = Some(bg);
    }

    /// Build with reset
    pub fn reset(mut self, reset: bool) -> Self {
        self.reset = reset;
        self
    }

    /// Add reset to a `ColorString`
    pub fn add_reset(&mut self, reset: bool) {
        self.reset = reset;
    }

    /// Build with newline
    pub fn newline(mut self, newline: bool) -> Self {
        self.newline = newline;
        self
    }

    /// Add newline to a `ColorString`
    pub fn add_newline(&mut self, newline: bool) {
        self.newline = newline;
    }

    /// Build with text
    pub fn text(mut self, text: &'a str) -> Self {
        self.text = Some(text);
        self
    }

    pub fn add_text(&mut self, text: &'a str) {
        self.text = Some(text);
    }
    pub fn use_4bit(mut self) -> Self {
        self.use24 = false;
        self
    }
    pub fn add_4bit(&mut self) {
        self.use24 = false;
    }
}

impl std::fmt::Display for ColorString<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Typical builder pattern to convert the ColorString into a printable string with appropriate escape valued.
        let mut result = String::new();
        if let Some(c) = self.fg {
            if self.use24 {
                result.push_str(&Color24::fg(c));
            } else {
                result.push_str(&Color4::fg(c));
            }
        }
        if let Some(c) = self.bg {
            if self.use24 {
                result.push_str(&Color24::bg(c));
            } else {
                result.push_str(&Color4::bg(c));
            }
        }

        if let Some(attrs) = &self.attr {
            for a in attrs {
                result.push_str(&a.to_string());
            }
        }

        if let Some(text) = self.text {
            result.push_str(text)
        }
        if self.reset {
            result.push_str(&reset());
        }
        if self.newline {
            result.push('\n');
        }
        write!(f, "{result}")
    }
}
impl<'a> Default for ColorString<'a> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_4_bit_with_fg_bg_attr() {
        let color_string: ColorString = ColorString::new()
            .use_4bit()
            .text("Hello")
            .fg(Color::DarkBlue)
            .bg(Color::Silver)
            .attrs(vec![Attribute::Bold])
            .reset(true);
        println!("using 4 bit color");
        assert_eq!(
            format!("{color_string}"),
            "\x1b[34m\x1b[47m\x1b[1mHello\x1b[0m"
        );
    }

    #[test]
    fn build_24_bit_with_fg_bg_attr() {
        let color_string: ColorString = ColorString::new()
            .text("Hello")
            .fg(Color::DarkBlue)
            .bg(Color::Silver)
            .attrs(vec![Attribute::Bold]);
        assert_eq!(
            format!("{color_string}"),
            "\x1b[38;2;0;0;128m\x1b[48;2;192;192;192m\x1b[1mHello"
        );
    }
}
