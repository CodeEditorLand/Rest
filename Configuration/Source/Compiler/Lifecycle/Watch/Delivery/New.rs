//! # Compiler::Lifecycle::Watch::Delivery::New: build the delivery half
//!
//! ## Contract
//!
//! - `Fn(Send, Pending, Stop) -> Struct`: builds the delivery half around a
//!   bounded event channel, its coalescing slot and its stop signal, with
//!   `Lost` false.
//!
//! ## Limits
//!
//! - The `Lost` flag starts false.

impl Struct {
	/// Build the delivery half around a bounded event channel, its coalescing
	/// slot and its stop signal.
	pub(crate) fn Fn(
		Send:mpsc::Sender<notify::Result<notify::Event>>,

		Pending:Arc<Pending>,

		Stop:Arc<Notify>,
	) -> Self {
		Self { Lost:Arc::new(AtomicBool::new(false)), Send, Pending, Stop }
	}
}

use std::sync::{
	Arc,
	atomic::AtomicBool,
};

use tokio::sync::{Notify, mpsc};

use super::Pending::Struct as Pending;
use super::Struct;
