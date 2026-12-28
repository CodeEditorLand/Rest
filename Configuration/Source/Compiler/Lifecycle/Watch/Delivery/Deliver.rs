//! # Compiler::Lifecycle::Watch::Delivery::Deliver: hand one event to the consumer
//!
//! ## Contract
//!
//! - `Deliver(&self, <Result>)`: tries to send one event to the consumer; when
//!   the bounded queue is full, coalesces a rebuild trigger into `Pending`; on
//!   a closed channel, reports once through `tracing::error!` and notifies
//!   `Stop`.
//!
//! ## Limits
//!
//! - A closed channel notifies `Stop` on every failed send, not only the first.

impl Struct {

	/// Hand one watcher result to the consumer, or report and end the loop.
	pub(crate) fn Deliver(&self, Result:notify::Result<notify::Event>) {
		match self.Send.try_send(Result) {
			Ok(()) => {},

			Err(mpsc::error::TrySendError::Full(Result)) => {
				// The loop is busy with a rebuild: never block the notify
				// thread and never grow the queue; coalesce instead.
				self.Pending.Coalesce(Result);
			},

			Err(mpsc::error::TrySendError::Closed(_)) => {
				// One report for one dead consumer: every later event fails
				// for the same reason, and a loop that cannot deliver must not
				// keep pretending it is watching.
				match self.Lost.swap(true, Ordering::SeqCst) {
					false => {
						tracing::error!(
							"Watch: consumer gone, stopping the watcher"
						);
					},

					true => {},
				}

				self.Stop.notify_one();
			},
		}
	}
}

use std::sync::atomic::Ordering;

use tokio::sync::mpsc;

use super::Struct;
