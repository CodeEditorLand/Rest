//! # Fact::Declaration::Commands::Collector::Resolve_ID: resolve a command id expression
//!
//! ## Contract
//!
//! - `Resolve_Expression(&self, &Expression) -> Option<String>`: a string
//!   literal, an identifier through the file-local then cross-file constant
//!   table, or a static member `Object.Property` through the cross-file table.
//! - `Resolve_Argument(&self, &Argument) -> Option<String>`: the same, plus an
//!   object literal's `id` property.
//!
//! ## Limits
//!
//! - No general constant evaluation: only literals, identifiers, static members
//!   and object `id` properties resolve.

impl<'a, 'e> CommandsCollectorRow<'a, 'e> {
	/// Resolve an identifier through the file-local then cross-file table.
	pub(super) fn Resolve_Name(&self, Name: &str) -> Option<String> {
		self.Consts.get(Name).or_else(|| self.Enums.get(Name)).cloned()
	}

	/// Resolve a static member `Object.Property` through the cross-file table.
	pub(super) fn Resolve_Static_Member(
		&self,

		One: &StaticMemberExpression<'_>,
	) -> Option<String> {
		let Object = match &One.object {
			Expression::Identifier(Ident) => Ident.name.as_str(),

			_ => return None,
		};

		self.Enums
			.get(&format!("{Object}.{}", One.property.name.as_str()))
			.cloned()
	}

	/// Resolve an expression to a command id.
	pub(super) fn Resolve_Expression(
		&self,

		Expr: &Expression<'_>,
	) -> Option<String> {
		match Expr {
			Expression::StringLiteral(One) => {
				One.value.as_str().map(str::to_string)
			},

			Expression::Identifier(One) => self.Resolve_Name(One.name.as_str()),

			Expression::StaticMemberExpression(One) => {
				self.Resolve_Static_Member(One)
			},

			Expression::TSAsExpression(One) => {
				self.Resolve_Expression(&One.expression)
			},

			Expression::ParenthesizedExpression(One) => {
				self.Resolve_Expression(&One.expression)
			},

			_ => None,
		}
	}

	/// Resolve a call or constructor argument to a command id.
	pub(super) fn Resolve_Argument(
		&self,

		Arg: &Argument<'_>,
	) -> Option<String> {
		match Arg {
			Argument::StringLiteral(One) => {
				One.value.as_str().map(str::to_string)
			},

			Argument::Identifier(One) => self.Resolve_Name(One.name.as_str()),

			Argument::StaticMemberExpression(One) => {
				self.Resolve_Static_Member(One)
			},

			Argument::ObjectExpression(One) => self.Resolve_Object_ID(One),

			Argument::TSAsExpression(One) => {
				self.Resolve_Expression(&One.expression)
			},

			Argument::ParenthesizedExpression(One) => {
				self.Resolve_Expression(&One.expression)
			},

			_ => None,
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	Expression,
	StaticMemberExpression,
};

use super::CommandsCollectorRow;
