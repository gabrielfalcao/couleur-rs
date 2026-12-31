use serde::{Deserialize, Serialize};

/// U8Triple is a type alias which represents a tuple containing the three RGB bands as [`u8`]
pub type U8Triple = (u8, u8, u8);

/// RgbTriple is an intermediary container which holds each of the
/// three bands of an RGB color as [`u8`] values.
#[derive(Clone, Copy, Debug, PartialOrd, Ord, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbTriple(u8, u8, u8);

impl RgbTriple {
    pub fn red(&self) -> u8 {
        self.0
    }

    pub fn green(&self) -> u8 {
        self.1
    }

    pub fn blue(&self) -> u8 {
        self.2
    }

    pub fn into_triple(self) -> U8Triple {
        (self.red(), self.green(), self.blue())
    }
}
impl From<U8Triple> for RgbTriple {
    fn from(input: U8Triple) -> RgbTriple {
        let (red, green, blue) = input;
        RgbTriple(red, green, blue)
    }
}

impl Into<U8Triple> for RgbTriple {
    fn into(self) -> U8Triple {
        self.into_triple()
    }
}

impl From<u8> for RgbTriple {
    fn from(input: u8) -> RgbTriple {
        let (red, green, blue) = convert_ansi256_to_rgb_triple(input);
        RgbTriple(red, green, blue)
    }
}
