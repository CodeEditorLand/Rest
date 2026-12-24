//! # Rewrite::Shapes::Webview::Contract::Modules

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Element_Suffix::Const as Element_Suffix;


/// The tree-relative module this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Const:&[&str] = &[Element_Suffix];
