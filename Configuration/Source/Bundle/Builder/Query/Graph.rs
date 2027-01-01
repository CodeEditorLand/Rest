//! # Bundle::Builder::Query::Graph: the module graph
//!
//! ## Contract
//!
//! - `Graph(&self) -> &BBTreeMap<String, Vec<String>>`: the module graph
//!   collected so far.
//!
//! ## Limits
//!
//! - It borrows the builder's map; the caller cannot mutate it.

impl BundleBuilder {

	/// The module graph collected so far.
	pub fn Graph(&self) -> &BBTreeMap<String, Vec<String>> { &self.ModuleGraph }
}

use bbtree::unsync::BBTreeMap;

use super::super::BundleBuilder;
