//! # Schema::Protocol::Parse::Shape_Heritage: extracts the `extends` heritage interface names of one interface declaration

/// Extracts the `extends` heritage interface names of one interface
/// declaration.
pub fn Fn(Interface: &TSInterfaceDeclaration<'_>, Text: &str) -> Vec<String> {
	Interface
		.extends
		.iter()
		.map(|Each| {
			let Span = Each.type_name.span();

			Text[Span.start as usize..Span.end as usize].trim().to_string()
		})
		.collect()
}

use Syntactic::TypeScript::Oxc::{Ast::ast::TSInterfaceDeclaration, GetSpan};
