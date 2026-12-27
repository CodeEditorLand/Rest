//! # Fact::Declaration::Schemas::Collector::Interface: collect an interface declaration
//!
//! ## Contract
//!
//! - `Interface(&mut self, <Interface>)`: collects an interface declaration,
//!   its heritage names and its members.
//!
//! ## Limits
//!
//! - Heritage names are source slices of the type names only.

impl<'a> Struct<'a> {
	/// Collect an interface declaration and its members.
	pub(crate) fn Interface(&mut self, It:&TSInterfaceDeclaration<'a>) {
		let mut One = self.Base("interface", It.id.name.to_string(), It.span());

		One.Extends = It
			.extends
			.iter()
			.map(|Each| {
				self.Slice(
					Each.type_name.span().start,
					Each.type_name.span().end,
				)
			})
			.collect();

		for Each in &It.body.body {
			self.Push_Member(&mut One, Each.span());
		}

		self.Out.push(One);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::TSInterfaceDeclaration;
use Syntactic::TypeScript::Oxc::GetSpan;

use super::super::Struct;
