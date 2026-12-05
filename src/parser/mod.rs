#![allow(unused)]
use std::{collections::HashMap, str};

use crate::{Color, Contrast, Error, Layer, Prefix, Reset, Value};
#[doc(hidden)] pub mod node;
#[doc(inline)] pub use node::Node;
#[doc(hidden)] pub mod converter;
#[doc(inline)] pub use converter::tag_to_nodes;

#[doc(hidden)] pub mod renderable;
#[doc(inline)] pub use renderable::Renderable;
use winnow::{
    Result,
    ascii::float,
    combinator::{
        alt,
        cut_err,
        delimited,
        dispatch,
        empty,
        fail,
        opt,
        peek,
        preceded,
        repeat,
        separated,
        separated_pair,
        terminated,
    },
    error::{AddContext, ParserError, StrContext},
    prelude::*,
    stream::{Partial, Stream},
    token::{any, literal, none_of, rest, take, take_while},
};
fn reset<'i, E: ParserError<Stream<'i>>>(input: &mut Stream<'i>) -> ModalResult<&'i str, E> {
    "reset".parse_next(input)
}

fn node<'i, E: ParserError<Stream<'i>> + AddContext<Stream<'i>, StrContext>>(
    input: &mut Stream<'i>,
) -> ModalResult<Node, E> {
    // `alt` combines the each value parser. It returns the result of the first
    // successful parser, or an error
    alt((
        reset.value(Node::Reset(Reset::default())),
        // text.map(Node::Text),
    ))
    .parse_next(input)
}

pub fn parse_nodes<'i, T: Stream<'i>, E: ParserError<T> + AddContext<Stream<'i>, StrContext>>(
    input: &mut T,
) -> ModalResult<Node, E> {
    delimited("{", node, "}").parse_next(input)
}

#[cfg(test)]
mod tests {
    use winnow::Result;

    use super::*;

    #[test]
    fn parse_reset() -> Result<()> {
        let mut input = format!("{{reset}}");
        let result = parse_nodes(&mut input)?;
        assert_eq!(result, vec![Node::Reset(Reset::default())]);
        Ok(())
    }

    // #[test]
    // fn parse_color_fg() -> Result<()> {
    //     let result = parse_nodes("{fg:#91DB69}")?;
    //     assert_eq!(
    //         result,
    //         vec![
    //             Node::Layer(Layer::FG),
    //             Node::Color(Color::from_triple(
    //                 Value::from(145),
    //                 Value::from(219),
    //                 Value::from(105)
    //             ))
    //         ]
    //     );
    //     Ok(())
    // }
    // #[test]
    // fn parse_color_with_contrast_web() -> Result<()> {
    //     let result = parse_nodes("{fg:#91DB69@web}")?;
    //     assert_eq!(
    //         result,
    //         vec![
    //             Node::Layer(Layer::FG),
    //             Node::Color(Color::from_triple(
    //                 Value::from(145),
    //                 Value::from(219),
    //                 Value::from(105)
    //             )),
    //             Node::Contrast(Contrast::Web),
    //         ]
    //     );
    //     Ok(())
    // }
    // #[test]
    // fn parse_color_with_contrast_web_and_bg() -> Result<()> {
    //     let result = parse_nodes("{bg:#484A77}{fg:#323353@web}")?;
    //     assert_eq!(
    //         result,
    //         vec![
    //             Node::Layer(Layer::BG),
    //             Node::Color(Color::from_triple(Value(72.0), Value(74.0), Value(119.0))),
    //             Node::Layer(Layer::FG),
    //             Node::Color(Color::from_triple(Value(50.0), Value(51.0), Value(83.0))),
    //             Node::Contrast(Contrast::Web),
    //         ]
    //     );
    //     Ok(())
    // }
}
