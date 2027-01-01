//! # Extension::Builtin::Mode::Enum: staging modes
//!
//! ## Contract
//!
//! - `Auto`: try the verified cache, then the configured gallery; skip a
//!   missing or unverified pin with a warning.
//! - `Cache`: use only verified cached archives; skip a missing or unverified
//!   pin with a warning.
//! - `Require`: try the verified cache, then the configured gallery; fail the
//!   build when a pin cannot be verified and staged.
//! - `Off`: stage nothing and do not read pins or touch the tree.
//!
//! ## Limits
//!
//! - The mode is selected once per staging run; it does not change mid-run.

/// The staging mode selected for this build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinModeEnum {

	Auto,

	Cache,

	Require,

	Off,
}
