//! # Define::Rewriting::Replacer::ImplVisit: replace rule-bound references

impl<'a> Visit<'a> for Replacer<'_> {
	fn visit_object_property(&mut self, It:&Syntactic::TypeScript::Oxc::Ast::ast::ObjectProperty<'a>) {
		match It.shorthand {
			true => {
				let Value = match &It.value {
					Expression::Identifier(Each) => Each,

					_ => {
						walk::walk_object_property(self, It);

						return;
					},
				};

				let Resolved = Value.reference_id.get().and_then(|Each| {
					self.Scoping.get_reference(Each).symbol_id()
				});

				let Resolved = R!(Take_Some_Or(Resolved, Each, {
					// `{ __DEV__ }` becomes `{ __DEV__: true }` when the
					// reference is an unresolved global a rule names.
					if Value.reference_id.get().is_some() {
						if let Some((_, Literal)) =
							self.Globals.iter().find(|(Name, _)| {
								Name.as_str() == Value.name.as_str()
							}) {
							let Start = It.span.start as usize;

							let End = It.span.end as usize;

							let Key = Value.name.as_str();

							self.Edits.push(Edit(
								self.Text,
								Start,
								End,
								format!("{Key}: {Literal}"),
							));

							return;
						}
					}

					walk::walk_object_property(self, It);

					return;
				}));

				let Literal = match self
					.Symbols
					.iter()
					.find(|(Symbol, _)| *Symbol == Resolved)
				{
					Some((_, Each)) => Each.clone(),

					None => {
						walk::walk_object_property(self, It);

						return;
					},
				};

				// `{ isWeb }` becomes `{ isWeb: false }`, not `{ false }`.
				let Start = It.span.start as usize;

				let Key = Value.name.as_str();

				self.Edits.push(Edit(
					self.Text,
					Start,
					It.span.end as usize,
					format!("{Key}: {Literal}"),
				));
			},

			false => {
				walk::walk_object_property(self, It);
			},
		}
	}

	fn visit_export_specifier(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::ExportSpecifier<'a>,
	) {
		let Local = match &It.local {
			ModuleExportName::IdentifierReference(Each) => Some(Each),

			_ => None,
		};

		let Local = R!(Take_Some_Or(Local, Each, {
			return;
		}));

		let Resolved = Local
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		match Resolved {
			Some(Resolved) => {
				match self.Symbols.iter().any(|(Symbol, _)| *Symbol == Resolved)
				{
					true => {
						self.Unhandled = true;
					},

					false => {},
				}
			},

			None => {},
		}
	}

	fn visit_assignment_target_property_identifier(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::AssignmentTargetPropertyIdentifier<'a>,
	) {
		let Resolved = It
			.binding
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		match Resolved {
			Some(Resolved) => {
				match self.Symbols.iter().any(|(Symbol, _)| *Symbol == Resolved)
				{
					true => {
						self.Unhandled = true;
					},

					false => {},
				}
			},

			None => {},
		}
	}

	fn visit_static_member_expression(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::StaticMemberExpression<'a>,
	) {
		// A receiver rule matches the object's source text
		// (`this.productService`) and the property name: a DI-injected service
		// read is not an import.
		let Object_Span = It.object.span();

		let Object_Text =
			&self.Text[Object_Span.start as usize..Object_Span.end as usize];

		let Property = It.property.name.as_str();

		match self.Receivers.iter().find(|(Object, Field, _)| {
			Object == Object_Text && Field == Property
		}) {
			Some((_, _, Literal)) => {
				let Start = It.span.start as usize;

				self.Edits.push(Edit(
					self.Text,
					Start,
					It.span.end as usize,
					Literal.clone(),
				));

				return;
			},

			None => {},
		}

		let Object = match &It.object {
			Expression::Identifier(Each) => Each,

			_ => {
				walk::walk_static_member_expression(self, It);

				return;
			},
		};

		let Resolved = Object
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		let Resolved = R!(Take_Some_Or(Resolved, Each, {
			walk::walk_static_member_expression(self, It);

			return;
		}));

		let Member = It.property.name.as_str();

		let Literal = match self
			.Members
			.iter()
			.find(|(Symbol, Field, _)| *Symbol == Resolved && Field == Member)
		{
			Some((_, _, Each)) => Each.clone(),

			None => {
				// A member read the rules do not cover still needs the
				// import: keep it rather than emit a dangling identifier.
				if self.Members.iter().any(|(Symbol, ..)| *Symbol == Resolved) {
					self.Unhandled = true;
				}

				walk::walk_static_member_expression(self, It);

				return;
			},
		};

		let Start = It.span.start as usize;

		self.Edits.push(Edit(self.Text, Start, It.span.end as usize, Literal));
	}

	fn visit_identifier_reference(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::IdentifierReference<'a>,
	) {
		let Resolved = It
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		let Resolved = R!(Take_Some_Or(Resolved, Each, {
			// An unresolved reference is a global: a rule may name it.
			if It.reference_id.get().is_some() {
				if let Some((_, Literal)) = self
					.Globals
					.iter()
					.find(|(Name, _)| Name.as_str() == It.name.as_str())
				{
					let Start = It.span.start as usize;

					let End = It.span.end as usize;

					self.Edits.push(Edit(
						self.Text,
						Start,
						End,
						Literal.clone(),
					));

					return;
				}
			}

			walk::walk_identifier_reference(self, It);

			return;
		}));

		let Literal = match self
			.Symbols
			.iter()
			.find(|(Symbol, _)| *Symbol == Resolved)
		{
			Some((_, Each)) => Each.clone(),

			None => {
				// A bare read of an import that also has member rules
				// keeps the import alive.
				if self.Members.iter().any(|(Symbol, ..)| *Symbol == Resolved) {
					self.Unhandled = true;
				}

				walk::walk_identifier_reference(self, It);

				return;
			},
		};

		let Start = It.span.start as usize;

		self.Edits.push(Edit(self.Text, Start, It.span.end as usize, Literal));

		walk::walk_identifier_reference(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, ModuleExportName};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::Define::Rewriting::Edit::Fn as Edit;
use super::Struct as Replacer;
