use crate::{Color, TERMINAL, convert_ansi256_to_rgb_triple};

#[cfg(feature = "anstyle")]
impl Into<anstyle::RgbColor> for Color {
    fn into(self) -> anstyle::RgbColor {
        let [red, green, blue] = self.to_triple();
        anstyle::RgbColor(red.into_u8(), green.into_u8(), blue.into_u8())
    }
}

#[cfg(feature = "anstyle")]
impl From<anstyle::RgbColor> for Color {
    fn from(a: anstyle::RgbColor) -> Color {
        Color(a.0.into(), a.1.into(), a.2.into())
    }
}

#[cfg(feature = "console")]
impl Into<console::Color> for Color {
    fn into(self) -> console::Color {
        let [red, green, blue] = self.to_triple();
        console::Color::TrueColor(red.into_u8(), green.into_u8(), blue.into_u8())
    }
}

#[cfg(feature = "console")]
impl From<console::Color> for Color {
    fn from(a: console::Color) -> Color {
        match a {
            console::Color::TrueColor(r, g, b) => Color::new(r, g, b).expect("RGB True Color"),
            console::Color::Color256(value) => {
                let (r, g, b) = convert_ansi256_to_rgb_triple(value);
                Color::new(r, g, b).expect("true color")
            }
            console::Color::Black => Color::new(0u8, 0u8, 0u8).unwrap(),
            console::Color::Red => Color::new(128u8, 0u8, 0u8).unwrap(),
            console::Color::Green => Color::new(0u8, 128u8, 0u8).unwrap(),
            console::Color::Yellow => Color::new(128u8, 128u8, 0u8).unwrap(),
            console::Color::Blue => Color::new(0u8, 0u8, 128u8).unwrap(),
            console::Color::Magenta => Color::new(128u8, 0u8, 128u8).unwrap(),
            console::Color::Cyan => Color::new(0u8, 128u8, 128u8).unwrap(),
            console::Color::White => Color::new(192u8, 192u8, 192u8).unwrap(),
        }
    }
}

#[cfg(feature = "yansi")]
impl Into<yansi::Color> for Color {
    fn into(self) -> yansi::Color {
        let [red, green, blue] = self.to_triple();
        yansi::Color::Rgb(red.into_u8(), green.into_u8(), blue.into_u8())
    }
}

#[cfg(feature = "yansi")]
impl From<yansi::Color> for Color {
    fn from(a: yansi::Color) -> Color {
        match a {
            yansi::Color::Rgb(r, g, b) => Color::new(r, g, b).expect("RGB True Color"),
            yansi::Color::Fixed(value) => {
                let (r, g, b) = convert_ansi256_to_rgb_triple(value);
                Color::new(r, g, b).expect("true color")
            }
            yansi::Color::Black => Color::new(0u8, 0u8, 0u8).unwrap(),
            yansi::Color::Red => Color::new(128u8, 0u8, 0u8).unwrap(),
            yansi::Color::Green => Color::new(0u8, 128u8, 0u8).unwrap(),
            yansi::Color::Yellow => Color::new(128u8, 128u8, 0u8).unwrap(),
            yansi::Color::Blue => Color::new(0u8, 0u8, 128u8).unwrap(),
            yansi::Color::Magenta => Color::new(128u8, 0u8, 128u8).unwrap(),
            yansi::Color::Cyan => Color::new(0u8, 128u8, 128u8).unwrap(),
            yansi::Color::White => Color::new(192u8, 192u8, 192u8).unwrap(),
            yansi::Color::BrightBlack => Color::new(128u8, 128u8, 128u8).unwrap(),
            yansi::Color::BrightRed => Color::new(255u8, 0u8, 0u8).unwrap(),
            yansi::Color::BrightGreen => Color::new(0u8, 255u8, 0u8).unwrap(),
            yansi::Color::BrightYellow => Color::new(255u8, 255u8, 0u8).unwrap(),
            yansi::Color::BrightBlue => Color::new(0u8, 0u8, 255u8).unwrap(),
            yansi::Color::BrightMagenta => Color::new(255u8, 0u8, 255u8).unwrap(),
            yansi::Color::BrightCyan => Color::new(0u8, 255u8, 255u8).unwrap(),
            yansi::Color::BrightWhite => Color::new(255u8, 255u8, 255u8).unwrap(),
            yansi::Color::Primary => TERMINAL.foreground,
        }
    }
}

#[cfg(feature = "colored")]
impl From<colored::Color> for Color {
    fn from(a: colored::Color) -> Color {
        match a {
            colored::Color::TrueColor { r, g, b } => Color::new(r, g, b).expect("RGB True Color"),
            colored::Color::AnsiColor(value) => {
                let (r, g, b) = convert_ansi256_to_rgb_triple(value);
                Color::new(r, g, b).expect("true color")
            }
            colored::Color::Black => Color::new(0u8, 0u8, 0u8).unwrap(),
            colored::Color::Red => Color::new(128u8, 0u8, 0u8).unwrap(),
            colored::Color::Green => Color::new(0u8, 128u8, 0u8).unwrap(),
            colored::Color::Yellow => Color::new(128u8, 128u8, 0u8).unwrap(),
            colored::Color::Blue => Color::new(0u8, 0u8, 128u8).unwrap(),
            colored::Color::Magenta => Color::new(128u8, 0u8, 128u8).unwrap(),
            colored::Color::Cyan => Color::new(0u8, 128u8, 128u8).unwrap(),
            colored::Color::White => Color::new(192u8, 192u8, 192u8).unwrap(),
            colored::Color::BrightBlack => Color::new(128u8, 128u8, 128u8).unwrap(),
            colored::Color::BrightRed => Color::new(255u8, 0u8, 0u8).unwrap(),
            colored::Color::BrightGreen => Color::new(0u8, 255u8, 0u8).unwrap(),
            colored::Color::BrightYellow => Color::new(255u8, 255u8, 0u8).unwrap(),
            colored::Color::BrightBlue => Color::new(0u8, 0u8, 255u8).unwrap(),
            colored::Color::BrightMagenta => Color::new(255u8, 0u8, 255u8).unwrap(),
            colored::Color::BrightCyan => Color::new(0u8, 255u8, 255u8).unwrap(),
            colored::Color::BrightWhite => Color::new(255u8, 255u8, 255u8).unwrap(),
        }
    }
}
