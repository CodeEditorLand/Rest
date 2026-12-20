//! # Worker::Kind: the context a worker runs in
//!
//! ## Contract
//!
//! - `Enum`: `Classic` (loaded with `importScripts`) or `Module` (ES modules,
//!   the `#[default]`).
//! - `As_str(&self) -> &'static str`: `"classic"` for `Classic`, `"module"` for
//!   `Module`.
//! - `MUST NOT` add a third kind: the browser has two, and a shared worker is a
//!   classic worker with a port handshake (mechanism: two-variant enum).
//!
//! ## Limits
//!
//! - Does not choose the kind for a worker; `Detect` chooses from the file name
//!   and `Configuration::Worker::Struct`.
//! - `As_str` is the only serialisation; no parser is provided here.

/// The context a worker runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Enum {

	/// A classic worker (`importScripts`).
	Classic,

	/// A module worker (ES modules); the default.
	#[default]
	Module,
}

impl Enum {

	/// The lowercase identifier this kind serialises as.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::Classic => "classic",

			Enum::Module => "module",
		}
	}
}
