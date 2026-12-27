//! # NLS::Replace::Format::Escape: the body of a single-quoted JavaScript literal
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> String`: the escaped body of a single-quoted JavaScript
//!   string literal, without its surrounding quotes, rendered through OXC's
//!   string-literal codegen so every character OXC escapes is escaped here too.
//!
//! ## Limits
//!
//! - The caller supplies the surrounding quotes; the result is not a complete
//!   expression by itself.

/// The escaped body of a single-quoted JavaScript string literal.
pub(crate) fn Fn(Value:&str) -> String {
	let mut Codegen =
		oxc_codegen::Codegen::new().with_options(oxc_codegen::CodegenOptions {
			single_quote:true,

			..oxc_codegen::CodegenOptions::default()
		});

	Codegen.print_string(Value);

	let Literal = Codegen.into_source_text();

	let Body = Literal
		.strip_prefix('\'')
		.and_then(|Each| Each.strip_suffix('\''))
		.map(str::to_string);

	Body.unwrap_or(Literal)
}
