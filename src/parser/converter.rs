use std::str::FromStr;

use regex::Regex;

use crate::{Color, Layer, Prefix, Reset, Node};

pub fn tag_to_nodes(tag: &str) -> Vec<Node> {
    let regex_layered_color =
        Regex::new(r"(?<layer>fg|bg|color):(?<color>#[a-fA-F0-9]{6})").unwrap();
    if tag == "reset" {
        vec![Node::Reset(Reset::default())]
    } else if let Some(caps) = regex_layered_color.captures(tag) {
        let layer = Node::Layer(Layer::from_str(caps.name("layer").map(|m|m.as_str()).expect("layer (color/fg/bg)")).expect("layer (color/fg/bg)"));
        let color = Node::Color(Color::from_str(caps.name("color").map(|m|m.as_str()).expect("parse color hex rgb 6 chars")).expect("parse color hex rgb 6 chars"));
        vec![layer, color]
    } else {
        Vec::new()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn test_layerd_color_regex() -> Result<()> {
        let regex_layered_color =
            Regex::new(r"(?<layer>fg|bg|color):(?<color>#[a-fA-F0-9]{6})")?;
        let caps = regex_layered_color.captures("fg:#91DB69").expect("regex parse");
        Ok(())

    }
}
