//! # Fact::Member::Enums::Collector::ImplVisit: collect string-valued enum members
//!
//! ## Contract
//!
//! - `Visit::visit_ts_enum_declaration`: records each member whose initializer
//!   is a string literal as `(Enum.Member, value)`.
//!
//! ## Limits
//!
//! - Numeric and computed initializers are skipped.

impl<'a> Visit<'a> for Collector {
	fn visit_ts_enum_declaration(&mut self, It:&TSEnumDeclaration<'a>) {
		let Enum_Name = It.id.name.as_str();

		for Member in &It.body.members {
			let Some(Expression::StringLiteral(Lit)) = &Member.initializer
			else {
				continue;
			};

			let Value = R!(Let_Some(Lit.value.as_str(), Value, {
				continue;
			}));

			let Name = match &Member.id {
				TSEnumMemberName::Identifier(Ident) => Ident.name.as_str(),

				TSEnumMemberName::String(Lit) => {
					R!(Take_Some_Or(Lit.value.as_str(), Each, continue))
				},

				_ => continue,
			};

			self.Out.push((format!("{Enum_Name}.{Name}"), Value.to_string()));
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, TSEnumDeclaration, TSEnumMemberName};
use Syntactic::TypeScript::Traverse::Visit;

use super::Struct as Collector;
