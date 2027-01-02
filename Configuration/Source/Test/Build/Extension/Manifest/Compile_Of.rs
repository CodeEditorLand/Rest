//! # Test::Build::Extension::Manifest::Compile_Of: the compile root with the given id
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<&'static Compile>`: finds the first catalog compile root whose `ID` matches.
//!
//! ## Limits
//!
//! - First match; pure catalog lookup.

/// The compile root with the given id.
pub(super) fn Fn(ID: &str) -> Option<&'static Compile> {
	Compiles.iter().find(|Each| Each.ID == ID)
}

use super::super::Catalog::Compile::Struct as Compile;
use super::super::Catalog::Compiles::Const as Compiles;
