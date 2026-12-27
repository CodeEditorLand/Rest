//! # Fact::Declaration::Schemas::Collector::Enum: collect an enum declaration
//!
//! ## Contract
//!
//! - `Enum(&mut self, <Enum>)`: collects an enum declaration and its members
//!   with kind `enum`.
//!
//! ## Limits
//!
//! - Each member's name is the text before `=` trimmed.

impl<'a> Struct<'a> {
	/// Collect an enum declaration and its members.
	pub(crate) fn Enum(&mut self, It:&TSEnumDeclaration<'a>) {
		let mut One = self.Base("enum", It.id.name.to_string(), It.span());

		for Each in &It.body.members {
			let Text = self.Slice(Each.span().start, Each.span().end);

			let Name = Text.split('=').next().unwrap_or("").trim().to_string();

			One.Members.push(Store::Contract::Schema::Member {
				Kind:String::from("enum"),

				Name,

				Signature:Text,
			});
		}

		self.Out.push(One);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::TSEnumDeclaration;
use Syntactic::TypeScript::Oxc::GetSpan;

use super::super::Struct;
