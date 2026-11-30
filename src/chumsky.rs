//! This is a parser for JSON.
//! Run it with the following command:
//! cargo run --example json -- examples/sample.json
use std::{collections::HashMap, env, fs};

use chumsky::prelude::*;
use create::{Color, Layer, Prefix, Reset};
#[derive(Clone, Debug)]
pub enum Json {
    Reset,
    Layer(Layer),
    Color(Color),
    Prefix(Prefix),
    Reset(Reset),
    Text(Text),
}

fn parser<'a>() -> impl Parser<'a, &'a str, Json, extra::Err<Rich<'a, char>>> {
    recursive(|value| {
        choice((
            //
            just("{reset}").to(Token::Reset),
            //
        ))
        .padded()
    })
}

fn main() {
    let src = "{reset}foobar";
    let (rendered, errs) = parser().parse(src.trim()).into_output_errors();
    println!("{json:#?}");
    errs.into_iter().for_each(|e| {
        Report::build(ReportKind::Error, ((), e.span().into_range()))
            .with_config(ariadne::Config::new().with_index_type(ariadne::IndexType::Byte))
            .with_message(e.to_string())
            .with_label(
                Label::new(((), e.span().into_range()))
                    .with_message(e.reason().to_string())
                    .with_color(Color::Red),
            )
            .finish()
            .print(Source::from(&src))
            .unwrap()
    });
}
