use couleur_rs::{AnsiRenderable, Color, Contrast, Layer, RenderableColor, Reset, Prefix};
fn main() {
    let color = "#FFCC00".parse::<Color>().unwrap();
    let renderable = RenderableColor::new(color).with_contrast(Contrast::Web).with_layer(Layer::FG);
    println!(
        "{ansi}color contrast\x1b[0m",
        ansi = renderable.render(),
    )
}
