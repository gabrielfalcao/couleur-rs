use couleur_rs::{Contrast, Element, Result, parse_elements};
use winnow::Parser;

#[test]
pub fn test_color() -> Result<()> {
    let mut sample = "Hi {user}, {color:#FFCC00} alert in {room}!";
    let parsed = parse_elements.parse(&mut sample)?;
    assert_eq!(
        parsed,
        [
            Element::Text("Hi "),
            Element::Tag("user"),
            Element::Text(", "),
            Element::Color((255, 204, 0)),
            Element::Text(" alert in "),
            Element::Tag("room"),
            Element::Text("!")
        ]
    );

    Ok(())
}
#[test]
pub fn test_tag() -> Result<()> {
    let mut sample = "Hello {user_name}, welcome to {app}!";
    let parsed = parse_elements.parse(&mut sample)?;
    assert_eq!(
        parsed,
        [
            Element::Text("Hello "),
            Element::Tag("user_name"),
            Element::Text(", welcome to "),
            Element::Tag("app"),
            Element::Text("!")
        ]
    );

    Ok(())
}

#[test]
pub fn test_fg_color() -> Result<()> {
    let mut sample = "Hi {user}, {fg:#FFCC00} alert in {room}!";
    let parsed = parse_elements.parse(&mut sample)?;
    assert_eq!(
        parsed,
        [
            Element::Text("Hi "),
            Element::Tag("user"),
            Element::Text(", "),
            Element::Color((255, 204, 0)),
            Element::Text(" alert in "),
            Element::Tag("room"),
            Element::Text("!")
        ]
    );

    Ok(())
}
#[test]
pub fn test_bg_color() -> Result<()> {
    let mut sample = "Hi {user}, {bg:#FFCC00} alert in {room}!";
    let parsed = parse_elements.parse(&mut sample)?;
    assert_eq!(
        parsed,
        [
            Element::Text("Hi "),
            Element::Tag("user"),
            Element::Text(", "),
            Element::BackgroundColor((255, 204, 0)),
            Element::Text(" alert in "),
            Element::Tag("room"),
            Element::Text("!")
        ]
    );

    Ok(())
}

#[test]
pub fn test_contrast() -> Result<()> {
    let mut sample =
        "{contrast@web} Hi {user}, {contrast@high_bit} and {contrast@harmonic} in {room}!";
    let parsed: Vec<Element> = parse_elements.parse(&mut sample)?;
    assert_eq!(
        parsed,
        [
            Element::Contrast(Contrast::Web),
            Element::Text(" Hi "),
            Element::Tag("user"),
            Element::Text(", "),
            Element::Contrast(Contrast::HighBit),
            Element::Text(" and "),
            Element::Contrast(Contrast::Harmonic),
            Element::Text(" in "),
            Element::Tag("room"),
            Element::Text("!")
        ]
    );

    Ok(())
}
#[test]
pub fn test_reset() -> Result<()> {
    let mut sample =
        "{contrast@read} Hi {user}, {contrast@highbit} and {contrast@harmonic} in {room}!{reset}";
    let parsed: Vec<Element> = parse_elements.parse(&mut sample)?;
    assert_eq!(
        parsed,
        [
            Element::Contrast(Contrast::Read),
            Element::Text(" Hi "),
            Element::Tag("user"),
            Element::Text(", "),
            Element::Contrast(Contrast::HighBit),
            Element::Text(" and "),
            Element::Contrast(Contrast::Harmonic),
            Element::Text(" in "),
            Element::Tag("room"),
            Element::Text("!"),
            Element::Reset,
        ]
    );

    Ok(())
}
