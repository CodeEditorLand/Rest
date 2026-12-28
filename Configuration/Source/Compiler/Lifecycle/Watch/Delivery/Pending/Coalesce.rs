//! # Compiler::Lifecycle::Watch::Delivery::Pending::Coalesce: merge one overflow event
//!
//! ## Contract
//!
//! - `Coalesce(&self, <Result>)`: merges one overflow event into the slot,
//!   merging two trigger events' paths into the first event and letting a
//!   trigger outrank a queued non-trigger, then wakes the loop.
//!
//! ## Limits
//!
//! - A trigger already pending keeps its place when the new event cannot
//!   rebuild anything.

impl Pending {

	/// Merge one overflow event into the slot.
	pub(crate) fn Coalesce(&self, Result:notify::Result<notify::Event>) {
		let mut Slot =
			self.Slot.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

		*Slot = match (Slot.take(), Result) {
			// Two triggers become one event carrying both paths: nothing a
			// rebuild depends on is dropped.
			(Some(Ok(mut Existing)), Ok(New))

				if Trigger::Fn(&Existing) && Trigger::Fn(&New) =>
			{
				for Path in New.paths {
					if !Existing.paths.contains(&Path) {
						Existing.paths.push(Path);
					}
				}

				Some(Ok(Existing))
			},

			// A trigger outranks a queued non-trigger or watcher error.
			(_, Ok(New)) if Trigger::Fn(&New) => Some(Ok(New)),

			// Empty slot: keep whatever arrived, errors included.
			(None, Incoming) => Some(Incoming),

			// A trigger is already pending and this event cannot rebuild
			// anything; the loop would ignore it anyway.
			(Some(Existing), _) => Some(Existing),
		};

		drop(Slot);

		self.Wake.notify_one();
	}
}

use super::{super::Trigger, Struct as Pending};
