//! # Compiler::Watch::Delivery: the watcher's half of the channel
//!
//! ## What this is
//!
//! The one thing the notify callback runs: hand an event to the consumer, and
//! when the consumer is gone, report it once and end the loop.
//!
//! ## Why it exists
//!
//! A callback cannot await and cannot end the loop, so it needs one place that
//! decides what a failed delivery means. `mpsc::UnboundedSender::send` fails
//! for exactly one reason - the receiver has been dropped - and that is not
//! transient: the consumer is gone, so there is nothing left to watch for.
//!
//! ## What it refuses
//!
//! - A discarded send error: that leaves the watcher running against a channel
//!   nobody reads, reporting health while every event disappears.
//! - A repeated report: the first failure reports, later ones are silent, and
//!   the stop signal fires once.

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use tokio::sync::{Notify, mpsc};

/// The watcher's half of the event channel: the one thing the notify
/// callback runs.
///
/// ## Why it exists
///
/// A callback cannot await and cannot end the loop, so it needs one place
/// that decides what a failed delivery means. `mpsc::UnboundedSender::send`
/// fails for exactly one reason - the receiver has been dropped - and that is
/// not transient: the consumer is gone, so there is nothing left to watch for.
/// Discarding the error leaves the watcher running against a channel nobody
/// reads, which reports health while every event disappears.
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
		Self { Send, Stop, Lost:Arc::new(AtomicBool::new(false)) }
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
