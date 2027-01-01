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
//! - `Visit::visit_new_expression`: records `new APICommand(<id>, <internal>)`;
//!   the public API command (`<id>`, the ext-host registry entry) carries
//!   `oxc:APICommand` and the internal renderer target (`<internal>`) carries
//!   `oxc:APICommandTarget`, so the command dispatch projection can tell an
//!   ext-host API command from the workbench command it awaits.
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
						match match Init {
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
						} {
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

							if (Name.ends_with("Command")
								|| Name.ends_with("Action")
								|| Name.ends_with("Options"))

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

								"oxc:actionClassID",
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
			for (Index, Arg) in It.arguments.iter().take(2).enumerate() {
				if let Some(ID) = self.Resolve_Argument(Arg) {
					let Derivation = match Index {
						0 => "oxc:APICommand",

						_ => "oxc:APICommandTarget",
					};

					self.Push_With(&ID, It.span.start, Derivation);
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
			Some("oxc:actionClassID")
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

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		BindingPattern,
		CallExpression,
		Class,
		Expression,
		NewExpression,
		PropertyDefinition,
		VariableDeclarator,
	},
	Traverse::{Visit, walk},
};

use super::CommandsCollectorRow as Collector;
