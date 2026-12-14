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
