//! # Fact::Scan::Run::Fn: derive all facts with the default kinds
//!
//! ## Contract
//!
//! - `Fn(<Paths>) -> anyhow::Result<Outcome::ScanOutcomeRow>`: derives every fact from
//!   one walk of the upstream source with the declared fact kinds.
//!
//! ## Limits
//!
//! - Delegates to `With` with `Fact::Analysis::Kinds::Static`.

/// Derive all facts from one walk of the upstream source with the declared
/// fact kinds.
pub fn Fn(
	Paths:&Layout::RestLayoutRow,
) -> anyhow::Result<super::super::Outcome::ScanOutcomeRow> {

	With::Fn(Paths, crate::Fact::Analysis::Kinds::Static::Fn())
}

use crate::Layout;

use super::With;
