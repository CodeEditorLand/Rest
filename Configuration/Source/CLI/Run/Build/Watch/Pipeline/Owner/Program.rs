//! # CLI::Run::Build::Watch::Pipeline::Owner::Program: resolve a bare command name
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> String`: resolves a bare command name through `PATH` and
//!   `PATHEXT` so Windows finds `pnpm.cmd`; returns the name unchanged when no
//!   candidate exists or on non-Windows.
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

	let Some(Search) = std::env::var_os("PATH") else {
		return Name.to_string();
	};

	let Extensions = std::env::var("PATHEXT")
		.unwrap_or_else(|_| String::from(".COM;.EXE;.BAT;.CMD"));

	for Directory in std::env::split_paths(&Search) {
		for Extension in Extensions.split(';') {
			let Extension = Extension.trim();

			if Extension.is_empty() {
				continue;
			}

			let Candidate = Directory
				.join(format!("{Name}{}", Extension.to_ascii_lowercase()));

			if Candidate.is_file() {
				return Candidate.to_string_lossy().into_owned();
			}
		}
	}

	Name.to_string()
}
