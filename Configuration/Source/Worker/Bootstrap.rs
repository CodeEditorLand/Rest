//! # Worker::Bootstrap: the wrapper a worker needs
//!
//! ## What this is
//!
//! The code prepended to a worker: the polyfills for its context, the
//! scripts the caller asked for, the entry point, and - for a shared worker
//! - the port handshake. The programs live in `Rewrite/Programs/Worker/*.ts`.
//!
//! ## Why it exists
//!
//! A worker file cannot rely on `globalThis`, `MessageChannel` or
//! `MessagePort` in every host, and VS Code's workers expect the classic
//! globals. The wrapper is generated text, so it is one function of the
//! kind, the entry and the scripts.
//!
//! ## What it refuses
//!
//! - A second polyfill set: `Module` and `Classic` each have one, and the
//!   shared handshake reuses the classic set.
//! - An entry outside the worker: the entry is imported or `importScripts`ed by
//!   name, never inlined.
//! - A silent kind: the match has one arm per kind.

use crate::Worker::Kind;

/// Generate the bootstrap for one worker.
pub fn Fn(Kind:&Kind::Enum, Entry:&str, Scripts:&[String]) -> String {
	match Kind {
		Kind::Enum::Module => {
			crate::Rewrite::Programs::Worker_Module_Bootstrap(Entry, Scripts)
		},

		Kind::Enum::Classic => {
			crate::Rewrite::Programs::Worker_Classic_Bootstrap(Entry, Scripts)
		},
	}
}

/// The shared-worker handshake, over the classic wrapper.
pub fn Shared(Entry:&str) -> String {
	crate::Rewrite::Programs::Worker_Shared_Bootstrap(Entry)
}
