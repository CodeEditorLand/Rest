//! # Compiler::Lifecycle::Watch::Delivery::Pending::Take: take the coalesced event
//!
//! ## Contract
//!
//! - `Take(&self) -> Option<notify::Result<notify::Event>>`: takes the
//!   coalesced event, if one is waiting.
//!
//! ## Limits
//!
//! - It leaves the slot empty.

impl Pending {

	/// Take the coalesced event, if one is waiting.
	pub(crate) fn Take(&self) -> Option<notify::Result<notify::Event>> {
		self.Slot.lock().unwrap_or_else(Hosted::Poison::Recover::Fn).take()
	}
}

use super::Struct as Pending;
