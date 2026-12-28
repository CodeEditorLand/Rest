//! # Compiler::Lifecycle::Watch::Delivery: the watcher's half of the channel
//!
//! ## Contract
//!
//! - `Capacity`: the bounded queue length between the notify callback and the
//!   rebuild loop.
//! - `Pending`: the single coalescing slot for rebuild triggers that arrive
//!   while the queue is full.
//! - `Struct`: the event sender, the coalescing slot, the stop signal and the
//!   lost flag.
//! - `Struct::Fn(Send, Pending, Stop) -> Struct`: creates the delivery half
//!   with `Lost` false.
//! - `Deliver(&self, Result: notify::Result<notify::Event>)`: tries to send one
//!   event to the consumer; when the bounded queue is full, coalesces a rebuild
//!   trigger into `Pending` (merging paths, dropping non-triggers); on a closed
//!   channel, reports once through `tracing::error!` and notifies `Stop`.
//! - `Lost(&self) -> bool`: whether a delivery has failed.
//! - Refuses a discarded send error: a closed channel sets `Lost` and notifies
//!   `Stop` (mechanism: `Result` match).
//! - Refuses a repeated report: only the first failed send logs (mechanism:
//!   `Lost.swap(true, SeqCst)`).
//! - Refuses an unbounded queue: the channel holds `Capacity` events and the
//!   rest coalesce into one `Pending` event keyed by path (mechanism:
//!   `try_send` + `Coalesce`).
//!
//! ## Limits
//!
//! - `Stop` is notified on every failed send, not only the first.
//! - A non-trigger event (or a watcher error) is dropped when the queue is
//!   full: the loop ignores every event kind except a create, a `Modify(Data)`
//!   or a rename on a TypeScript file (`.ts`, `.tsx`, `.mts`, `.cts`), so
//!   dropping one loses no rebuild.
//! - `Pending` grows with the number of distinct changed TypeScript paths in
//!   one burst, not with the number of events: every distinct path is kept.
//!
//! Because the notify callback cannot await or end the loop; a bounded queue
//! with a coalescing overflow keeps memory flat under a burst while still
//! rebuilding every distinct changed file.

pub mod Capacity;

pub mod Deliver;

pub mod Lost;

pub mod New;

pub mod Pending;

pub mod Trigger;

/// The watcher's half of the event channel: the one thing the notify callback
/// runs.
#[derive(Clone)]
pub struct Struct {

	/// The bounded event channel's sending half.
	Send:mpsc::Sender<notify::Result<notify::Event>>,

	/// Coalesces rebuild triggers that arrive while `Send` is full.
	Pending:Arc<Pending::Struct>,

	/// Wakes the loop so a failed delivery ends it instead of being waited
	/// out.
	Stop:Arc<Notify>,

	/// Set by the first failed delivery: the consumer is gone.
	Lost:Arc<AtomicBool>,
}

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicBool, Ordering},
};

use tokio::sync::{Notify, mpsc};
