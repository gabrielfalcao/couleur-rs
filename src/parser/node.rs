use crate::{Color, Layer, Prefix, Reset};

pub fn tag_to_nodes(tag: &str) -> Vec<Node> {
    if tag == "reset" { vec![Node::Reset] } else { Vec::new() }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    Reset,
    Color(Color),
    Layer(Layer),
    Prefix(Prefix),
    Text(String),
}
