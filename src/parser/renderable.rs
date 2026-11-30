use std::str::FromStr;

use crate::RenderableColor;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Renderable {
    Color(RenderableColor),
    Text(String),
}
