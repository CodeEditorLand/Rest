//! # Compiler::Lifecycle::Watch::Delivery::Pending: the coalescing slot for overflow
//!
//! ## Contract
//!
//! - `Struct`: the coalescing slot for rebuild triggers that arrive while the
//!   queue is full: one slot for the coalesced trigger and the wake handle.
//!
//! ## Limits
//!
//! - One slot is enough: triggers merge by path into a single `Modify(Data)`
//!   event, so the loop rebuilds each distinct changed file once.

pub mod Coalesce;

pub mod Fn;

pub mod Take;

pub mod Wait;

/// The coalescing slot for rebuild triggers that arrive while the queue is
/// full.
///
/// One slot is enough: triggers merge by path into a single `Modify(Data)`
/// event, so the loop rebuilds each distinct changed file once.
pub(crate) struct Struct {

	/// The coalesced trigger, if any.
	Slot:Mutex<Option<notify::Result<notify::Event>>>,

	/// Wakes the loop when the slot gains an event.
	Wake:Notify,
}

use std::sync::Mutex;

use tokio::sync::Notify;
