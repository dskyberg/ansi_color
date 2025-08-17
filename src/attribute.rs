//! Ansi escape attributes
use crate::ESC;
use std::fmt::Display;

/// ANSI escape codes for bold, underline, etc.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Attribute {
    None,
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Inverse,
}

impl Display for Attribute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Attribute::None => write!(f, ""),
            Attribute::Bold => write!(f, "{}", bold()),
            Attribute::Italic => write!(f, "{}", italic()),
            Attribute::Underline => write!(f, "{}", underline()),
            Attribute::Strikethrough => write!(f, "{}", strikethrough()),
            Attribute::Inverse => write!(f, "{}", inverse()),
        }
    }
}

impl From<&str> for Attribute {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "bold" => Attribute::Bold,
            "italic" => Attribute::Italic,
            "underline" => Attribute::Underline,
            "strikethrough" => Attribute::Strikethrough,
            "inverse" => Attribute::Inverse,
            _ => Attribute::None,
        }
    }
}

/// Returns the ANSI escape code for bold text.
pub fn bold() -> String {
    format!("{ESC}1m")
}

/// Returns the ANSI escape code for italic text.
pub fn italic() -> String {
    format!("{ESC}3m")
}

/// Returns the ANSI escape code for underline text.
pub fn underline() -> String {
    format!("{ESC}4m")
}

/// Returns the ANSI escape code for strikethrough text.
pub fn strikethrough() -> String {
    format!("{ESC}9m")
}

/// Returns the ANSI escape code for inverse text.
pub fn inverse() -> String {
    format!("{ESC}7m")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attr_bold() {
        assert_eq!(bold(), "\x1b[1m");
        assert_eq!(Attribute::Bold.to_string(), bold());
    }
}
