use crate::Color;

#[cfg(feature = "anstyle")]
impl Into<anstyle::RgbColor> {
    fn into(self) -> anstyle::RgbColor {
        let [red, green, blue] = self.to_triple();
        anstyle::RgbColor(red.into_u8(), green.into_u8(), blue.into_u8());
    }
}

#[cfg(feature = "anstyle")]
impl From<anstyle::RgbColor> {
    fn from(a: anstyle::RgbColor) -> Color {
        Color(a.0, a.1, a.2)
    }
}

#[cfg(feature = "console")]
impl Into<console::Color> {
    fn into(self) -> console::Color {
        let [red, green, blue] = self.to_triple();
        console::Color::TrueColor(red.into_u8(), green.into_u8(), blue.into_u8());
    }
}

#[cfg(feature = "console")]
impl From<console::Color> {
    fn from(a: console::Color) -> Color {
        match a {
            console::Color::TrueColor(r, g, b) => Color::new(r, g, b),
            console::Color::Color256(value) => {
                let (r, g, b) = convert_ansi256_to_rgb_triple(value);
                console::Color::Color::new(r, g, b)
            }
            console::Color::Black => Color::new(0, 0, 0),
            console::Color::Red => Color::new(128, 0, 0),
            console::Color::Green => Color::new(0, 128, 0),
            console::Color::Yellow => Color::new(128, 128, 0),
            console::Color::Blue => Color::new(0, 0, 128),
            console::Color::Magenta => Color::new(128, 0, 128),
            console::Color::Cyan => Color::new(0, 128, 128),
            console::Color::White => Color::new(192, 192, 192),
        }
    }
}
