use crate::{Color, Contrast, Error, Layer, Prefix, Reset, Result, Value};
#[doc(hidden)] pub mod node;
#[doc(inline)] pub use node::Node;
#[doc(hidden)] pub mod converter;
#[doc(inline)] pub use converter::tag_to_nodes;

#[doc(hidden)] pub mod renderable;
#[doc(inline)] pub use renderable::Renderable;

pub fn parse_nodes(left: &str) -> Result<Vec<Node>> {
    let mut stream = left.to_string().chars().collect::<Vec<char>>();
    let mut result = Vec::<Node>::new();
    let mut current_tag = String::new();
    let mut current_text = String::new();
    let len = stream.len();
    let mut in_tag = false;
    let mut maybe_text = false;
    for (i, c) in stream.into_iter().enumerate() {
        if maybe_text && c == '{' {
            result.push(Node::Text(current_text));
            current_text = String::new();
            maybe_text = false;
            in_tag = true;
        } else if c == '{' {
            in_tag = true;
            current_tag.push(c);
            maybe_text = false;
        } else if in_tag && c != '}' {
            current_tag.push(c);
            current_text.push(c);
        } else if in_tag && c == '}' {
            result.extend(tag_to_nodes(&current_tag));
            current_tag = String::new();
            in_tag = false;
            maybe_text = true;
        } else {
            current_text.push(c);
            current_tag.push(c);
            maybe_text = true
        }
        // if result.len() > 0 {
        //     let index = result.len()-1;
        //     if let Node::Text(ref text) = result[index] {
        //         if text.len() == 0 {
        //             result.remove(index);
        //         }
        //     }
        // }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn parse_reset() -> Result<()> {
        let result = parse_nodes("{reset}")?;
        assert_eq!(result, vec![Node::Reset(Reset::default())]);
        Ok(())
    }
    #[test]
    fn parse_color_fg() -> Result<()> {
        let result = parse_nodes("{fg:#91DB69}")?;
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
        let result = parse_nodes("{fg:#91DB69@web}")?;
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
        let result = parse_nodes("{bg:#484A77}{fg:#323353@web}")?;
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
    #[test]
    fn parse_color_with_contrast_web_and_bg_and_text() -> Result<()> {
        let result = parse_nodes("{bg:#484A77}{fg:#323353@web}hello world{reset}")?;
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
