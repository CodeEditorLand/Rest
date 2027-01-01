//! # Expose::Patch::Property: the property name of a member-call callee

/// The property name of a member-call callee, when it has one.
pub(super) fn Fn(Callee: &Expression) -> Option<String> {
	match Callee {
		Expression::StaticMemberExpression(Each) => {
			Some(Each.property.name.as_str().to_string())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
