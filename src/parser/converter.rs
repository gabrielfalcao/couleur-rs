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
    let regex_reset = Regex::new(r"[{]reset[}]").unwrap();
    let mut result = Vec::<Node>::new();
    for caps in regex_reset.captures_iter(&tag.to_lowercase()) {
        result.push(Node::Reset(Reset::default()));
    }
    if result.is_empty() {
        Err(Error::ParseError(format!("cannot parse reset from {tag:#?}")))
    } else {
        Ok(result)
    }
}
pub fn parse_color_fg_contrasted_nodes(tag: &str) -> Result<Vec<Node>> {
    let contrasted_regex_layered_color =
        Regex::new(r"[{](?<layer>fg|color):(?<color>#[a-fA-F0-9]{6})@(?<contrast>harmonic|none|read|high_bit|web)[}]").unwrap();
    let mut result = Vec::<Node>::new();
    for caps in contrasted_regex_layered_color.captures_iter(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let contrast_name = caps.name("contrast").expect("contrast name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        let contrast = contrast_name.parse::<Contrast>().expect("contrast");
        result.extend(vec![Node::Layer(layer), Node::Color(color), Node::Contrast(contrast)]);
    }
    if result.is_empty() {
        Err(Error::ParseError(format!("cannot parse reset from {tag:#?}")))
    } else {
        Ok(result)
    }
}
pub fn parse_color_fg_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_layered_color =
        Regex::new(r"[{](?<layer>fg|color):(?<color>#[a-fA-F0-9]{6})[}]").unwrap();
    let mut result = Vec::<Node>::new();
    for caps in regex_layered_color.captures_iter(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        result.extend(vec![Node::Layer(layer), Node::Color(color)])
    }
    if result.is_empty() {
        Err(Error::ParseError(format!("cannot parse reset from {tag:#?}")))
    } else {
        Ok(result)
    }
}
pub fn parse_color_bg_contrasted_nodes(tag: &str) -> Result<Vec<Node>> {
    let contrasted_regex_layered_color =
        Regex::new(r"[{](?<layer>bg):(?<color>#[a-fA-F0-9]{6})@(?<contrast>harmonic|none|read|high_bit|web)[}]").unwrap();
    let mut result = Vec::<Node>::new();
    for caps in contrasted_regex_layered_color.captures_iter(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let contrast_name = caps.name("contrast").expect("contrast name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        let contrast = contrast_name.parse::<Contrast>().expect("contrast");
        result.extend(vec![Node::Layer(layer), Node::Color(color), Node::Contrast(contrast)])
    }
    if result.is_empty() {
        Err(Error::ParseError(format!("cannot parse reset from {tag:#?}")))
    } else {
        Ok(result)
    }
}
pub fn parse_color_bg_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_layered_color = Regex::new(r"[{](?<layer>bg):(?<color>#[a-fA-F0-9]{6})[}]").unwrap();
    let mut result = Vec::<Node>::new();
    for caps in regex_layered_color.captures_iter(&tag.to_lowercase()) {
        let layer_name = caps.name("layer").expect("layer name").as_str().to_string();
        let color_name = caps.name("color").expect("color name").as_str().to_string();
        let layer = layer_name.parse::<Layer>().expect("layer");
        let color = color_name.parse::<Color>().expect("color");
        result.extend(vec![Node::Layer(layer), Node::Color(color)]);
    }
    if result.is_empty() {
        Err(Error::ParseError(format!("cannot parse reset from {tag:#?}")))
    } else {
        Ok(result)
    }
}
pub fn parse_text_nodes(tag: &str) -> Result<Vec<Node>> {
    let regex_layered_color = Regex::new(r"^(?<text>[^{}]+)$").unwrap();
    let mut result = Vec::<Node>::new();
    for caps in regex_layered_color.captures_iter(&tag.to_lowercase()) {
        let text = caps.name("text").expect("text name").as_str().to_string();
        result.extend(vec![Node::Text(text)])
    }
    if result.is_empty() {
        Err(Error::ParseError(format!("cannot parse reset from {tag:#?}")))
    } else {
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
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
    #[test]
    fn parse_reset() -> Result<()> {
        let result = tag_to_nodes("{reset}")?;
        assert_eq!(result, vec![Node::Reset(Reset::default())]);
        Ok(())
    }
    #[test]
    fn parse_color_fg() -> Result<()> {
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
    fn parse_color_with_contrast_web() -> Result<()> {
        let result = tag_to_nodes("{fg:#91DB69@web}")?;
        assert_eq!(
            result,
            vec![
                Node::Layer(Layer::FG),
                Node::Color(Color::from_triple(
                    Value::from(145),
                    Value::from(219),
                    Value::from(105)
                )),
                Node::Contrast(Contrast::Web),
            ]
        );
        Ok(())
    }
    #[test]
    fn parse_color_with_contrast_web_and_bg() -> Result<()> {
        let result = tag_to_nodes("{bg:#484A77}{fg:#323353@web}")?;
        assert_eq!(
            result,
            vec![
                Node::Layer(Layer::BG),
                Node::Color(Color::from_triple(Value(72.0), Value(74.0), Value(119.0))),
                Node::Layer(Layer::FG),
                Node::Color(Color::from_triple(Value(50.0), Value(51.0), Value(83.0))),
                Node::Contrast(Contrast::Web),
            ]
        );
        Ok(())
    }
}
