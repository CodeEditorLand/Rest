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

impl BundleBuilder {

	/// Create a builder with the given options.
	pub fn Fn(Config: Configuration::Stage::Bundle::StageBundleRow) -> Self {
		Self { Config, ModuleGraph: BBTreeMap::new(), Processed: Vec::new() }
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Configuration;

use super::super::BundleBuilder;
