use couleur_rs::{Result, render};

#[test]
fn test_render_color_and_text() -> Result<()> {
    let result = render("{bg:#C32454}Hello{fg:#547E64} World{reset}", None)?;

    assert_eq!(result, "\x1b[1;48;2;195;36;84mHello\x1b[1;38;2;84;126;100m World\x1b[0m");
    Ok(())
}


#[test]
fn test_render_bg_and_fg_color_and_text() -> Result<()> {
    let result = render("{bg:#C32454}Hello{fg:#000000} World{reset}", None)?;

    assert_eq!(result, "\x1b[1;48;2;195;36;84mHello\x1b[1;38;2;0;0;0m World\x1b[0m");
    Ok(())
}

#[test]
fn test_render_bg_and_fg_color_contrast_and_text() -> Result<()> {
    let result = render("{bg:#C32454}Hello{contrast@read}{fg:#4D9BE6} World{reset}", None)?;

    assert_eq!(result, "\x1b[1;48;2;195;36;84mHello\x1b[1;38;2;0;0;0m World\x1b[0m");
    Ok(())
}
