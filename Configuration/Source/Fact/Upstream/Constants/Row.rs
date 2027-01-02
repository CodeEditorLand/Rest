//! # Fact::Upstream::Constants::Row: one upstream constant reflected
//!
//! ## Contract
//!
//! - `ConstantsRowRow`: `{ Name, Value, Family, Origin }` where `Family` is the
//!   declaring file's root-relative path, `Value` is the resolved string
//!   constant and `Origin` is `<Relative>#<Name>`, the declaring file plus the
//!   exported constant symbol.
//! - `MUST` carry the symbol origin of every row (mechanism: the `Origin`
//!   field).
//!
//! ## Limits
//!
//! - Holds strings only: a numeric or boolean upstream constant is not a row.
//! - `Family` is a suffix, not a full path.

/// One upstream constant reflected with its declaring family and origin.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConstantsRowRow {
	/// The constant name (e.g. `FOLDER_SETTINGS_PATH`).
	pub Name: String,

	/// The resolved string value.
	pub Value: String,

	/// The declaring file's root-relative path.
	pub Family: String,

	/// The upstream origin: `<Relative>#<Name>`.
	pub Origin: String,
}
