//! # Fact::Member::StateFamilies::Collector::ImplVisit: record const state enums
//!
//! ## Contract
//!
//! - `Visit::visit_ts_enum_declaration`: records a const enum whose name has a
//!   state suffix, with its members, line and name.
//!
//! ## Limits
//!
//! - Only const enums with a state suffix are recorded.

impl<'a> Visit<'a> for Collector<'a> {
	/// Record a const enum whose name has a state suffix.
	fn visit_ts_enum_declaration(&mut self, It:&TSEnumDeclaration<'a>) {
		let Name = It.id.name.as_str();

		if It.r#const && Wanted::Fn(Name) {
			let Members:Vec<String> = It
				.body
				.members
				.iter()
				.map(|Each| {
					self.Slice(Each.span().start, Each.span().end)
						.split('=')
						.next()
						.unwrap_or("")
						.trim()
						.trim_end_matches(',')
						.trim()
						.to_string()
				})
				.filter(|Each| !Each.is_empty())
				.collect();

			self.Out.push(Store::Lifecycle::StateFamily::Type {
				Line:self.Line(It.span.start),

				Members,

				Module:String::new(),

				Name:Name.to_string(),
			});
		}

		walk::walk_ts_enum_declaration(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::TSEnumDeclaration;
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;

use super::{super::Wanted, Struct as Collector};
