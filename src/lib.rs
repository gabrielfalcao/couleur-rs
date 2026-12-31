#![allow(unused)]
//! couleur-rs: parse, apply contrast algorithms to ANSI RGB colors
//! and render printable text powered by a simple template language
//! where you can set both background and foreground colors as well as
//! apply one of four different contrast algorithms to ensure the
//! rendered text is readable anywhere.
//!
//! ## Parsing Colors
//!
//! ```rust
//! use couleur_rs::{Color, Error};
//! let dark_pink = "#C32454".parse::<Color>()?;
//! let darkest_pink = "#831C5D".parse::<Color>()?;
//! let light_pink = "#FCA790".parse::<Color>()?;
//! let lightest_pink = "#FDCBB0".parse::<Color>()?;
//! let lightest_pink = "#FDCBB0".parse::<Color>()?;
//!
//! assert_eq!(lightest_pink.get_adobe_complementary().to_hex_string(), "#B0E2FD");
//! assert_eq!(lightest_pink.get_accessible_contrast().to_hex_string(), "#000000");
//! assert_eq!(lightest_pink.get_binary_contrast().to_hex_string(), "#000000");
//! assert_eq!(lightest_pink.get_msb_invert_contrast().to_hex_string(), "#7D4B30");
//!
//! let darkest_pink = "#831C5D".parse::<Color>()?;
//! assert_eq!(darkest_pink.get_adobe_complementary().to_hex_string(), "#1C8342");
//! assert_eq!(darkest_pink.get_accessible_contrast().to_hex_string(), "#FFFFFF");
//! assert_eq!(darkest_pink.get_binary_contrast().to_hex_string(), "#FFFFFF");
//! assert_eq!(darkest_pink.get_msb_invert_contrast().to_hex_string(), "#039CDD");
//!
//! Ok::<(), Error>(())
//! ```
//!
//! ## Integration with other, similar crates
//!
//! `couleur-rs` integrates with the following crates (via features):
//!
//! - [anstyle](https://crates.io/crates/anstyle)
//! - [console](https://crates.io/crates/console)
//! - [yansi](https://crates.io/crates/yansi)
//! - [colored](https://crates.io/crates/colored)
//!
//! The integrations allow [`couleur_rs::Color`] to be converted
//! `From<>` and `Into<>` each of those crates' color struct.
//!
//!
//! ## So why use `couleur-rs` ?
//!
//! There are several other crates doing the same thing, so why choose `couleur-rs`?
//!
//! 1. `couleur-rs` provides four algorithms to apply [`Contrast`] to
//!    a [`Color`]
//!
//! 2. `couleur-rs` provides a template language and an executable
//!    binary that can be used by command-line tools to colorize their
//!    output.
//!
//! 3. `couleur-rs` integrates with the crates above, so one could,
//!    for example, use `yansi` but then convert `yansi::Color` into
//!    `couleur_rs::Color` momentarily in order to apply a contrast
//!    algorithm.

use std::sync::LazyLock;

use lazy_mut::LazyMut;
#[doc(hidden)] pub mod util;
#[doc(hidden)]
pub use util::{
    HEX_RGB_REGEX,
    SINGLE_BAND_DECIMAL_RGB_REGEX,
    SINGLE_BAND_HEX_RGB_REGEX,
    TRIPLE_RGB_REGEX,
    deserialize_string_to_str,
    serialize_static_str_to_string,
};

#[doc(hidden)] pub mod errors;
#[doc(inline)]
pub use errors::{ConversionToF32Error, ConversionToU8Error, Error, Exit, ParseError, Result};

#[doc(hidden)] pub mod layer;
#[doc(hidden)] pub mod macros;
#[doc(inline)] pub use layer::{Layer, REGEX_LAYER};

#[doc(hidden)] pub mod prefix;
#[doc(inline)] pub use prefix::{Prefix, PrefixContainer};

#[doc(hidden)] pub mod wrap;
#[doc(inline)] pub use wrap::Wrap;

#[doc(hidden)] pub(crate) mod cmp;
#[doc(inline)] pub(crate) use cmp::{max_rgb, min_rgb};

#[doc(hidden)] pub mod contrast;
#[doc(inline)] pub use contrast::Contrast;

#[doc(hidden)] pub mod terminal;
#[doc(inline)] pub use terminal::{Terminal, TerminalInfo, TerminalInfoError};

#[doc(hidden)] pub mod traits;
#[doc(inline)] pub use traits::{AnsiRenderable, ToAnsi, ToAnsiEscSuffix};

#[doc(hidden)] pub mod renderable_color;
#[doc(inline)] pub use renderable_color::RenderableColor;

#[doc(hidden)] pub mod cli;
#[doc(inline)] pub use cli::RenderingOptions;

#[doc(hidden)] pub mod dispatch;
#[doc(inline)]
pub use dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};

#[doc(hidden)] pub mod logging;
#[doc(inline)]
#[cfg(any(feature = "tracing"))]
pub(crate) use logging::setup_tracing;
#[doc(inline)] pub(crate) use logging::{get_log_path, local_data_dir, setup_logging};

#[doc(hidden)] pub mod float;
#[doc(inline)] pub use float::FloatMetadata;

#[doc(hidden)] pub mod color;
#[doc(inline)]
pub use color::{
    BLACK,
    Color,
    PALETTES,
    RGBParseError,
    RgbTriple,
    U8Triple,
    WHITE,
    convert_ansi256_to_rgb_triple,
    rgb_to_ansi256,
};

pub static TERMINAL: LazyLock<TerminalInfo> = LazyLock::new(|| Terminal::info());
pub static PREFIX: LazyMut<PrefixContainer> = LazyMut::new(|| PrefixContainer::default());

/// Returns the current global [`Prefix`]
pub fn get_runtime_prefix() -> Prefix {
    crate::PREFIX.get_mut().get()
}

/// Sets the current global [`Prefix`]
pub fn set_runtime_prefix<T: Into<Prefix>>(prefix: T) {
    let mut current = PREFIX.get_mut();
    current.set(prefix.into());
}

#[doc(hidden)] pub mod value;
#[doc(inline)] pub use value::Value;

#[doc(hidden)] pub mod reset;
#[doc(inline)] pub use reset::Reset;

#[doc(hidden)] pub mod templating;
#[doc(inline)]
pub use templating::{Element, parse_elements, render, render_with_prefix};
