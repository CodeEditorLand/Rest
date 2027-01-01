//! # Configuration::Request::Effective::Model::Effective: one effective setting
//!
//! ## Contract
//!
//! - `ModelEffective`: one effective setting and its provenance - `Value`,
//!   `Origin` and the upstream `Declared` value when the product overrode it.
//!
//! ## Limits
//!
//! - The value is always a string.

/// One effective setting and its provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelEffective {
	/// The value in force.
	pub Value: String,

	/// Where that value came from.
	pub Origin: Origin::ModelOriginEnum,

	/// The upstream value, when the product overrode it.
	pub Declared: Option<String>,
}

use super::Origin;
