//! # Schema::Inventory::Parse::Decl_Kind: reads the declared member kind of one exported namespace member
//!
//! ## Contract
//!
//! - `Fn(<Declaration>) -> &'static str`: the declared member kind of one
//!   exported `vscode.d.ts` namespace member: `function`, `property` (`const`
//!   whose type is not `Event`), `variable` (`let`/`var`), `event` (`const`
//!   whose type references `Event`), `interface`, `class`, `enum`, `type`,
//!   `namespace` or `other`.
//! - `MUST` reuse `Schema::Types::Parse::Is_Event` for the event classification
//!   so the inventory kind and the `SchemaTypes.Events` subset agree.
//!
//! ## Limits
//!
//! - Kind label only; the member name, documentation and counts stay in
//!   `Namespace_Members` and `Dts`.

/// Reads the declared member kind of one exported namespace member.
pub(crate) fn Fn(Declaration: &Declaration<'_>) -> &'static str {
	match Declaration {
		Declaration::FunctionDeclaration(_) => "function",

		Declaration::ClassDeclaration(_) => "class",

		Declaration::TSInterfaceDeclaration(_) => "interface",

		Declaration::TSEnumDeclaration(_) => "enum",

		Declaration::TSTypeAliasDeclaration(_) => "type",

		Declaration::TSNamespaceDeclaration(_) => "namespace",

		Declaration::VariableDeclaration(Variable) => {
			if Variable.kind != VariableDeclarationKind::Const {
				return "variable";
			}

			let Event = Variable
				.declarations
				.first()
				.and_then(|Each| Each.type_annotation.as_deref())
				.is_some_and(|Annotation| {
					crate::Schema::Types::Parse::Is_Event::Fn(
						&Annotation.type_annotation,
					)
				});

			match Event {
				true => "event",

				false => "property",
			}
		},

		_ => "other",
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Declaration,
	VariableDeclarationKind,
};
