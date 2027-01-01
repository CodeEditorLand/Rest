//! # Compiler::Lifecycle::Run::Diagnostic::ImplDisplay: render one failed file
//!
//! ## Contract
//!
//! - `Display`: prints `Failed to read {file}: {cause}` when `Read`, otherwise
//!   `{file}: {cause}`.
//! - Refuses a read error passed off as a compile error: `Read` selects the
//!   message prefix (mechanism: `match self.Read`).
//!
//! ## Limits
//!
//! - It carries no source location or stage detail beyond `Read`.

impl std::fmt::Display for RunDiagnostic {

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

use super::RunDiagnostic;
