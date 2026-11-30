use std::{cmp::PartialOrd, fmt::Display};
use std::str::FromStr;
use clap::{ValueEnum, builder::PossibleValue};
use heck::{ToKebabCase, ToPascalCase, ToTrainCase};
use serde::{Deserialize, Serialize};

use crate::{Color, Layer, ToAnsiEscSuffix, Error, Result};

/// Set of contrast algorithms applicable to [`Color`]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum Contrast {
    None,
    Read,
    #[default]
    HighBit,
    Harmonic,
    Web,
}

impl ToAnsiEscSuffix for Contrast {
    fn to_ansi_esc_suffix(&self) -> String {
        format!("")
    }
}

impl Display for Contrast {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.variant_name_snake())
    }
}

impl Contrast {
    pub fn apply(&self, color: Color, layer: Layer) -> Color {
        match self {
            Contrast::None => layer.inverted().default_color(),
            Contrast::Read => color.get_accessible_contrast(),
            Contrast::HighBit => color.get_binary_contrast(),
            Contrast::Harmonic => color.get_adobe_complementary(),
            Contrast::Web => color.get_msb_invert_contrast(),
        }
    }
    pub fn of<T: Into<Color>>(&self, color: T) -> Color {
        let color = color.into();
        let layer = if color.is_dark() && Layer::BG.default_color().is_dark() {
            Layer::FG
        } else {
            Layer::BG
        };
        self.apply(color, layer)
    }

    pub fn is_none(self) -> bool {
        self == Contrast::None
    }

    pub fn is_some(self) -> bool {
        self != Contrast::None
    }

    pub fn unwrap(self) -> Self {
        self
    }

    pub fn variant_name_snake(&self) -> &'static str {
        match self {
            Contrast::None => "none",
            Contrast::Read => "read",
            Contrast::HighBit => "high_bit",
            Contrast::Harmonic => "harmonic",
            Contrast::Web => "web",
        }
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

    pub fn variants<'a>() -> &'a [Contrast] {
        &[Contrast::None, Contrast::Read, Contrast::HighBit, Contrast::Harmonic, Contrast::Web]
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

impl ValueEnum for Contrast {
    fn value_variants<'a>() -> &'a [Contrast] {
        Contrast::variants()
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(
            PossibleValue::new(self.to_string())
                .alias(self.variant_name_kebab())
                .alias(self.variant_name_pascal())
                .alias(self.variant_name_train()),
        )
    }

    fn from_str(val: &str, ignore_case: bool) -> std::result::Result<Contrast, String> {
        let val = if ignore_case { val.to_lowercase() } else { val.to_string() };
        let val = val.trim();
        for (variant, possible_strings) in
            Contrast::variants().iter().map(|variant| (variant, variant.to_possible_strings()))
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
impl From<Option<Contrast>> for Contrast {
    fn from(contrast: Option<Contrast>) -> Contrast {
        match contrast {
            Some(contrast) => contrast,
            None => Contrast::None,
        }
    }
}

impl FromStr for Contrast {
    type Err = Error;

    fn from_str(val: &str) -> Result<Contrast> {
        let val = val.to_lowercase();
        let val = val.trim();
        for (variant, possible_strings) in
            Contrast::variants().iter().map(|variant| (variant, variant.to_possible_strings()))
        {
            for pos in possible_strings {
                if pos == val {
                    return Ok(*variant);
                }
            }
        }
        return Err(Error::RuntimeError(val.to_string()));
    }
}
