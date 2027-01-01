//! # Worker::Kind: the context a worker runs in
//!
//! ## Contract
//!
//! - `WorkerKindEnum`: `Classic` (loaded with `importScripts`) or `Module` (ES modules,
//!   the `#[default]`).
//! - `As_str(&self) -> &'static str`: `"classic"` for `Classic`, `"module"` for
//!   `Module`.
//! - `MUST NOT` add a third kind: the browser has two, and a shared worker is a
//!   classic worker with a port handshake (mechanism: two-variant enum).
//!
//! ## Limits
//!
//! - Does not choose the kind for a worker; `Detect` chooses from the file name
//!   and `Configuration::Stage::Worker::StageWorker`.
//! - `As_str` is the only serialisation; no parser is provided here.

pub mod As_str;

/// The context a worker runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkerKindEnum {

	/// A classic worker (`importScripts`).
	Classic,

	/// A module worker (ES modules); the default.
	#[default]
	Module,
}
