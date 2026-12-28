//! # Compiler::Lifecycle::Watch::Delivery::Lost: whether a delivery has failed
//!
//! ## Contract
//!
//! - `Lost(&self) -> bool`: whether a delivery has failed - the consumer is
//!   gone.
//!
//! ## Limits
//!
//! - It reads the flag only; `Deliver` sets it.

impl Struct {

	/// Whether a delivery has failed: the consumer is gone.
	pub(crate) fn Lost(&self) -> bool { self.Lost.load(Ordering::SeqCst) }
}

use std::sync::atomic::Ordering;

use super::Struct;
