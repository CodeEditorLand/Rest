//! # Compiler::Lifecycle::Watch::Delivery::Pending::Fn: create an empty slot
//!
//! ## Contract
//!
//! - `Fn() -> Arc<Pending>`: creates an empty coalescing slot with its wake
//!   handle.
//!
//! ## Limits
//!
//! - The slot starts empty.

impl Pending {

	/// Create an empty slot.
	pub(crate) fn Fn() -> Arc<Self> {
		Arc::new(Self { Slot:Mutex::new(None), Wake:Notify::new() })
	}
}

use std::sync::{Arc, Mutex};

use tokio::sync::Notify;

use super::Struct as Pending;
