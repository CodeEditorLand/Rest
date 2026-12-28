//! # Bundle::Builder::Construct::New: create a builder
//!
//! ## Contract
//!
//! - `Fn(Configuration::Stage::Bundle::Struct) -> Self`: creates a builder with
//!   the given options.
//!
//! ## Limits
//!
//! - The builder starts with an empty module graph and no processed files.

impl Struct {

	/// Create a builder with the given options.
	pub fn Fn(Config:Configuration::Stage::Bundle::Struct) -> Self {
		Self { Config, ModuleGraph:HashMap::new(), Processed:Vec::new() }
	}
}

use std::collections::HashMap;

use crate::Configuration;

use super::super::Struct;
