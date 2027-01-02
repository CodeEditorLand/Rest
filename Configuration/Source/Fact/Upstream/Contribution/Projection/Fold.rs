//! # Fact::Upstream::Contribution::Projection::Fold: the derivation helpers that fold one contribution model
//!
//! ## Contract
//!
//! - Declares the helper leaves: `Text` and `Line` (string and line fields from
//!   a fact row), `Push` (one typed finding), `Merge_Side` (runtime side merge),
//!   `Command_Entry` (one command row), `Set_Dispatch` (owner, dispatch, reply,
//!   source and reason), `Classify` (dispatch class from typed facts),
//!   `Validate_Dispatch` (closed-value and completeness findings) and
//!   `Join_Indices` (comma-joined indices).
//!
//! ## Limits
//!
//! - Internal to the projection derivation; each leaf is pure over its inputs.

pub mod Classify;

pub mod Command_Entry;

pub mod Join_Indices;

pub mod Line;

pub mod Merge_Side;

pub mod Push;

pub mod Set_Dispatch;

pub mod Text;

pub mod Validate_Dispatch;
