//! # CLI::Run::Build::Watch::Pipeline::Owner::Program: resolve a bare command name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> String`: delegates to the shared
//!   `Hosted::Environment::Toolchain::Search::Program` on Windows so a bare
//!   command name resolves through `PATH` and `PATHEXT` (`pnpm.cmd`); returns
//!   the name unchanged when no candidate exists or on non-Windows.
//!
//! ## Limits
//!
//! - A missing `PATH` returns the name unchanged.

/// Resolve a bare command name through `PATH` and `PATHEXT` so Windows finds
/// `pnpm.cmd`; `std::process::Command` cannot launch a bare `.cmd` name.
pub(crate) fn Fn(Name:&str) -> String {

	if cfg!(not(windows)) {
		return Name.to_string();
	}

	Hosted::Environment::Toolchain::Search::Program(Name)
}
