//! # Bundle::Builder::Query::Graph: the module graph
//!
//! ## Contract
//!
//! - `Graph(&self) -> &HashMap<String, Vec<String>>`: the module graph
//!   collected so far.
//!
//! ## Limits
//!
//! - It borrows the builder's map; the caller cannot mutate it.

impl Struct {

	/// The module graph collected so far.
	pub fn Graph(&self) -> &HashMap<String, Vec<String>> { &self.ModuleGraph }
}

use std::collections::HashMap;

use super::super::Struct;
