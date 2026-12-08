//! # Compiler::Run::Diagnostic: one file that failed to build
//!
//! ## What this is
//!
//! The file, the cause, and whether the failure was a read rather than a
//! compile - the answer to "what does this source compile to".
//!
//! ## What it refuses
//!
//! - A failure without its file: `File` and `Cause` travel together, so a
//!   diagnostic cannot be reported against no file.
//! - A read error passed off as a compile error: `Read` distinguishes them.

/// One file that did not build.
///
/// ## Why it exists
///
/// A failed file is data, not a malfunction: the user asked what their source
/// compiles to and this is the answer. Carrying the file and the cause in one
/// value lets a caller report it without re-deriving either.
#[derive(Clone, Debug)]
pub struct Struct {
	/// The file that failed.
	pub File:String,

	/// Why it failed.
	pub Cause:String,

	/// Whether the file could not be read, rather than not compiled.
	pub Read:bool,
}

impl std::fmt::Display for Struct {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self.Read {
			true => {
				write!(
					Formatter,
					"Failed to read {}: {}",
					self.File, self.Cause
				)
			},

			false => {
				write!(Formatter, "{}: {}", self.File, self.Cause)
			},
		}
	}
}
