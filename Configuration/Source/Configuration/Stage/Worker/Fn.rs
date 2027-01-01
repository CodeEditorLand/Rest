//! # Configuration::Stage::Worker::Fn: the options a worker build starts from
//!
//! ## Contract
//!
//! - `Fn() -> Self`: the defaults with `Enabled` set to `true`.
//!
//! ## Limits
//!
//! - It delegates every other field to `Default`.

impl StageWorker {
	/// The options a worker build starts from.
	pub fn Fn() -> Self { Self { Enabled: true, ..Default::default() } }
}

use super::StageWorker;
