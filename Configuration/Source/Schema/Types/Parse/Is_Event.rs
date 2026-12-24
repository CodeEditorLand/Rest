//! # Schema::Types::Parse::Is_Event


	/// Whether a variable type is an `Event` reference (or a
	/// union/parenthesized form containing one).
	pub(crate) fn Fn(Type:&TSType<'_>) -> bool {
		match Type {
			TSType::TSTypeReference(Reference) => {
				crate::Schema::Protocol::Signature::Type_Name::Fn(&Reference.type_name)
					.as_deref()
					== Some("Event")
			},

			TSType::TSUnionType(Union) => Union.types.iter().any(Fn),

			TSType::TSParenthesizedType(Paren) => {
				Fn(&Paren.type_annotation)
			},

			_ => false,
		}
	}

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSType;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast::ast::VariableDeclarationKind;
use serde::Deserialize;
use serde::Serialize;
