//! # NLS::Replace::Format::Escape: escape a single-quoted string literal
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: escapes backslashes, single quotes and line
//!   terminators for a single-quoted JavaScript string literal.
//!
//! ## Limits
//!
//! - Other characters are emitted unchanged.

/// Escape a value for a single-quoted JavaScript string literal.
pub(crate) fn Fn(Value:&str) -> String {

	let mut Out = Hosted::Text::Builder::Struct::New();

	for Each in Value.chars() {
		match Each {
			'\\' => {
				Out.Text("\\\\");
			},

			'\'' => {
				Out.Text("\\'");
			},

			'\n' => {
				Out.Text("\\n");
			},

			'\r' => {
				Out.Text("\\r");
			},

			'\t' => {
				Out.Text("\\t");
			},

			'\u{2028}' => {
				Out.Text("\\u2028");
			},

			'\u{2029}' => {
				Out.Text("\\u2029");
			},

			_ => {
				Out.Char(Each);
			},
		}
	}

	Out.Finish()
}
