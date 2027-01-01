//! # Compiler::Lifecycle::Run::Rebase::Resolved: resolve a relative specifier against a directory
//!
//! ## Contract
//!
//! - `Fn(Directory:&str, Specifier:&str) -> Option<String>`: joins the
//!   directory segments with the specifier segments, dropping empty and `.`
//!   segments, and returns `None` when `..` would climb above the workspace
//!   root.
//!
//! ## Limits
//!
//! - An empty result is `None` rather than the workspace root itself.

/// Resolve a relative specifier against a directory, refusing to climb above
/// the workspace root.
pub(super) fn Fn(Directory: &str, Specifier: &str) -> Option<String> {
	let mut Parts: Vec<&str> = Directory
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.collect();

	for Segment in Specifier.split('/') {
		match Segment {
			"" | "." => {},

			".." => {
				Parts.pop()?;
			},

			Other => {
				Parts.push(Other);
			},
		}
	}

	match Parts.is_empty() {
		true => None,

		false => Some(Parts.join("/")),
	}
}
