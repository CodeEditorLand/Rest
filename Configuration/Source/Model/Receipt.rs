//! # Model::Receipt: the journal entry one model run records
//!
//! ## Contract
//!
//! - `Fn(<Revision>, <Output>) -> Store::Receipt::Type`: the receipt for one
//!   Rest model run; `Output` is hashed with `Projective::File::Digest_Of`, the
//!   first 12 hex characters form the id suffix, and the receipt carries
//!   `Element = "Rest"`, `Gate = "Rest/Test/Model"`, `Rule = "rest:model:emit"`
//!   and `Verdict = "projected"`.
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
pub fn Fn(Revision:&str, Output:&str) -> Store::Receipt::Type {

	let Digest = Projective::File::Digest_Of(Output);

	let Short:String = Digest.chars().take(12).collect();

	Store::Receipt::Type {
		Element:String::from("Rest"),

		Gate:String::from("Rest/Test/Model"),

		Id:format!("{Revision}:{Short}"),

		Output:Digest,

		Revision:Revision.to_string(),

		Rule:String::from("rest:model:emit"),

		Verdict:String::from("projected"),
	}
}
