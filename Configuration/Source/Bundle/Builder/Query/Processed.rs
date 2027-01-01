//! # Bundle::Builder::Query::Processed: the processed files
//!
//! ## Contract
//!
//! - `Processed(&self) -> &[String]`: the files the build processed.
//!
//! ## Limits
//!
//! - It borrows the builder's list; the caller cannot mutate it.

impl BundleBuilder {

	/// The files the build processed.
	pub fn Processed(&self) -> &[String] { &self.Processed }
}

use super::super::BundleBuilder;
