//! # Model::Receipt: the journal entry one model run records
//!
//! ## Contract
//!
//! - `Fn(<Revision>, <Output>) -> Store::Workflow::Receipt::Type`: the receipt
//!   for one Rest model run; `Output` is hashed with
//!   `Projective::File::Digest_Of::Fn`, the first 12 hex characters form the id
//!   suffix, and the receipt carries `Element = "Rest"`, `Gate =
//!   "Rest/Test/Model"`, `Rule = "rest:model:emit"` and `Verdict =
//!   "projected"`.
//! - `MUST` derive the id from the revision and the digest of `Output`
//!   (mechanism: `format!("{Revision}:{Short}")`).
//! - Refuses a second gate name: the gate is stated once in this function
//!   (mechanism: single literal).
//!
//! ## Limits
//!
//! - Does not reject an empty `Output`: an empty string still hashes to a
//!   digest and yields a receipt.
//! - Does not hash the individual projection files; the caller supplies the
//!   canonical `file=sha256` list.
//!
//! Because: a projection run is a derivation like any other; the receipt
//! records what ran, on which revision, with every output digest.

/// The receipt for one Rest model run.
pub fn Fn(Revision: &str, Output: &str) -> Store::Workflow::Receipt::Type {
	let Digest = Projective::File::Digest_Of::Fn(Output);

	let Short: String = Digest.chars().take(12).collect();

	Store::Workflow::Receipt::Type {
		Element: String::from("Rest"),

		Gate: String::from("Rest/Test/Model"),

		ID: format!("{Revision}:{Short}"),

		Output: Digest,

		Revision: Revision.to_string(),

		Rule: String::from("rest:model:emit"),

		Verdict: String::from("projected"),
	}
}
