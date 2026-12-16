//! # Worker::Kind: the context a worker runs in
//!
//! ## What this is
//!
//! The two worker contexts: a classic worker, loaded with `importScripts`,
//! and a module worker, loaded with `import`.
//!
//! ## Why it exists
//!
//! The bootstrap's shape depends on the context, and so does the file name a
//! shared worker is recognised by. One enum is the only spelling of the
//! distinction.
//!
//! ## What it refuses
//!
//! - A third kind: the browser has two, and a shared worker is a classic worker
//!   with a port handshake, which `Bootstrap` adds by name.
//! - An implicit default: `Module` is the default, and it is stated.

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
