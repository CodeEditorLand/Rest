//! # Artifact::Copy::Step: what one copy step did
//!
//! ## Contract
//!
//! - `Enum`: `Published`, `Unchanged`, `Conflict` or `Refused`.
//!
//! ## Limits
//!
//! - Nothing beyond the four outcomes.

/// What one copy step did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	Published,

	Unchanged,

	Conflict,

	Refused(String),
}
