//! # Template: Rest's local lexeme
//!
//! ## Contract
//!
//! - `L! { local R }`: declares Rest's local `T!` lexeme inheriting the shared
//!   Factory lexicon; no crate-specific shapes are declared.
//!
//! ## Limits
//!
//! - Does not add or override a lexeme: an unknown lexeme falls back to the
//!   shared Factory lexicon.

L! {
	local R
}

use Lexeme::L;
