use std::str::FromStr;

use regex::Regex;

use crate::{Color, Contrast, Error, Layer, Node, Prefix, Reset, Result};

pub fn tag_to_nodes(tag: &str) -> Result<Vec<Node>> {
    let nodes = parse_reset_nodes(tag)
        .or_else(|_| parse_color_fg_nodes(tag))
        .or_else(|_| parse_color_bg_nodes(tag))
        .or_else(|_| parse_color_fg_contrasted_nodes(tag))
        .or_else(|_| parse_color_bg_contrasted_nodes(tag))
        .or_else(|_| parse_text_nodes(tag))?;
    Ok(nodes)
}

pub fn parse_reset_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_reset = Regex::new(r"^[{]reset[}]$").unwrap();
    if let Some(caps) = regex_reset.captures(&tag.to_lowercase()) {
        Ok(vec![Node::Reset(Reset::default())])
    } else {
        Err(Error::ParseError(format!("cannot parse bg color from {:#?}", tag)))
    }
}
pub fn parse_color_fg_contrasted_nodes(tag: &str) -> Result<Vec<Node>> {
    let contrasted_regex_layered_color =
        Regex::new(r"^[{](?<layer>fg|color):(?<color>#[a-fA-F0-9]{6})@(?<contrast>harmonic|none|read|high_bit|web)[}]$").unwrap();
    if let Some(caps) = contrasted_regex_layered_color.captures(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let contrast_name = caps.name("contrast").expect("contrast name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        let contrast = contrast_name.parse::<Contrast>().expect("contrast");
        Ok(vec![Node::Layer(layer), Node::Color(color), Node::Contrast(contrast)])
    } else {
        Err(Error::ParseError(format!("cannot parse layered and contrasted color from {:#?}", tag)))
    }
}
pub fn parse_color_fg_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_layered_color =
        Regex::new(r"^[{](?<layer>fg|color):(?<color>#[a-fA-F0-9]{6})[}]$").unwrap();
    if let Some(caps) = regex_layered_color.captures(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        Ok(vec![Node::Layer(layer), Node::Color(color)])
    } else {
        Err(Error::ParseError(format!("cannot parse layered color from {:#?}", tag)))
    }
}
pub fn parse_color_bg_contrasted_nodes(tag: &str) -> Result<Vec<Node>> {
    let contrasted_regex_layered_color =
        Regex::new(r"^[{](?<layer>bg):(?<color>#[a-fA-F0-9]{6})@(?<contrast>harmonic|none|read|high_bit|web)[}]$").unwrap();
    if let Some(caps) = contrasted_regex_layered_color.captures(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let contrast_name = caps.name("contrast").expect("contrast name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        let contrast = contrast_name.parse::<Contrast>().expect("contrast");
        Ok(vec![Node::Layer(layer), Node::Color(color), Node::Contrast(contrast)])
    } else {
        Err(Error::ParseError(format!("cannot parse bg contrasted color from {:#?}", tag)))
    }
}
pub fn parse_color_bg_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_layered_color =
        Regex::new(r"^[{](?<layer>bg):(?<color>#[a-fA-F0-9]{6})[}]$").unwrap();
    if let Some(caps) = regex_layered_color.captures(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        Ok(vec![Node::Layer(layer), Node::Color(color)])
    } else {
        Err(Error::ParseError(format!("cannot parse bg color from {:#?}", tag)))
    }
}
pub fn parse_text_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_layered_color = Regex::new(r"^(?<text>[^{}]+)$").unwrap();
    if let Some(caps) = regex_layered_color.captures(&tag.to_lowercase()) {
        let text = caps.name("text").expect("text name").as_str().to_string();
        Ok(vec![Node::Text(text)])
    } else {
        Err(Error::ParseError(format!("cannot parse text from {:#?}", tag)))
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
        let result = tag_to_nodes("{fg:#91DB69}")?;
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
        let result = tag_to_nodes("{fg:#91DB69@harmonic}")?;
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
