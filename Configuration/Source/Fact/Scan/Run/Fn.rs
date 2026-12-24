//! # Fact::Scan::Run::Fn: derive all facts with the default kinds
//!
//! ## Contract
//!
//! - `Fn(<Paths>) -> anyhow::Result<Outcome::Struct>`: derives every fact from
//!   one walk of the upstream source with the declared fact kinds.
//!
//! ## Limits
//!
//! - Delegates to `With` with `Fact::Analysis::Kinds::Static`.

use crate::Layout;

use super::With;

/// Derive all facts from one walk of the upstream source with the declared
/// fact kinds.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<super::super::Outcome::Struct> {
	With::Fn(Paths, crate::Fact::Analysis::Kinds::Static::Fn())
}
