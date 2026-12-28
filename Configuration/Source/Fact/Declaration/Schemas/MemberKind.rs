//! # Fact::Declaration::Schemas::MemberKind: the member kind of one signature text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> &'static str`: `method` when the signature has a `(` before
//!   any `:` (or has `(` and no `:`), `property` otherwise.
//! - `MUST` treat a `:` before the first `(` as a property (mechanism: the
//!   position comparison).
//!
//! ## Limits
//!
//! - Reads the first `(` and first `:` only; a type literal containing `:`
//!   before a call signature is classified `property`.
//! - Does not parse the signature.

/// The member kind from its signature text.
pub fn Fn(Text:&str) -> &'static str {

	match (Text.find('('), Text.find(':')) {
		(Some(P), Some(C)) if P < C => "method",

		(Some(_), None) => "method",

		_ => "property",
	}
}
