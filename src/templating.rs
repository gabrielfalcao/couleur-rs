#![allow(unused)]
use std::fmt::Display;

use winnow::{
    Parser,
    Result,
    ascii::{alphanumeric0, hex_digit1},
    combinator::{alt, cut_err, delimited, opt, preceded, repeat, terminated},
    error::{AddContext, ContextError, ErrMode, ParserError, StrContext, StrContextValue},
    prelude::*,
    stream::{AsChar, Stream},
    token::{any, one_of, rest, take, take_till, take_until},
};

use crate::{Color, Contrast, Error, Layer, Prefix, Terminal, ToAnsiEscSuffix};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

fn term_fg_color<'i>(input: &mut &'i str) -> ModalResult<Color> {
    let result = delimited('{', preceded("fg:", alt(("term_fg", "term_bg"))), '}').parse_next(input)?;
    match result {
        "term_fg" => Ok(Terminal::foreground_color().map_err(|e| ParserError::from_input(input))?),
        "term_bg" => Ok(Terminal::background_color().map_err(|e| ParserError::from_input(input))?),
        other => Err(ParserError::from_input(input)),
    }
}

fn term_bg_color<'i>(input: &mut &'i str) -> ModalResult<Color> {
    let result = delimited('{', preceded("bg:", alt(("term_fg", "term_bg"))), '}').parse_next(input)?;
    match result {
        "term_fg" => Ok(Terminal::foreground_color().map_err(|e| ParserError::from_input(input))?),
        "term_bg" => Ok(Terminal::background_color().map_err(|e| ParserError::from_input(input))?),
        other => Err(ParserError::from_input(input)),
    }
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
        "none".value(Contrast::None),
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
        term_fg_color.value(Element::Color(Terminal::foreground_color().unwrap().to_u8_triple())),
        term_bg_color.value(Element::Color(Terminal::foreground_color().unwrap().to_u8_triple())),
        tag.map(Element::Tag),
        text.map(Element::Text),
    ))
    .parse_next(input)
}

pub fn parse_elements<'i>(input: &mut &'i str) -> ModalResult<Vec<Element<'i>>> {
    repeat(0.., element).parse_next(input)
}

pub fn render<T: Display>(text: T, prefix: Option<Prefix>) -> crate::Result<String> {
    let prefix = prefix.unwrap_or_default();
    let mut parts = Vec::<String>::new();
    let mut orig = text.to_string();
    let mut input = &mut orig.as_str();
    let mut elements =
        parse_elements(&mut input).map_err(|e| Error::TemplateParseError(e.to_string()))?;
    let mut index = 0;
    let mut current_contrast: Option<Contrast> = None;
    while index < elements.len() {
        parts.push(match elements[index] {
            Element::Reset => {
                format!("{prefix}0m")
            }
            Element::Text(text) => text.to_string(),
            Element::Color(fg) => {
                let layer = Layer::FG.to_ansi_esc_suffix();
                let color = Color::from(fg);
                let color = if let Some(contrast) = current_contrast {
                    current_contrast = None;
                    contrast.apply(color, Layer::BG)
                } else {
                    color
                };

                let color = color.to_ansi_esc_suffix();
                format!("{prefix}{layer}{color}")
            }
            Element::BackgroundColor(bg) => {
                let layer = Layer::BG.to_ansi_esc_suffix();
                let color = Color::from(bg);
                let color = if let Some(contrast) = current_contrast {
                    current_contrast = None;
                    contrast.apply(color, Layer::BG)
                } else {
                    color
                };
                let color = color.to_ansi_esc_suffix();
                format!("{prefix}{layer}{color}")
            }
            Element::Contrast(contrast) => {
                current_contrast = Some(contrast);
                String::new()
            }
            Element::Tag(tag) => {
                return Err(Error::TemplateParseError(format!("invalid syntax {tag}")));
            }
        });
        index += 1;
    }
    Ok(parts.join(""))
}
