use std::str::FromStr;

use regex::Regex;

use crate::{Color, Layer, Node, Prefix, Reset, Contrast};

pub fn tag_to_nodes(tag: &str) -> Vec<Node> {
    let regex_layered_color =
        Regex::new(r"^(?<layer>fg|bg|color):(?<color>#[a-fA-F0-9]{6})$").unwrap();
    let contrasted_regex_layered_color =
        Regex::new(r"^(?<layer>fg|bg|color):(?<color>#[a-fA-F0-9]{6})@(?<contrast>harmonic|none|read|high_bit|web)$").unwrap();
    if tag == "reset" {
        vec![Node::Reset(Reset::default())]
    } else if let Some(caps) = regex_layered_color.captures(tag) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        vec![Node::Layer(layer), Node::Color(color)]
    } else if let Some(caps) = contrasted_regex_layered_color.captures(tag) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let contrast_name = caps.name("contrast").expect("contrast name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        let contrast = contrast_name.parse::<Contrast>().expect("contrast");
        vec![Node::Layer(layer), Node::Color(color), Node::Contrast(contrast)]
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
    #[test]
    fn tag_to_nodes_color_fg_contrast_harmonic() -> Result<()> {
        let result = tag_to_nodes("fg:#91DB69@harmonic");
        assert_eq!(
            result,
            vec![
                Node::Layer(Layer::FG),
                Node::Color(Color::from_triple(
                    Value::from(145),
                    Value::from(219),
                    Value::from(105)
                )),
                Node::Contrast(Contrast::Harmonic),
            ]
        );
        Ok(())
    }
}
