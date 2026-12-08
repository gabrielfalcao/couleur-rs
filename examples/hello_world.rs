use couleur_rs::{AnsiRenderable, Color, Layer, RenderableColor};
fn main() {
    let hello = RenderableColor::new("#ED8099".parse::<Color>().unwrap()).with_layer(Layer::FG);
    let world = RenderableColor::new("#4D9BE6".parse::<Color>().unwrap()).with_layer(Layer::FG);
    println!("{hello}hello {world}world\x1b[0m", hello = hello.render(), world = world.render(),)
}
