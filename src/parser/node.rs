use std::str::FromStr;

use regex::Regex;

use crate::{Color, Layer, Prefix, Reset, Contrast};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    Reset(Reset),
    Contrast(Contrast),
    Color(Color),
    Layer(Layer),
    Prefix(Prefix),
    Text(String),
}
