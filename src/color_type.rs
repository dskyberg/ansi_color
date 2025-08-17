use crate::color::Color;
/// We can convert the Color to the 16 color or 24bit color value by implementing ColorType for Color16 and color24
pub trait ColorType {
    fn fg(color: Color) -> String;
    fn bg(color: Color) -> String;
}
