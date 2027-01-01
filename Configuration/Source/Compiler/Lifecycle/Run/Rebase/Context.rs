//! # Compiler::Lifecycle::Run::Rebase::Context: the relocation a single parse rewrites specifiers for
//!
//! ## Contract
//!
//! - `Struct { File, Root, Destination }`: the compiled file, the input root
//!   and the output destination the rebase rewrites relative specifiers for.
//! - `Fn(File, Root, Destination) -> Struct`: borrows the three inputs for the
//!   single-parse compile path.
//!
//! ## Limits
//!
//! - Borrowed only: the single-parse path copies neither the file path, the
//!   root nor the destination.

use std::path::Path;

/// The file, root and destination a single-parse rebase rewrites for.
#[derive(Clone, Copy)]
pub struct RebaseContextRow<'a> {
	/// The compiled source file.
	pub File: &'a str,

	/// The input root the output tree mirrors.
	pub Root: &'a str,

	/// The output file the compiled module is relocated to.
	pub Destination: &'a Path,
}

/// Borrow the rebase inputs for one single-parse compile.
pub fn Fn<'a>(
	File: &'a str,

	Root: &'a str,

	Destination: &'a Path,
) -> RebaseContextRow<'a> {
	RebaseContextRow { File, Root, Destination }
}
