use crate::{Color, convert_ansi256_to_rgb_triple};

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
