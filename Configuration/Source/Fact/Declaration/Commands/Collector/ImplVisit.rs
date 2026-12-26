//! # Fact::Declaration::Commands::Collector::ImplVisit: collect command registrations
//!
//! ## Contract
//!
//! - `Visit::visit_variable_declarator`: records file-local string constants
//!   and an action-option object's `id`.
//! - `Visit::visit_class`: tracks whether the class derives from an action base
//!   (`Action2`, `EditorAction`, `...Action`).
//! - `Visit::visit_property_definition`: records a static `ID` on an action
//!   class.
//! - `Visit::visit_new_expression`: records `new APICommand(<id>, <internal>)`.
//! - `Visit::visit_call_expression`: records `registerCommand` and
//!   `registerCommandAlias` (bare, member, or object form),
//!   `registerCommandAndKeybindingRule` and `registerKeybindingRule` objects,
//!   `toAction` objects, `registerAction2` objects, and `super({ id })` in an
//!   action class.
//!
//! ## Limits
//!
//! - A constant declaration itself is not a command row; only an action-option
//!   object with an `id` and a `title` is read as an action declaration.
//! - The action-option shape is recognised by a `Command`, `Action` or
//!   `Options` variable name plus a `title` property; other `id` objects are
//!   ignored.
//! - No general constant evaluation: only literals, identifiers, static members
//!   and object `id` properties resolve.

impl<'a, 'e> Visit<'a> for Collector<'a, 'e> {

	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		match &It.id {
			BindingPattern::BindingIdentifier(Ident) => {
				match &It.init {
					Some(Init) => {
						let Text = match Init {
							Expression::StringLiteral(One) => {
								One.value.as_str().map(|Each| Each.to_string())
							},

							Expression::TSAsExpression(One) => {
								match &One.expression {
									Expression::StringLiteral(Lit) => {
										Lit.value
											.as_str()
											.map(|Each| Each.to_string())
									},

									_ => None,
								}
							},

							_ => None,
						};

						match Text {
							Some(Text) => {
								// The const table resolves identifier arguments
								// at the call site; the const declaration
								// itself is not a registration.
								self.Consts.insert(
									Ident.name.to_string(),

									Text.clone(),
								);
							},

							None => {},
						}

						if let Expression::ObjectExpression(Object) = Init {
							let Name = Ident.name.as_str();

							let Action_Option = Name.ends_with("Command")

								|| Name.ends_with("Action")

								|| Name.ends_with("Options");

							if Action_Option
								&& Self::Has_Property(Object, "title")

							{
								if let Some(ID) = self.Resolve_Object_ID(Object)

								{
									self.Push_With(
										&ID,

										It.span.start,

										"oxc:actionOptions",
									);
								}
							}
						}
					},

					None => {},
				}
			},

			_ => {},
		}

		walk::walk_variable_declarator(self, It);
	}

	fn visit_class(&mut self, It:&Class<'a>) {
		let Previous = self.Action_Depth;

		self.Action_Depth = match super::Is_Action_Class::Fn(It) {
			true => 1,

			false => 0,
		};

		walk::walk_class(self, It);

		self.Action_Depth = Previous;
	}

	fn visit_property_definition(&mut self, It:&PropertyDefinition<'a>) {
		if self.Action_Depth > 0 && It.r#static {
			if let Some(Key) = Self::Key_Name(&It.key) {
				if Key == "ID" {
					if let Some(Value) = &It.value {
						if let Some(ID) = self.Resolve_Expression(Value) {
							self.Push_With(
								&ID,

								It.span.start,

								"oxc:actionClassId",
							);
						}
					}
				}
			}
		}

		walk::walk_property_definition(self, It);
	}

	fn visit_new_expression(&mut self, It:&NewExpression<'a>) {
		if super::Callee_Name::Fn(&It.callee).as_deref() == Some("ApiCommand") {
			for Arg in It.arguments.iter().take(2) {
				if let Some(ID) = self.Resolve_Argument(Arg) {
					self.Push_With(&ID, It.span.start, "oxc:ApiCommand");
				}
			}
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		let Callee = super::Callee_Name::Fn(&It.callee);

		let Derivation = if self.Is_Register(&It.callee) {
			match self.Is_Alias(&It.callee) {
				true => Some("oxc:registerCommandAlias"),

				false => Some("oxc:registerCommand"),
			}
		} else if matches!(&It.callee, Expression::Super(_))

			&& self.Action_Depth > 0
		{
			Some("oxc:actionClassId")
		} else {
			match Callee.as_deref() {
				Some("registerCommandAndKeybindingRule") => {
					Some("oxc:registerCommandAndKeybindingRule")
				},

				Some("registerKeybindingRule") => {
					Some("oxc:registerKeybindingRule")
				},

				Some("toAction") => Some("oxc:toAction"),

				Some("registerAction2") => Some("oxc:registerAction2"),

				_ => None,
			}
		};

		if let Some(Derivation) = Derivation {
			if let Some(ID) =
				It.arguments.first().and_then(|Arg| self.Resolve_Argument(Arg))

			{
				self.Push_With(&ID, It.span.start, Derivation);
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use oxc_ast::ast::{
	BindingPattern,
	CallExpression,
	Class,
	Expression,
	NewExpression,
	PropertyDefinition,
	VariableDeclarator,
};

use oxc_ast_visit::{Visit, walk};

use super::Struct as Collector;
