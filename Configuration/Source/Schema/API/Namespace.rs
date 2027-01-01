//! # Schema::API::Namespace: one namespace declaration
//!
//! ## Contract
//!
//! - `Fn(<Namespace>, <Text>, <Out>)`: reads the exact namespace name and
//!   delegates its body to `Namespace_Body::Fn` with that name.
//!
//! ## Limits
//!
//! - Pure AST walk: no errors or refusals.

/// Reads one namespace declaration and walks its body.
pub fn Fn(
	Namespace:&TSNamespaceDeclaration<'_>,

	Text:&str,

	Out:&mut Vec<SchemaAPI>,
) {

	crate::Schema::API::Namespace_Body::Fn(
		&Namespace.id.name.to_string(),

		&Namespace.body,

		Text,

		Out,
	);
}

use Syntactic::TypeScript::Oxc::Ast::ast::TSNamespaceDeclaration;

use crate::Schema::API::SchemaAPI;
