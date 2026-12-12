use couleur_rs::{Result, Color, render, Layer};

#[test]
fn test_render_color_and_text() -> Result<()> {
    let color = "#C32454".parse::<Color>()?;
    assert_eq!(color.to_ansi(Layer::BG), "\u{1b}[1;48;2;195;36;84m");
    assert_eq!(render("{bg:#C32454}", None)?, "\u{1b}[1;48;2;195;36;84m");
    Ok(())
}
