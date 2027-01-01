//! # Fact::Analysis::Match::Hit: one matched fact
//!
//! ## Contract
//!
//! - `MatchHit`: one matched fact: `ID` (fact kind), `Key`, `Line`, `Target`,
//!   `Service`, `Interface`, `Props`, `Call_Line` and `Symbol`.
//! - `MUST` carry the 1-based line of the key and of the call separately
//!   (mechanism: `Line` and `Call_Line`).
//!
//! ## Limits
//!
//! - `Symbol` is empty for a call hit; `Props` is empty for a variable
//!   declarator hit.
//! - `Target` is capped at 160 characters by its producer.

/// One matched fact: the kind, the literal key, the line, and for calls the
/// second argument text and the first service-shaped identifier in it.
pub struct MatchHit {
	/// The fact kind id that matched (`Commands`, `Channels`, ...).
	pub ID: String,

	/// The literal or resolved key at the declared argument position.
	pub Key: String,

	/// The 1-based line of the key.
	pub Line: u32,

	/// The second argument's source text, normalised and capped at 160 chars.
	pub Target: String,

	/// The first service-shaped identifier in `Target`, or empty.
	pub Service: String,

	/// The call's generic type arguments without angle brackets, or empty.
	pub Interface: String,

	/// The object-argument properties `(name, text)` when the argument is an
	/// object literal (string literal value, else the expression's source
	/// text).
	pub Props: Vec<(String, String)>,

	/// The line of the call itself (the key may be an object property on
	/// another line).
	pub Call_Line: u32,

	/// The binding identifier of a `VariableDeclarator` hit (empty for calls).
	pub Symbol: String,
}
