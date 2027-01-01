//! # Compiler::Lifecycle::Run::Diagnostic: one file that failed to build
//!
//! ## Contract
//!
//! - `Struct { File, Cause, Read }`: the file, the cause and whether the
//!   failure was a read rather than a compile.
//! - `Display` prints `Failed to read {file}: {cause}` when `Read`, otherwise
//!   `{file}: {cause}`.
//! - Refuses a failure without its file: `File` and `Cause` travel together in
//!   one value (mechanism: struct).
//! - Refuses a read error passed off as a compile error: `Read` selects the
//!   message prefix (mechanism: `match self.Read`).
//!
//! ## Limits
//!
//! - It carries no source location or stage detail beyond `Read`.

#[path = "Diagnostic/ImplDisplay.rs"]
pub mod ImplDisplay;

/// One file that did not build: the file, its cause, and whether the read
/// failed.
#[derive(Clone, Debug)]
pub struct RunDiagnostic {
	/// The file that failed.
	pub File: String,

	/// Why it failed.
	pub Cause: String,

	/// Whether the file could not be read, rather than not compiled.
	pub Read: bool,
}
