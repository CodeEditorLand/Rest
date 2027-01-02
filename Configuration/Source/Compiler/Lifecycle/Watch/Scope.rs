//! # Compiler::Lifecycle::Watch::Scope: one shared Hosted::Watch::Session::Session plus its wake signal
//!
//! ## Contract
//!
//! - `WatchScopeRow`: the single watch scope shared between the event producer
//!   (the notify callback or the polling task) and `Loop`: one
//!   `Hosted::Watch::Session::Session` behind a poison-recovering mutex plus a
//!   `tokio::sync::Notify` wake signal.
//! - `New(Options) -> Struct`: opens an empty shared `Hosted::Watch::Session::Session`
//!   over `Hosted::Debounce::Options::Options`.
//! - `Submit(Event) -> Submit_Outcome`: forwards one `Hosted::Watch::Event::Event` to
//!   the shared session and wakes `Loop` when the event was `Accepted` or
//!   `Coalesced`; the session's outcome is returned unchanged.
//! - `Dispose() -> Dispose_Outcome`: permanently closes the shared session and
//!   wakes `Loop` so a disposed scope ends the watcher; later submissions
//!   return `Closed`.
//! - `Is_Closed() -> bool`, `Wake() -> Arc<Notify>` and `Lock() ->
//!   MutexGuard<'_, Session>`: loop-side views of the one shared session; the
//!   lock is never held across an await.
//! - `MUST NOT` own a second pending map, coalescer or timer: pending work,
//!   per-path coalescing, bounded capacity and generations belong to
//!   `Hosted::Watch::Session::Session` (`Hosted::Debounce::Coalescer::Coalescer`), and ticks belong
//!   to `Loop`'s `Hosted::Debounce::Timer::Timer`.
//!
//! ## Limits
//!
//! - The scope is a handle, not an actor: producers call `Submit` synchronously
//!   and the caller owns the timer and the rebuild loop.
//! - `Submit` wakes `Loop` only for `Accepted` and `Coalesced`; `Ignored`,
//!   `Full` and `Closed` leave the session unchanged and do not wake it.

use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::Notify;
use Hosted::{
	Debounce::{Dispose_Outcome::Dispose_Outcome, Options::Options},
	Watch::{Event::Event, Session::Session, Submit_Outcome::Submit_Outcome},
};

/// The shared watch scope: one Hosted session plus its wake signal.
#[derive(Clone)]
pub(crate) struct WatchScopeRow {
	/// The single owner of pending watch work.
	Session: Arc<Mutex<Session>>,

	/// Wakes the rebuild loop when the session changes or closes.
	Wake: Arc<Notify>,
}

impl WatchScopeRow {
	/// Opens an empty shared scope over `Options`.
	pub(crate) fn New(Options: Options) -> Self {
		Self {
			Session: Arc::new(Mutex::new(Session::New(Options))),

			Wake: Arc::new(Notify::new()),
		}
	}

	/// Submits one watch event to the shared session and wakes the loop when
	/// the event was accepted or coalesced.
	pub(crate) fn Submit(&self, Event: Event) -> Submit_Outcome {
		let Outcome = self.Lock().Submit(Event);

		if matches!(
			Outcome,
			Submit_Outcome::Accepted | Submit_Outcome::Coalesced
		) {
			self.Wake.notify_one();
		}

		Outcome
	}

	/// Permanently closes the shared session and wakes the loop.
	pub(crate) fn Dispose(&self) -> Dispose_Outcome {
		let Outcome = self.Lock().Dispose();

		self.Wake.notify_one();

		Outcome
	}

	/// Whether the shared session has been disposed.
	pub(crate) fn Is_Closed(&self) -> bool { self.Lock().Is_Closed() }

	/// The shared wake handle.
	pub(crate) fn Wake(&self) -> Arc<Notify> { Arc::clone(&self.Wake) }

	/// Locks the shared session; a poisoned lock is recovered through
	/// `Hosted::Poison::Recover::Fn`.
	pub(crate) fn Lock(&self) -> MutexGuard<'_, Session> {
		self.Session.lock().unwrap_or_else(Hosted::Poison::Recover::Fn)
	}
}

#[cfg(test)]
mod Tests {
	use std::{path::PathBuf, time::Duration};

	use Hosted::{
		Debounce::Options::Options,
		Watch::{Event::Event, Kind::Kind, Submit_Outcome::Submit_Outcome, Tick_Outcome::Tick_Outcome},
	};

	/// Capacity drops the newest path without evicting pending paths; a
	/// repeated path coalesces to the latest kind.
	#[test]
	fn Shared_Scope_Delegates_Coalescing_And_Capacity() {
		let Scope = super::WatchScopeRow::New(Options::New(Duration::ZERO, 2));

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("A.ts"),
				Kind: Kind::Create,
			}),
			Submit_Outcome::Accepted
		);

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("A.ts"),
				Kind: Kind::Modify,
			}),
			Submit_Outcome::Coalesced
		);

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("B.ts"),
				Kind: Kind::Modify,
			}),
			Submit_Outcome::Accepted
		);

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("C.ts"),
				Kind: Kind::Modify,
			}),
			Submit_Outcome::Full
		);

		let mut Session = Scope.Lock();

		assert_eq!(
			Session.Pending(),
			2,
			"capacity drops the newest path without eviction"
		);

		let Generation = Session.Generation();

		let Events = match Session.Tick(Generation) {
			Tick_Outcome::Ready { Events } => Events,

			Other => panic!("expected ready events, got {Other:?}"),
		};

		assert_eq!(
			Events,
			vec![
				Event { Path: PathBuf::from("A.ts"), Kind: Kind::Modify },
				Event { Path: PathBuf::from("B.ts"), Kind: Kind::Modify },
			],
			"latest kind wins per path and the newest path is dropped at capacity"
		);

		drop(Session);

		Scope.Dispose();

		assert!(Scope.Is_Closed());

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("A.ts"),
				Kind: Kind::Modify,
			}),
			Submit_Outcome::Closed
		);
	}

	/// The shared session applies the shared default skip predicate before
	/// admitting work, so build and metadata segments never enter the pending
	/// map.
	#[test]
	fn Shared_Scope_Ignores_Default_Skip_Segments() {
		let Scope = super::WatchScopeRow::New(Options::New(Duration::ZERO, 4));

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("node_modules/A.ts"),
				Kind: Kind::Modify,
			}),
			Submit_Outcome::Ignored
		);

		assert_eq!(
			Scope.Submit(Event {
				Path: PathBuf::from("dist/B.ts"),
				Kind: Kind::Create,
			}),
			Submit_Outcome::Ignored
		);

		assert_eq!(Scope.Lock().Pending(), 0);
	}
}
