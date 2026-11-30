use std::str::FromStr;

use regex::Regex;

use crate::{Color, Layer, Node, Prefix, Reset};

pub fn tag_to_nodes(tag: &str) -> Vec<Node> {
    let regex_layered_color =
        Regex::new(r"^(?<layer>fg|bg|color):(?<color>#[a-fA-F0-9]{6})$").unwrap();
    if tag == "reset" {
        vec![Node::Reset(Reset::default())]
    } else if let Some(caps) = regex_layered_color.captures(tag) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        vec![Node::Layer(layer), Node::Color(color)]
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
        let regex_layered_color = Regex::new(r"(?<layer>fg|bg|color):(?<color>#[a-fA-F0-9]{6})")?;
        let caps = regex_layered_color.captures("fg:#91DB69").expect("regex parse");
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        assert_eq!(layer_name, "fg");
        assert_eq!(color_name, "#91DB69");
        Ok(())
    }
    #[test]
    fn tag_to_nodes_color_fg() -> Result<()> {
        let result = tag_to_nodes("fg:#91DB69");
        assert_eq!(
            result,
            vec![
                Node::Layer(Layer::FG),
                Node::Color(Color::from_triple(
                    Value::from(145),
                    Value::from(219),
                    Value::from(105)
                ))
            ]
        );
        Ok(())
    }
}
