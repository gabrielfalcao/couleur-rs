use std::{fmt::Display, str::FromStr, sync::LazyLock};

use clap::{ValueEnum, builder::PossibleValue};
use heck::{ToKebabCase, ToPascalCase, ToTrainCase};
use regex::Regex;
use serde::{Deserialize, Serialize};
#[cfg(feature = "tracing")] use tracing::{Level, instrument, span};

use crate::{Color, Error, Prefix, Result, ToAnsiEscSuffix, get_runtime_prefix};

/// Represents the concept of "background" and "foreground" colors in a terminal
#[derive(Clone, Copy, Debug, Default, PartialOrd, Ord, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    /// foreground layer, ANSI code `38`
    #[default]
    FG,
    /// background layer, ANSI code `48`
    BG,
}
impl Layer {
    #[cfg_attr(feature = "tracing", instrument)]
    pub fn default_color(self) -> Color {
        Color::default_for_layer(self)
    }

    #[cfg_attr(feature = "tracing", instrument)]
    pub fn inverted(self) -> Layer {
        match self {
            Layer::BG => Layer::FG,
            Layer::FG => Layer::BG,
        }
    }

    #[cfg_attr(feature = "tracing", instrument)]
    pub fn code(self) -> i32 {
        let code = match self {
            Layer::BG => 48,
            Layer::FG => 38,
        };
        #[cfg(feature = "tracing")]
        span!(Level::TRACE, "code", code);
        code
    }
    pub fn render_with_prefix(&self, prefix: Prefix) -> String {
        format!("{prefix}1;{code}", code = self.code())
    }
    pub fn render(&self) -> String {
        self.render_with_prefix(get_runtime_prefix())
    }
}
#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use pretty_assertions::assert_eq;

    use super::*;
    use crate::*;

    #[test]
    fn parse_bg() -> Result<()> {
        let result = "bg".parse::<Layer>().unwrap();
        assert_eq!(result, Layer::BG);
        Ok(())
    }
    #[test]
    fn parse_color() -> Result<()> {
        let result = "color".parse::<Layer>().unwrap();
        assert_eq!(result, Layer::FG);
        Ok(())
    }
    #[test]
    fn parse_fg() -> Result<()> {
        let result = "fg".parse::<Layer>().unwrap();
        assert_eq!(result, Layer::FG);
        Ok(())
    }

    #[test]
    fn test_render_with_prefix() {
        assert_eq!(Layer::BG.render_with_prefix(Prefix::Octal), "\033[1;48");
    }
    #[test]
    fn test_render() {
        assert_eq!(Layer::BG.render(), "\x1b[1;48");
    }
}

impl Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.variant_name_snake())
    }
}
impl ToAnsiEscSuffix for Layer {
    fn to_ansi_esc_suffix(&self) -> String {
        let code = self.code();
        format!("{code};")
    }
}

impl Layer {
    pub fn variant_name_snake(&self) -> &'static str {
        match self {
            Layer::BG => "bg",
            Layer::FG => "fg",
        }
    }

    pub fn variants<'a>() -> &'a [Layer] {
        &[Layer::BG, Layer::FG]
    }

    pub fn variant_name_kebab(&self) -> String {
        self.variant_name_snake().to_kebab_case()
    }

    pub fn variant_name_pascal(&self) -> String {
        self.variant_name_snake().to_pascal_case()
    }

    pub fn variant_name_train(&self) -> String {
        self.variant_name_snake().to_train_case()
    }

    fn to_possible_strings(&self) -> [String; 4] {
        [
            self.variant_name_snake().to_string(),
            self.variant_name_kebab(),
            self.variant_name_pascal(),
            self.variant_name_train(),
        ]
    }
}

impl ValueEnum for Layer {
    fn value_variants<'a>() -> &'a [Layer] {
        Layer::variants()
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(
            PossibleValue::new(self.to_string())
                .alias(self.variant_name_kebab())
                .alias(self.variant_name_pascal())
                .alias(self.variant_name_train()),
        )
    }

    fn from_str(val: &str, ignore_case: bool) -> std::result::Result<Layer, String> {
        let val = if ignore_case { val.to_lowercase() } else { val.to_string() };
        let val = val.trim();
        for (variant, possible_strings) in
            Layer::variants().iter().map(|variant| (variant, variant.to_possible_strings()))
        {
            for pos in possible_strings {
                if pos == val {
                    return Ok(*variant);
                }
            }
        }
        return Err(val.to_string());
    }
}

pub static REGEX_LAYER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<layer>fg|color|bg)").expect("valid regex"));


impl FromStr for Layer {
    type Err = Error;

    fn from_str(s: &str) -> Result<Layer> {
        match REGEX_LAYER.captures(s) {
            Some(parsed) => {
                let layer_s = parsed.name("layer");
                dbg!(&layer_s);
                let val =
                    layer_s.map(|s| s.as_str().to_lowercase().to_string()).unwrap_or_default();
                dbg!(&val);
                if val == "color" || val == "fg" {
                    Ok(Layer::FG)
                } else if val == "bg" {
                    Ok(Layer::BG)
                } else {
                    Err(Error::RuntimeError(format!("unknown layer type {val:#?}")))
                }
            }
            None => {
                log::error!("failed to capture regex from {REGEX_LAYER:#?}");
                Ok(Layer::FG)
            }
        }
    }
}
