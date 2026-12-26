//! # Prerequisite::Proposal::Proposal: the proposal a file name declares
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<String>`: the proposal a file name declares, when it
//!   declares one.
//! - Refuses a file name that does not match `vscode.proposed.<name>.d.ts` with
//!   an alphanumeric `<name>`: it is ignored (mechanism: `Option`).
//!
//! ## Limits
//!
//! - Names come from file names only.

/// The proposal a file name declares, when it declares one.
///
/// `vscode.proposed.<name>.d.ts` is the identity upstream uses; a name is
/// letters and digits, and nothing else counts.
pub(super) fn Fn(Name:&str) -> Option<String> {

	let Rest = Name.strip_prefix("vscode.proposed.")?;

	let Rest = Rest.strip_suffix(".d.ts")?;

	match Rest.is_empty() {
		true => None,

		false => {
			match Rest.chars().all(|Each| Each.is_ascii_alphanumeric()) {
				true => Some(Rest.to_string()),

				false => None,
			}
		},
	}
}
