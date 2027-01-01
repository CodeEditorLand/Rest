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
//! - The program text lives in `Rewrite/Program/Worker/*.ts`; this module
//!   delegates to `Rewrite::Shapes::Program` and does not inline the entry.

pub mod Shared;

/// Generate the bootstrap for one worker.
pub fn Fn(
	Kind: &Kind::WorkerKindEnum,

	Entry: &str,

	Scripts: &[String],
) -> String {
	match Kind {
		Kind::WorkerKindEnum::Module => {
			crate::Rewrite::Shapes::Program::Worker::Worker_Module_Bootstrap::Fn(Entry, Scripts)
		},

		Kind::WorkerKindEnum::Classic => {
			crate::Rewrite::Shapes::Program::Worker::Worker_Classic_Bootstrap::Fn(Entry, Scripts)
		},
	}
}

use crate::Worker::Kind;
