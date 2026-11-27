use std::{fmt::Display, str::FromStr, sync::LazyLock};

use chumsky::{
    Parser,
    extra,
    prelude::*,
    primitive::{just, one_of},
    text,
};

use crate::{AnsiRenderable, Color, Error, Layer, Prefix, Reset, Result, ToAnsiEscSuffix};

#[derive(Debug, PartialEq)]
pub enum Segment {
    Text(String),
    Ident(String),
}
fn parser() -> impl Parser<String, Vec<Segment>, extra::Err<Rich, char>> {
    // 1. Parse an identifier surrounded by `{` and `}`
    // `.padded()` allows optional whitespace inside braces like `{ user_id }`
    let ident = text::ident().padded().delimited_by(just('{'), just('}')).map(Segment::Ident);

    // 2. Parse regular text (one or more characters that aren't `{` or `}`)
    // `.to_slice()` borrows directly from the input `&str` without allocating
    let text = none_of("{}").repeated().at_least(1).to_slice().map(Segment::Text);

    // 3. Combine both parsers and repeat until the end of the input
    ident.or(text).repeated().collect().then_ignore(end())
}
pub fn parse<T: Display>(input: T) -> Result<Vec<Segment>> {
    let input = input.to_string();
    match parser().parse(input).into_result() {
        Ok(segments) => Ok(segments),
        Err(errs) => Err(Error::RuntimeError(format!("{errs:#?}"))),
    }
}
pub fn render<T: Display>(input: T) -> Result<String> {
    Ok(input.to_string())
}

#[test]
fn test_parse() -> Result<()> {
    let result = parse("{reset}")?;
    assert_eq!(result, "reset");
    // assert_eq!(result, ["reset"].into_iter().map(|s| s.to_string()).collect::<Vec<String>>());
    Ok(())
}
