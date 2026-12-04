#![allow(unused)]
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
    stream::Stream,
    token::{any, literal, none_of, take, take_while},
};
pub fn parse_tag_reset(input: &mut str) -> Result<Node> {
    let actual = literal(format!("reset")).parse_next(input);
    Ok(actual)
}
pub fn node(input: &mut str) -> Result<Node> {
    //let start = input.checkpoint();
    alt((
        // {reset}
        parse_tag_reset,
    ))
}
pub fn parse_nodes(input: &mut str) -> Result<Vec<Node>> {
    repeat(0.., delimited("{", node, "}").parse_next(input)).parse_next(input)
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
