//! # Compiler::Watch::Delivery: the watcher's half of the channel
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
//!   full: the loop ignores every event kind except `Modify(Data)` on a
//!   TypeScript file (`.ts`, `.tsx`, `.mts`, `.cts`), so dropping one loses no
//!   rebuild.
//! - `Pending` grows with the number of distinct changed TypeScript paths in
//!   one burst, not with the number of events: every distinct path is kept.
//!
//! Because the notify callback cannot await or end the loop; a bounded queue
//! with a coalescing overflow keeps memory flat under a burst while still
//! rebuilding every distinct changed file.

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicBool, Ordering},
};

use tokio::sync::{Notify, mpsc};

/// The number of events the queue holds before overflow coalesces.
///
/// A rebuild is slow compared with a burst of writes (formatter, git
/// checkout); this bounds what waits while the loop is busy without making
/// the notify callback block.
pub(crate) const Capacity:usize = 64;

/// The coalescing slot for rebuild triggers that arrive while the queue is
/// full.
///
/// One slot is enough: triggers merge by path into a single `Modify(Data)`
/// event, so the loop rebuilds each distinct changed file once.
pub(crate) struct Pending {

	/// The coalesced trigger, if any.
	Slot:Mutex<Option<notify::Result<notify::Event>>>,

	/// Wakes the loop when the slot gains an event.
	Wake:Notify,
}

impl Pending {

	/// Create an empty slot.
	pub(crate) fn Fn() -> Arc<Self> {
		Arc::new(Self { Slot:Mutex::new(None), Wake:Notify::new() })
	}

	/// Merge one overflow event into the slot.
	pub(crate) fn Coalesce(&self, Result:notify::Result<notify::Event>) {
		let mut Slot = self.Slot.lock().unwrap();

		*Slot = match (Slot.take(), Result) {
			// Two triggers become one event carrying both paths: nothing a
			// rebuild depends on is dropped.
			(Some(Ok(mut Existing)), Ok(New))

				if Trigger(&Existing) && Trigger(&New) =>
			{
				for Path in New.paths {
					if !Existing.paths.contains(&Path) {
						Existing.paths.push(Path);
					}
				}

				Some(Ok(Existing))
			},

			// A trigger outranks a queued non-trigger or watcher error.
			(_, Ok(New)) if Trigger(&New) => Some(Ok(New)),

			// Empty slot: keep whatever arrived, errors included.
			(None, Incoming) => Some(Incoming),

			// A trigger is already pending and this event cannot rebuild
			// anything; the loop would ignore it anyway.
			(Some(Existing), _) => Some(Existing),
		};

		drop(Slot);

		self.Wake.notify_one();
	}

	/// Take the coalesced event, if one is waiting.
	pub(crate) fn Take(&self) -> Option<notify::Result<notify::Event>> {
		self.Slot.lock().unwrap().take()
	}

	/// Wait until `Coalesce` stores an event.
	pub(crate) async fn Wait(&self) { self.Wake.notified().await; }
}

/// Whether the loop would rebuild for this event: a `Modify(Data)` whose
/// paths include a TypeScript file (`.ts`, `.tsx`, `.mts` or `.cts`).
fn Trigger(Event:&notify::Event) -> bool {

	matches!(
		Event.kind,

		notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
	) && Event.paths.iter().any(|Path| {
		Path.extension()
			.and_then(|Each| Each.to_str())
			.is_some_and(|Each| matches!(Each, "ts" | "tsx" | "mts" | "cts"))
	})
}

/// The watcher's half of the event channel: the one thing the notify callback
/// runs.
pub struct Struct {

	/// The bounded event channel's sending half.
	Send:mpsc::Sender<notify::Result<notify::Event>>,

	/// Coalesces rebuild triggers that arrive while `Send` is full.
	Pending:Arc<Pending>,

	/// Wakes the loop so a failed delivery ends it instead of being waited
	/// out.
	Stop:Arc<Notify>,

	/// Set by the first failed delivery: the consumer is gone.
	Lost:Arc<AtomicBool>,
}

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

	/// Whether a delivery has failed: the consumer is gone.
	pub(crate) fn Lost(&self) -> bool { self.Lost.load(Ordering::SeqCst) }
}
