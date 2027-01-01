//! # Artifact::Copy::Step: what one copy step did
//!
//! ## Contract
//!
//! - `CopyStepEnum`: `Published`, `Unchanged`, `Conflict` or `Refused`.
//!
//! ## Limits
//!
//! - Nothing beyond the four outcomes.

/// What one copy step did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyStepEnum {

	Published,

	Unchanged,

	Conflict,

	Refused(String),
}
