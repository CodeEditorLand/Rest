//! # Fact::Declaration::Schemas::Collector::Class: collect a class declaration
//!
//! ## Contract
//!
//! - `Class(&mut self, <Class>)`: collects a class declaration, its heritage
//!   and implemented names and its members.
//!
//! ## Limits
//!
//! - Heritage names are source slices of the expressions only.

impl<'a> SchemasCollectorRow<'a> {

	/// Collect a class declaration, its heritage and members.
	pub(crate) fn Class(&mut self, It:&Class<'a>) {
		let mut One = self.Base(
			"class",

			R!(It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			|> Default),

			It.span(),
		);

		match &It.heritage {
			Some(Heritage) => {
				One.Extends.push(self.Slice(
					Heritage.expression.span().start,

					Heritage.expression.span().end,
				));
			},

			None => {},
		}

		for Each in &It.implements {
			One.Extends.push(self.Slice(
				Each.expression.span().start,

				Each.expression.span().end,
			));
		}

		for Each in &It.body.body {
			self.Push_Member(&mut One, Each.span());
		}

		self.Out.push(One);
	}
}

use Syntactic::TypeScript::Oxc::{Ast::ast::Class, GetSpan};

use super::super::SchemasCollectorRow;
