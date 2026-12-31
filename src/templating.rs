#![allow(unused)]
use std::fmt::Display;

/// This Templating module provides the method `render` which allows
/// for rendering a colorful string which can then be used by, say,
/// shell-scripts to colorize its output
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

use crate::{Color, Contrast, Error, Layer, Prefix, ToAnsiEscSuffix};


/// Abstraction produced by [`parse_elements`] and later used for rendering colorful text.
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
        tag.map(Element::Tag),
        text.map(Element::Text),
    ))
    .parse_next(input)
}

/// Core function that parses a string into a list of [`Element`]
/// nodes which are later used for rendering a colorful string.
pub fn parse_elements<'i>(input: &mut &'i str) -> ModalResult<Vec<Element<'i>>> {
    repeat(0.., element).parse_next(input)
}
/// Renders a string based on a very simple template language.
///
/// Examples
///
/// ```
/// use couleur_rs::render_with_prefix;
/// render_with_prefix(
///     "{color:#239063}Hello{contrast@harmonic}{color:#239063} World",
///     None,
/// );
/// render_with_prefix("{color:#FB6B1D}Hello{contrast@web}{color:#FB6B1D} World", None);
/// render_with_prefix("{color:#E83B3B}Hello {contrast@web}{bg:#E83B3B}World", None);
/// render_with_prefix(
///     "{color:#E83B3B}Hello {contrast@high_bit}{bg:#E83B3B}World",
///     None,
/// );
/// render_with_prefix("{color:#E83B3B}Hello {contrast@read}{bg:#E83B3B}World", None);
/// ```
pub fn render_with_prefix<T: Display>(text: T, prefix: Option<Prefix>) -> crate::Result<String> {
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

/// Like [`render_with_prefix`] but uses globally defined prefix instead.
///
/// Examples
///
/// ```
/// use couleur_rs::render;
/// render("{color:#F04F78}Hello{contrast@harmonic}{color:#F04F78} World");
/// render("{color:#C32454}Hello{contrast@web}{color:#C32454} World");
/// render("{color:#4D9BE6}Hello {contrast@web}{bg:#4D9BE6}World");
/// render("{color:#4D9BE6}Hello {contrast@high_bit}{bg:#4D9BE6}World");
/// render("{color:#4D9BE6}Hello {contrast@read}{bg:#4D9BE6}World");
/// ```
pub fn render<T: Display>(text: T) -> crate::Result<String> {
    let text = text.to_string();
    Ok(render_with_prefix(text, Some(crate::get_runtime_prefix()))?)
}
