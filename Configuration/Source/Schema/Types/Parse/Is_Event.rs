//! # Schema::Types::Parse::Is_Event: whether a variable type is an `Event` reference (or a union/parenthesized form containing one)

/// Whether a variable type is an `Event` reference (or a
/// union/parenthesized form containing one).
pub(crate) fn Fn(Type: &TSType<'_>) -> bool {
	match Type {
		TSType::TSTypeReference(Reference) => {
			crate::Schema::Protocol::Signature::Type_Name::Fn(
				&Reference.type_name,
			)
			.as_deref()
				== Some("Event")
		},

		TSType::TSUnionType(Union) => Union.types.iter().any(Fn),

		TSType::TSParenthesizedType(Paren) => Fn(&Paren.type_annotation),

		_ => false,
	}
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		Declaration,
		Statement,
		TSModuleBlock,
		TSNamespaceDeclarationBody,
		TSType,
		VariableDeclaration,
		VariableDeclarationKind,
	},
};
use serde::{Deserialize, Serialize};
