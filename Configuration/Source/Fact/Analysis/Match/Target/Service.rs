//! # Fact::Analysis::Match::Target::Service: the handler's service-shaped identifier
//!
//! ## Contract
//!
//! - `Fn(&str) -> String`: the first identifier that looks like a service
//!   interface (`I[A-Z]...`) in the handler text, or empty.
//! - `MUST` only start a match at a word boundary, so an identifier inside
//!   another identifier is never returned.
//!
//! ## Limits
//!
//! - Matches the naming convention in the text; it does not resolve the
//!   identifier against declared services.

/// The first identifier that looks like a service interface (`I[A-Z]...`) in
/// the handler text, or empty.
pub fn Fn(Target:&str) -> String {
	let Chars:Vec<char> = Target.chars().collect();

	let mut I = 0;

	while I < Chars.len() {
		let C = Chars[I];

		let Boundary =
			I == 0 || !(Chars[I - 1].is_alphanumeric() || Chars[I - 1] == '_');

		if C == 'I'
			&& Boundary
			&& I + 1 < Chars.len()
			&& Chars[I + 1].is_ascii_uppercase()
		{
			let mut J = I + 1;

			while J < Chars.len()
				&& (Chars[J].is_alphanumeric() || Chars[J] == '_')
			{
				J += 1;
			}

			return Chars[I..J].iter().collect();
		}

		I += 1;
	}

	String::new()
}
