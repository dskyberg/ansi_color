//! Light weight terminal color and attribute manipulation library.
//! There are 16 named colors supported, which equate to the standard 8 colors for 3bit/4bit terminals.
//! If your terminal supports 24bit color, you can use RGB colors as well.  Either
//! as hex strings (e.g. `#FF0000` for red), or RGB values (e.g. `rgb(255, 0, 0)` for red).
//!
//! Note:  printing text is optional.  If you have large blocks of text to print using the same settings,
//! then start with `ColorString::default()`, rather than `ColorString::new("")`.
//!
//! While most modern terminals support 24bit color, this library does not discover your terminal's capabilities.  So, you need to decide
//! if you should use `Color4` or `Color24` for your target terminal.
//!
//! # Examples
//!
//! ```
//! use ansi_color::prelude::*;
//!
//! let red = Color::Red;
//! let blue = Color::RGB(RGB::new(0, 0, 255));
//! let green = Color::from(RGB::try_from("#00FF00").unwrap());
//! let yellow = Color::from(RGB::try_from("rgb(255, 255, 0)").unwrap());
//!
//! let color_string1 = ColorString::new("hello")
//!     .fg(blue)
//!     .bg(red)
//!     .reset(true);
//!
//! let color_string2 = ColorString::new("world")
//!     .fg(yellow)
//!     .bg(green)
//!     .reset(true)
//!     .newline(true);
//!
//! print!(
//!     "{} {}",
//!     color_string1.build::<Color24>(),
//!     color_string2.build::<Color4>()
//! );
//! println!("Done!");
//!
//! // Print multiple lines with the same color settings
//! let cs3 = ColorString::default().with_fg(red).with_bg(blue);
//! println!("{}",cs3.build());
//! println!("This");
//! println!("Is");
//! println!("Multiline{}", reset()); // Don't forget to reset the terminal!
//! println!("Done!");
//! ```

pub mod attribute;
pub mod color;
pub mod color_24;
pub mod color_4;
pub mod color_string;
pub mod color_type;
pub mod prelude;
pub mod rgb;

const ESC: &str = "\x1b[";

/// Reset the terminal color and attributes.
pub fn reset() -> String {
    format!("{ESC}0m")
}

#[cfg(test)]
mod tests {
    use super::prelude::*;

    #[test]
    fn test_example() {
        let red = Color::Red;
        let blue = Color::RGB(RGB::new(0, 0, 255));
        let green = Color::from(RGB::try_from("#00FF00").unwrap());
        let yellow = Color::from(RGB::try_from("rgb(255, 255, 0)").unwrap());

        let color_string1: ColorString = ColorString::new()
            .text("hello")
            .fg(blue)
            .bg(red)
            .reset(true);

        let color_string2: ColorString = ColorString::new()
            .use_4bit()
            .text("world")
            .fg(yellow)
            .bg(green)
            .reset(true)
            .newline(true);

        print!("{color_string1} {color_string2}");
        println!("Done!");
        println!();

        let cs3: ColorString = ColorString::new().fg(red).bg(blue);
        println!("{cs3}");
        println!("This");
        println!("Is");
        println!("Multiline{}", reset());
        println!("Done!");
    }
}
