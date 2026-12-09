#![allow(unused)]
use std::fmt::Display;

use winnow::{
    Parser,
    Result,
    ascii::{alphanumeric0, hex_digit1},
    combinator::{alt, cut_err, delimited, opt, preceded, repeat, terminated},
    error::{ContextError, ParserError, StrContext, StrContextValue},
    prelude::*,
    stream::{AsChar, Stream},
    token::{any, one_of, rest, take, take_till, take_until},
};

use crate::Contrast;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Element<'i> {
    Reset,
    Text(&'i str),
    Tag(&'i str),
    Color((u8, u8, u8)),
    BackgroundColor((u8, u8, u8)),
    Contrast(Contrast),
}

/// Parses two hex digits into a single `u8` channel (0..=255).
fn hex_byte<'i>(input: &mut &'i str) -> ModalResult<u8> {
    take(2usize).verify_map(|hex: &str| u8::from_str_radix(hex, 16).ok()).parse_next(input)
}

/// Parses `{color:#RRGGBB}` into an RGB tuple.
fn color<'i>(input: &mut &'i str) -> ModalResult<(u8, u8, u8)> {
    delimited('{', preceded("color:#", (hex_byte, hex_byte, hex_byte)), '}').parse_next(input)
}
fn fg_color<'i>(input: &mut &'i str) -> ModalResult<(u8, u8, u8)> {
    delimited('{', preceded("fg:#", (hex_byte, hex_byte, hex_byte)), '}').parse_next(input)
}
fn bg_color<'i>(input: &mut &'i str) -> ModalResult<(u8, u8, u8)> {
    delimited('{', preceded("bg:#", (hex_byte, hex_byte, hex_byte)), '}').parse_next(input)
}

/// Parses a `{tag}` block with no nested subtags.
fn reset<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    delimited('{', "reset", '}').parse_next(input)
}
/// Parses a `{tag}` block with no nested subtags.
fn tag<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    delimited('{', take_till(1.., |c: char| c == '{' || c == '}'), '}').parse_next(input)
}

/// Parses non-empty plain text up to the next `{` (or end of input).
fn text<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    alt((take_until(1.., '{'), rest.verify(|s: &str| !s.is_empty()))).parse_next(input)
}

/// Parses `{contrast@<mode>}` into a `Contrast` variant.
fn contrast<'i>(input: &mut &'i str) -> ModalResult<Contrast> {
    let mode = alt((
        "web".value(Contrast::Web),
        "read".value(Contrast::Read),
        "high_bit".value(Contrast::HighBit),
        "highbit".value(Contrast::HighBit),
        "harmonic".value(Contrast::Harmonic),
    ));
    delimited('{', preceded("contrast@", mode), '}').parse_next(input)
}
fn element<'i>(input: &mut &'i str) -> ModalResult<Element<'i>> {
    // Check `color` before `tag` because both start with `{`.
    alt((
        reset.value(Element::Reset),
        color.map(Element::Color),
        fg_color.map(Element::Color),
        contrast.map(Element::Contrast),
        bg_color.map(Element::BackgroundColor),
        tag.map(Element::Tag),
        text.map(Element::Text),
    ))
    .parse_next(input)
}

pub fn parse_elements<'i>(input: &mut &'i str) -> ModalResult<Vec<Element<'i>>> {
    repeat(0.., element).parse_next(input)
}

pub fn render<T: Display>(text: T) -> crate::Result<String> {
    Ok(String::new())
}

/////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
/////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[test]
pub fn test_color() -> std::result::Result<(), String> {
    let mut sample = "Hi {user}, {color:#FFCC00} alert in {room}!";
    let parsed = parse_elements.parse(&mut sample).map_err(|e| e.to_string())?;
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
pub fn test_tag() -> std::result::Result<(), String> {
    let mut sample = "Hello {user_name}, welcome to {app}!";
    let parsed = parse_elements.parse(&mut sample).map_err(|e| e.to_string())?;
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
pub fn test_fg_color() -> std::result::Result<(), String> {
    let mut sample = "Hi {user}, {fg:#FFCC00} alert in {room}!";
    let parsed = parse_elements.parse(&mut sample).map_err(|e| e.to_string())?;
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
pub fn test_bg_color() -> std::result::Result<(), String> {
    let mut sample = "Hi {user}, {bg:#FFCC00} alert in {room}!";
    let parsed = parse_elements.parse(&mut sample).map_err(|e| e.to_string())?;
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
pub fn test_contrast() -> std::result::Result<(), String> {
    let mut sample =
        "{contrast@web} Hi {user}, {contrast@high_bit} and {contrast@harmonic} in {room}!";
    let parsed: Vec<Element> = parse_elements.parse(&mut sample).map_err(|e| e.to_string())?;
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
pub fn test_reset() -> std::result::Result<(), String> {
    let mut sample =
        "{contrast@read} Hi {user}, {contrast@highbit} and {contrast@harmonic} in {room}!{reset}";
    let parsed: Vec<Element> = parse_elements.parse(&mut sample).map_err(|e| e.to_string())?;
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
