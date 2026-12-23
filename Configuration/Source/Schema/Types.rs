//! # Schema::Schema::Types: `vscode.d.ts` declaration inventory
//!
//! ## Contract
//!
//! - `Parse::Fn(<Text>, <Path>) -> Result<Types, String>`: parses `vscode.d.ts`
//!   with Rest/OXC and collects the exact exported top-level interfaces,
//!   classes, enums, type aliases, namespaces, `const` variables and functions
//!   from the `declare module 'vscode'` block.
//! - `MUST` record `Events` as the subset of `Variables` whose type references
//!   `Event`; `Variables` keeps every `const` declaration in source order.
//! - `MUST` walk both exported and bare top-level namespaces for their exported
//!   variables and functions; only exported namespaces are listed in
//!   `Namespaces`.
//! - Refuses parse diagnostics (mechanism: `Result` naming the file and every
//!   diagnostic).
//! - Refuses a missing `declare module 'vscode'` block (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - Other module blocks are ignored.
//! - Top-level interfaces, classes, enums and type aliases are exported
//!   declarations only; nested namespace declarations are not descended.
//! - Only `const` variable declarations are recorded; `let` and `var` are
//!   skipped.
//! - Function overloads stay separate entries in source order; names only, no
//!   parameter or return details.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Declaration,
	Statement,
	TSModuleBlock,
	TSNamespaceDeclarationBody,
	TSType,
	VariableDeclaration,
	VariableDeclarationKind,
};
use oxc_parser::Parser;
use serde::{Deserialize, Serialize};

/// Declaration names parsed from `vscode.d.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Types {
	/// Exported top-level interface names, in source order.
	#[serde(default)]
	pub Interfaces:Vec<String>,

	/// Exported top-level class names, in source order.
	#[serde(default)]
	pub Classes:Vec<String>,

	/// Exported top-level enum names, in source order.
	#[serde(default)]
	pub Enums:Vec<String>,

	/// Exported top-level type alias names, in source order.
	#[serde(default)]
	pub Aliases:Vec<String>,

	/// `const` variables whose type references `Event`, in source order.
	#[serde(default)]
	pub Events:Vec<String>,

	/// Exported top-level namespace names, in source order.
	#[serde(default)]
	pub Namespaces:Vec<String>,

	/// Exported `const` variable names from the module and its namespaces, in
	/// source order.
	#[serde(default)]
	pub Variables:Vec<String>,

	/// Exported function names from the module and its namespaces, in source
	/// order (overloads stay separate).
	#[serde(default)]
	pub Functions:Vec<String>,
}

/// Parses `vscode.d.ts` declarations.
pub mod Parse {
	use super::*;

	/// Parses exported declarations from `declare module 'vscode'`.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path on parse diagnostics or when no
	/// `declare module 'vscode'` block is present.
	pub fn Fn(Text:&str, Path:&Path) -> Result<super::Types, String> {
		let Allocator = Allocator::default();

		let Parsed = Parser::new(
			&Allocator,
			Text,
			crate::Classify::SourceType::Fn(&Path.to_string_lossy()),
		)
		.parse();

		super::super::Check_Diagnostics(&Parsed.diagnostics, Path)?;

		let mut Found = false;

		let mut Out = super::Types::default();

		for Statement in &Parsed.program.body {
			if let Statement::TSExternalModuleDeclaration(Module) = Statement {
				if Module.id.value.as_str() != Some("vscode") {
					continue;
				}

				Found = true;

				if let Some(Body) = &Module.body {
					Module_Body(Body, Text, &mut Out);
				}
			}
		}

		if !Found {
			return Err(format!(
				"declare module 'vscode' not found in {}",
				Path.display()
			));
		}

		Ok(Out)
	}

	/// Walks the statements of `declare module 'vscode'`.
	fn Module_Body(Body:&TSModuleBlock<'_>, Text:&str, Out:&mut Types) {
		for Statement in &Body.body {
			match Statement {
				Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						Declaration::TSInterfaceDeclaration(Interface) => {
							Out.Interfaces.push(Interface.id.name.to_string());
						},

						Declaration::ClassDeclaration(Class) => {
							if let Some(ID) = &Class.id {
								Out.Classes.push(ID.name.to_string());
							}
						},

						Declaration::TSEnumDeclaration(Enum) => {
							Out.Enums.push(Enum.id.name.to_string());
						},

						Declaration::TSTypeAliasDeclaration(Alias) => {
							Out.Aliases.push(Alias.id.name.to_string());
						},

						Declaration::TSNamespaceDeclaration(Namespace) => {
							Out.Namespaces.push(Namespace.id.name.to_string());

							Namespace_Body(&Namespace.body, Text, Out);
						},

						Declaration::VariableDeclaration(Variable) => {
							Variables(Variable, Text, Out);
						},

						Declaration::FunctionDeclaration(Function) => {
							if let Some(ID) = &Function.id {
								Out.Functions.push(ID.name.to_string());
							}
						},

						_ => {},
					}
				},

				// A bare namespace contributes members but is not listed in
				// `Namespaces` (matching the exported declaration inventory).
				Statement::TSNamespaceDeclaration(Namespace) => {
					Namespace_Body(&Namespace.body, Text, Out);
				},

				_ => {},
			}
		}
	}

	/// Walks one namespace's exported declarations for variables and
	/// functions.
	fn Namespace_Body(
		Body:&TSNamespaceDeclarationBody<'_>,

		Text:&str,

		Out:&mut Types,
	) {
		let TSNamespaceDeclarationBody::TSModuleBlock(Block) = Body else {
			return;
		};

		for Statement in &Block.body {
			let Statement::ExportDeclaration(Export) = Statement else {
				continue;
			};

			match &Export.declaration {
				Declaration::VariableDeclaration(Variable) => {
					Variables(Variable, Text, Out);
				},

				Declaration::FunctionDeclaration(Function) => {
					if let Some(ID) = &Function.id {
						Out.Functions.push(ID.name.to_string());
					}
				},

				_ => {},
			}
		}
	}

	/// Records `const` variable names and the subset whose type references
	/// `Event`.
	fn Variables(Variable:&VariableDeclaration<'_>, Text:&str, Out:&mut Types) {
		if Variable.kind != VariableDeclarationKind::Const {
			return;
		}

		for Declarator in &Variable.declarations {
			let Name =
				super::super::API::Pattern_Name::Fn(&Declarator.id, Text);

			if Declarator
				.type_annotation
				.as_deref()
				.is_some_and(|Annotation| Is_Event(&Annotation.type_annotation))
			{
				Out.Events.push(Name.clone());
			}

			Out.Variables.push(Name);
		}
	}

	/// Whether a variable type is an `Event` reference (or a
	/// union/parenthesized form containing one).
	fn Is_Event(Type:&TSType<'_>) -> bool {
		match Type {
			TSType::TSTypeReference(Reference) => {
				super::super::Protocol::Type_Name(&Reference.type_name)
					.as_deref()
					== Some("Event")
			},

			TSType::TSUnionType(Union) => Union.types.iter().any(Is_Event),

			TSType::TSParenthesizedType(Paren) => {
				Is_Event(&Paren.type_annotation)
			},

			_ => false,
		}
	}
}
