//! # Compiler::Watch::Delivery: the watcher's half of the channel
//!
//! ## Contract
//!
//! - `Struct`: the event sender, the stop signal and the lost flag.
//! - `Struct::Fn(Send, Stop) -> Struct`: creates the delivery half with `Lost`
//!   false.
//! - `Deliver(&self, Result: notify::Result<notify::Event>)`: sends one event
//!   to the consumer; on a send error, reports once through `tracing::error!`
//!   and notifies `Stop`.
//! - `Lost(&self) -> bool`: whether a delivery has failed.
//! - Refuses a discarded send error: a failed send sets `Lost` and notifies
//!   `Stop` (mechanism: `Result` match).
//! - Refuses a repeated report: only the first failed send logs (mechanism:
//!   `Lost.swap(true, SeqCst)`).
//!
//! ## Limits
//!
//! - `Stop` is notified on every failed send, not only the first.
//!
//! Because the notify callback cannot await or end the loop; the receiver being
//! dropped is the only reason an unbounded send fails, so it ends the watcher.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use tokio::sync::{Notify, mpsc};

/// The watcher's half of the event channel: the one thing the notify callback
/// runs.
pub struct Struct {
	/// The event channel's sending half.
	Send:mpsc::UnboundedSender<notify::Result<notify::Event>>,

	/// Wakes the loop so a failed delivery ends it instead of being waited
	/// out.
	Stop:Arc<Notify>,

	/// Set by the first failed delivery: the consumer is gone.
	Lost:Arc<AtomicBool>,
}

impl Struct {
	/// Build the delivery half around an event channel and its stop signal.
	pub(crate) fn Fn(
		Send:mpsc::UnboundedSender<notify::Result<notify::Event>>,

		Stop:Arc<Notify>,
	) -> Self {
		Self { Lost:Arc::new(AtomicBool::new(false)), Send, Stop }
	}

	/// Hand one watcher result to the consumer, or report and end the loop.
	pub(crate) fn Deliver(&self, Result:notify::Result<notify::Event>) {
		match self.Send.send(Result) {
			Ok(()) => {},

			Err(Cause) => {
				// One report for one dead consumer: every later event fails
				// for the same reason, and a loop that cannot deliver must not
				// keep pretending it is watching.
				match self.Lost.swap(true, Ordering::SeqCst) {
					false => {
						tracing::error!(
							"Watch: consumer gone, stopping the watcher: {}",
							Cause
						);
					},

					true => {},
				}

				self.Stop.notify_one();
			},
		}
	}

	/// Whether a delivery has failed: the consumer is gone.
	pub(crate) fn Lost(&self) -> bool { self.Lost.load(Ordering::SeqCst) }
}
