//! # Compiler::Lifecycle::Watch::Delivery::Pending::Wait: wait for a coalesced event
//!
//! ## Contract
//!
//! - `Wait(&self)`: waits until `Coalesce` stores an event.
//!
//! ## Limits
//!
//! - It does not consume the slot; `Take` does.

impl Pending {

	/// Wait until `Coalesce` stores an event.
	pub(crate) async fn Wait(&self) { self.Wake.notified().await; }
}

use super::Struct as Pending;
