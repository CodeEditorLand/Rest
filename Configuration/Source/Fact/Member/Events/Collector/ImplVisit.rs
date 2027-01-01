//! # Fact::Member::Events::Collector::ImplVisit: collect `onDid*` members
//!
//! ## Contract
//!
//! - `Visit::visit_ts_interface_declaration` / `visit_class`: track the open
//!   service name.
//! - `Visit::visit_ts_property_signature` / `visit_ts_method_signature` /
//!   `visit_property_definition` / `visit_method_definition`: record direct
//!   event members and track member nesting depth.
//!
//! ## Limits
//!
//! - Only direct members of a named interface or class are attributed to it.

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_ts_interface_declaration(
		&mut self,

		It: &TSInterfaceDeclaration<'a>,
	) {
		let Prev = std::mem::replace(&mut self.Service, It.id.name.to_string());

		walk::walk_ts_interface_declaration(self, It);

		self.Service = Prev;
	}

	fn visit_class(&mut self, It: &Class<'a>) {
		let Prev = std::mem::replace(
			&mut self.Service,
			R!(It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			|> Default),
		);

		walk::walk_class(self, It);

		self.Service = Prev;
	}

	fn visit_ts_property_signature(&mut self, It: &TSPropertySignature<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_ts_property_signature(self, It);

		self.Depth -= 1;
	}

	fn visit_ts_method_signature(&mut self, It: &TSMethodSignature<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_ts_method_signature(self, It);

		self.Depth -= 1;
	}

	fn visit_property_definition(&mut self, It: &PropertyDefinition<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_property_definition(self, It);

		self.Depth -= 1;
	}

	fn visit_method_definition(&mut self, It: &MethodDefinition<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_method_definition(self, It);

		self.Depth -= 1;
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Class,
		MethodDefinition,
		PropertyDefinition,
		TSInterfaceDeclaration,
		TSMethodSignature,
		TSPropertySignature,
	},
	Traverse::{Visit, walk},
};

use super::EventsCollectorRow as Collector;
