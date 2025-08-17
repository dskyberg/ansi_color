//! Module for RGB color representation and conversion.
#[derive(Clone, PartialEq, Eq)]
pub enum RgbError {
    InvalidHexColor,
    InvalidRgbFormat(String),
    InvalidConversion(std::num::ParseIntError),
}

impl std::fmt::Display for RgbError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::InvalidHexColor => write!(f, "Invalid hex color"),
            Self::InvalidRgbFormat(e) => write!(f, "Invalid RGB format: {e}"),
            Self::InvalidConversion(e) => write!(f, "Invalid conversion: {e}"),
        }
    }
}

impl std::fmt::Debug for RgbError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{ file: {}, line: {} }}", file!(), line!()) // programmer-facing output
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RGB(pub u8, pub u8, pub u8);

impl RGB {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b)
    }
}

/// Convert a string to an RGB instance.
/// The string can be formatted in one of the following ways:
/// - `rgb(r, g, b)`
/// - `#rrggbb` - The `#` is optional
impl TryFrom<&str> for RGB {
    type Error = RgbError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value.to_ascii_lowercase();
        if value.starts_with("rgb(") {
            if !value.ends_with(')') {
                return Err(RgbError::InvalidRgbFormat(String::from(
                    "Missing closing parenthesis",
                )));
            }
            let parts: Vec<&str> = value[4..value.len() - 1].split(',').collect();
            if parts.len() != 3 {
                return Err(RgbError::InvalidRgbFormat(String::from(
                    "Invalid number of components",
                )));
            }
            let r = parts[0]
                .trim()
                .parse()
                .map_err(RgbError::InvalidConversion)?;
            let g = parts[1]
                .trim()
                .parse()
                .map_err(RgbError::InvalidConversion)?;
            let b = parts[2]
                .trim()
                .parse()
                .map_err(RgbError::InvalidConversion)?;
            Ok(Self::new(r, g, b))
        } else {
            let value = value.trim_start_matches('#');
            if value.len() != 6 {
                return Err(RgbError::InvalidHexColor);
            }
            let r = u8::from_str_radix(&value[0..2], 16).map_err(RgbError::InvalidConversion)?;
            let g = u8::from_str_radix(&value[2..4], 16).map_err(RgbError::InvalidConversion)?;
            let b = u8::from_str_radix(&value[4..6], 16).map_err(RgbError::InvalidConversion)?;
            Ok(Self::new(r, g, b))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_rgb_str() {
        assert_eq!(RGB::try_from("rgb(0,0,128)"), Ok(RGB::new(0, 0, 128)));
    }

    #[test]
    fn test_rgb_str_missing_close_parenthesis() {
        assert_eq!(
            RGB::try_from("rgb(0,0,128"),
            Err(RgbError::InvalidRgbFormat(String::from(
                "Missing closing parenthesis"
            )))
        );
    }

    #[test]
    fn test_rgb_str_too_few_values() {
        assert_eq!(
            RGB::try_from("rgb(0,0)"),
            Err(RgbError::InvalidRgbFormat(String::from(
                "Invalid number of components"
            )))
        );
    }

    #[test]
    fn test_valid_hex_color() {
        assert_eq!(RGB::try_from("#123456"), Ok(RGB(0x12, 0x34, 0x56)));
    }

    #[test]
    fn test_valid_hex_color_without_prefix() {
        assert_eq!(RGB::try_from("123456"), Ok(RGB(0x12, 0x34, 0x56)));
    }
    #[test]
    fn test_invalid_hex_color() {
        assert_eq!(RGB::try_from("#1234567"), Err(RgbError::InvalidHexColor));
    }

    #[test]
    fn test_invalid_hex_color_length() {
        assert_eq!(RGB::try_from("#12345"), Err(RgbError::InvalidHexColor));
    }
}
