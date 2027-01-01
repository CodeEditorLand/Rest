//! # Configuration::Request::Effective::Model::Origin: where a value came from
//!
//! ## Contract
//!
//! - `ModelOriginEnum`: the file declares it directly (`Declared`), only the
//!   declaration states it (`Inherited`), or the product selected it
//!   (`Override`).
//!
//! ## Limits
//!
//! - Nothing beyond the three origins.

/// Where a value came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelOriginEnum {
	/// The file declares it directly.
	Declared,

	/// Only the declaration states it; the product inherits that value.
	Inherited,

	/// The product selected it: either it differs from the declared value, or
	/// nothing was declared and `Fallback` supplied it.
	Override,
}
