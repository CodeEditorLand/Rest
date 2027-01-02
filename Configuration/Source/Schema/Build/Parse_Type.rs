//! # Schema::Build::Parse_Type: parses one type text into an OXC type node through the shared `Syntactic::TypeScript::Parse::Type` boundary

/// Parses one type text into an OXC type node through the shared
/// `Syntactic::TypeScript::Parse::Type` boundary.
pub(crate) fn Fn<'a>(
	Text: &str,

	Allocator: &'a Allocator,
) -> Result<TSType<'a>, String> {
	match Syntactic::TypeScript::Parse::Type::Fn(Allocator, Text) {
		Ok(Type) => Ok(Type),

		Err(Diagnostics) => {
			Err(Diagnostics
				.first()
				.map(|Each| Each.Body.Message.clone())
				.unwrap_or_else(|| format!("invalid type `{Text}`")))
		},
	}
}

use Syntactic::TypeScript::Oxc::{Allocator, Ast::ast::TSType};
