//! # Fact::Upstream::Contribution::Projection::Fold::Set_Dispatch: set one command dispatch contract
//!
//! ## Contract
//!
//! - `Fn(&mut Row::Command::Struct, &str, &str, &str, &str, &str)`: sets the
//!   derived source, execution owner, dispatch class, reply shape and reason.
//!
//! ## Limits
//!
//! - Writes the five fields only; classification decisions stay in `Classify`.

/// Sets the derived execution owner, dispatch class, reply shape and source on
/// one command row.
pub(in crate::Fact::Upstream::Contribution::Projection) fn Fn(
	Row: &mut Row::Command::Struct,

	Source: &str,

	Owner: &str,

	Dispatch: &str,

	Reply: &str,

	Reason: &str,
) {
	Row.Source = Source.to_string();

	Row.Owner = Owner.to_string();

	Row.Dispatch = Dispatch.to_string();

	Row.Reply = Reply.to_string();

	Row.Reason = Reason.to_string();
}

use super::super::Row;
