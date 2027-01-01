//! # Compiler::Lifecycle::Run::Rebase::Relative: the relative specifier from one path to another
//!
//! ## Contract
//!
//! - `Fn(From:&str, To:&str) -> String`: builds the relative path from `From`
//!   to `To`, using `..` per differing segment of `From`, and prefixes `./`
//!   when the result does not already start with `.`.
//!
//! ## Limits
//!
//! - The last segment of `To` is treated as a file name and never matched
//!   against `From`.

/// The relative specifier from `From` to `To`.
pub(super) fn Fn(From: &str, To: &str) -> String {
	let From_Parts: Vec<&str> =
		From.split('/').filter(|Each| !Each.is_empty()).collect();

	let To_Parts: Vec<&str> =
		To.split('/').filter(|Each| !Each.is_empty()).collect();

	let mut Shared = 0usize;

	while Shared < From_Parts.len()
		&& Shared + 1 < To_Parts.len()
		&& From_Parts[Shared] == To_Parts[Shared]
	{
		Shared += 1;
	}

	let mut Parts: Vec<&str> = Vec::new();

	for _ in Shared..From_Parts.len() {
		Parts.push("..");
	}

	for Each in &To_Parts[Shared..] {
		Parts.push(Each);
	}

	let Out = Parts.join("/");

	match Out.starts_with('.') {
		true => Out,

		false => format!("./{Out}"),
	}
}
