//! # Configuration::PrivateField: the private-field options
//!
//! ## What this is
//!
//! The prefix a converted private field carries and whether the original
//! identifier is preserved in a comment.
//!
//! ## Why it exists
//!
//! `PrivateField::Fn` is a lexical pass, so its only choices are the prefix
//! and the comment. Stating them here keeps the pass a pure function of its
//! source and its options.
//!
//! ## What it refuses
//!
//! - An empty prefix: `Fn` keeps `__` when the configured prefix is empty,
//!   because an empty prefix would turn `#x` into `x`.
//! - A silent rename of an external contract: only identifiers that start
//!   with `#` are touched.

/// The private-field options.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The prefix a converted private field carries.
	pub Prefix:String,

	/// Preserve the original identifier in a comment.
	pub PreserveComments:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Prefix:"__".to_string(),

			PreserveComments:true,
		}
	}
}

impl Struct {
	/// The options a private-field pass starts from.
	pub fn Fn() -> Self {
		Self::default()
	}
}
