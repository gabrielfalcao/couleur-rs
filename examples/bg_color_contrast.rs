use couleur_rs::{AnsiRenderable, Color, Contrast, Layer, RenderableColor};
fn main() {
    let color = "#ED8099".parse::<Color>().unwrap();
    let bg = RenderableColor::new(color).with_contrast(Contrast::Harmonic).with_layer(Layer::BG);
    let fg = RenderableColor::new("#4D65B4".parse::<Color>().unwrap()).with_layer(Layer::FG);
    println!(
        "{bg}{fg}color contrast\x1b[0m",
        bg = bg.render(),
        fg = fg.render(),
   )
}
