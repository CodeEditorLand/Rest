//! # Model::Receipt: the journal entry one model run records
//!
//! ## What this is
//!
//! The receipt for one Rest model run: `Output` is the canonical
//! `file=sha256` list of every projection the run wrote, and the receipt
//! stores its digest under a short id.
//!
//! ## Why it exists
//!
//! A projection run is a derivation like any other: what ran, on which
//! revision, with every output digest, recorded as a `Receipt` row and
//! projected to `Model/Receipts.md`.
//!
//! ## What it refuses
//!
//! - A receipt without an output: the digest is the identity, and the id is
//!   derived from it.
//! - A second gate name: the gate that decides the receipt is stated once.

/// The receipt for one Rest model run.
pub fn Fn(Revision:&str, Output:&str) -> Store::Receipt::Type {
	let Digest = Store::Model::Digest_Of(Output);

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
