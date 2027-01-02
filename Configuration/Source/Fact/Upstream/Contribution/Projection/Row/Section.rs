//! # Fact::Upstream::Contribution::Projection::Row::Section: one classified contributes section aggregate row
//!
//! ## Contract
//!
//! - `Struct`: one classified contributes section aggregate row; fields carry
//!   the typed values named by the original row contract.
//!
//! ## Limits
//!
//! - Data declaration only; folding, classification and rendering live in
//!   sibling leaves.

/// One classified contributes section aggregate row: the upstream contributes
/// key, its delivery route (`Typed`, `Stock` or the error cell `Unknown`), the
/// number of extensions declaring it, the declared unit count and the typed
/// entry row count.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, serde::Serialize,
)]
pub struct Struct {
	pub Name: String,

	pub Route: String,

	pub Extensions: usize,

	pub Count: usize,

	pub Entries: usize,
}
