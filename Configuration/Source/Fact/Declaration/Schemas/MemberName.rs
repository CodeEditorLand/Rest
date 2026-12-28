//! # Fact::Declaration::Schemas::MemberName: the member name of one signature text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: the leading identifier characters (alphanumeric,
//!   `_` or `$`) before `(`, `:`, `?`, `<` or a space.
//! - Refuses nothing: a text with no leading identifier answers an empty
//!   string.
//!
//! ## Limits
//!
//! - Reads one identifier only; a quoted or computed member name answers an
//!   empty string.
//! - Does not trim the text first.

/// The member name: the leading identifier before `(`, `:`, `?`, `<` or space.
pub fn Fn(Text:&str) -> String {

	Text.chars()
		.take_while(|Each| {
			Each.is_alphanumeric() || *Each == '_' || *Each == '$'
		})
		.collect()
}
