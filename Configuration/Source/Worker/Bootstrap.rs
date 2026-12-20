//! # Worker::Bootstrap: the wrapper a worker needs
//!
//! ## Contract
//!
//! - `Fn(<Kind>, <Entry>, <Scripts>) -> String`: returns the module or classic
//!   worker bootstrap program for `<Kind>`, importing `<Entry>` and running
//!   `<Scripts>`.
//! - `Shared(<Entry>) -> String`: returns the shared-worker handshake program
//!   for `<Entry>`.
//! - `MUST` choose the program by kind with one arm per `Kind::Enum` variant
//!   (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - Returns generated text only; does not read `<Entry>` or `<Scripts>`.
//! - The program text lives in `Rewrite/Programs/Worker/*.ts`; this module
//!   delegates to `Rewrite::Programs` and does not inline the entry.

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
