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
console::Color::TrueColor(r,g,b) => Color::new(r,g,b),
console::Color::Color256(value) => {
                let (r,g,b) = convert_ansi256_to_rgb_triple(value);
console::Color::Color::new(r,g,b)
            },
console::Color::Black => {

},
console::Color::Red => {

},
console::Color::Green => {

},
console::Color::Yellow => {

},
console::Color::Blue => {

},
console::Color::Magenta => {

},
console::Color::Cyan => {

},
console::Color::White => {

},
        }
    }
}
// console.Color::Black => (0,0,0) // 0
// console.Color::Red => (128,0,0) // 1
// console.Color::Green => (0,128,0) // 2
// console.Color::Yellow => (128,128,0) // 3
// console.Color::Blue => (0,0,128) // 4
// console.Color::Magenta => (128,0,128) // 5
// console.Color::Cyan => (0,128,128) // 6
// console.Color::White => (192,192,192) // 7

// console.Color::Bright black => (128,128,128) // 8
// console.Color::Bright red => (255,0,0) // 9
// console.Color::Bright green => (0,255,0) // 10
// console.Color::Bright yellow => (255,255,0) // 11
// console.Color::Bright blue => (0,0,255) // 12
// console.Color::Bright magenta => (255,0,255) // 13
// console.Color::Bright cyan => (0,255,255) // 14
// console.Color::Bright white => (255,255,255) // 15
