//! # Prerequisite::Proposal::Destination: where the registry is written
//!
//! ## Contract
//!
//! - `Const: &str`: the registry path relative to the repository root.
//!
//! ## Limits
//!
//! - Does not create, resolve or validate the path; callers join it to their
//!   own repository root.
//!
//! Because: one constant keeps the writer and any checker from disagreeing
//! about the path.

/// The registry file path relative to the repository root.
pub const Const: &str =
	"src/vs/platform/extensions/common/extensionsApiProposals.ts";
