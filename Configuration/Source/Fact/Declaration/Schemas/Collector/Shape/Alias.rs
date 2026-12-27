//! # Fact::Declaration::Schemas::Collector::Alias: collect a type alias declaration
//!
//! ## Contract
//!
//! - `Alias(&mut self, <Alias>)`: collects a type alias as a one-member schema
//!   with kind `alias` and its holes.
//!
//! ## Limits
//!
//! - The alias type text is the source slice collapsed to one line.

impl<'a> Struct<'a> {
	/// Collect a type alias as a one-member schema.
	pub(crate) fn Alias(&mut self, It:&TSTypeAliasDeclaration<'a>) {
		let mut One = self.Base("type", It.id.name.to_string(), It.span());

		let Text = self.Slice(
			It.type_annotation.span().start,
			It.type_annotation.span().end,
		);

		One.Members.push(Store::Contract::Schema::Member {
			Kind:String::from("alias"),

			Name:It.id.name.to_string(),

			Signature:Text.clone(),
		});

		One.Holes = self.Holes_Of(&Text);

		self.Out.push(One);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::TSTypeAliasDeclaration;
use Syntactic::TypeScript::Oxc::GetSpan;

use super::super::Struct;
