use crate::{Color, Contrast, Error, Layer, Prefix, Reset, Result, Value};
#[doc(hidden)] pub mod node;
#[doc(inline)] pub use node::Node;
#[doc(hidden)] pub mod converter;
#[doc(inline)] pub use converter::tag_to_nodes;

#[doc(hidden)] pub mod renderable;
#[doc(inline)] pub use renderable::Renderable;

pub fn parse_nodes(val: &str) -> Result<Vec<Node>> {
    let result = tag_to_nodes(val)?;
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
}
