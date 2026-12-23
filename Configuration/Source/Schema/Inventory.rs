//! # Schema::Inventory: declaration and shape inventories
//!
//! ## Contract
//!
//! - `Dts`: counts exported namespaces, top-level declarations and namespace
//!   members of `vscode.d.ts`, plus each exported namespace member's
//!   `(Namespace, Name)` surface pair in source order.
//! - `Dts` serializes with camelCase keys (`namespaces`, `declarations`,
//!   `members`, `surface`) and deserializes back to the same inventory.
//! - `Protocol`: counts exported `*Shape` interfaces, `$` methods, `$register*`
//!   methods and `createProxyIdentifier` calls of `extHost.protocol.ts`, plus
//!   each `*Shape` interface name and its exact `$` method names in source
//!   order.
//! - `Parse::Fn(<Text>, <Path>) -> Result<Dts, String>`: parses `vscode.d.ts`
//!   with Rest/OXC and walks the `declare module 'vscode'` block.
//! - `Parse::Protocol(<Text>, <Path>) -> Result<Protocol, String>`: parses
//!   `extHost.protocol.ts` with Rest/OXC and walks top-level declarations and
//!   calls.
//! - `MUST` preserve the syntactic semantics of the previous scanner: bare
//!   top-level namespaces contribute members but no namespace or surface,
//!   nested namespace declarations count as members without descending, and
//!   only `const` top-level variables count as declarations.
//! - Refuses unparsable source (mechanism: `Result` naming the file and every
//!   diagnostic).
//!
//! ## Limits
//!
//! - Only the `declare module 'vscode'` block is inspected in `vscode.d.ts`.
//! - Only exported declarations with recognized kinds are counted.
//! - Shape interfaces counted in `Shapes`/`Shape_Names` are top-level exported
//!   interfaces whose name ends with `Shape`; `Shape_Methods` additionally
//!   retains `Shape` followed by ASCII digits (for example `Shape2`). Methods
//!   are counted when their key starts with `$`; existing counts exclude the
//!   digit-suffixed interfaces.
//! - `Shape_Signatures` covers every `*Shape` interface (including `ExtHost*`
//!   and digit-suffixed `Shape2`) with rich parameter, return, type-reference,
//!   generic, event and register facts, while `Shape_Methods` keeps the exact
//!   `$` method-name lists consumed by Emit/RPC/Vine.

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::{
	BindingPattern,
	CallExpression,
	Declaration,
	Expression,
	Statement,
	TSModuleBlock,
	TSNamespaceDeclaration,
	TSNamespaceDeclarationBody,
	TSSignature,
	VariableDeclarationKind,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use serde::{Deserialize, Serialize};

use super::Key_Name;

/// Inventory of `vscode.d.ts` declarations and namespace surfaces.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dts {
	/// Exported top-level namespace declarations in `declare module 'vscode'`.
	pub Namespaces:usize,

	/// Exported top-level non-namespace declarations.
	pub Declarations:usize,

	/// Exported declarations directly inside any top-level namespace.
	pub Members:usize,

	/// `(Namespace, Name)` pairs for members of exported namespaces, in source
	/// order.
	pub Surface:Vec<(String, String)>,
}

/// Inventory of `extHost.protocol.ts` shapes and proxy calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Protocol {
	/// Exported top-level interfaces whose name ends with `Shape`.
	pub Shapes:usize,

	/// Names of those interfaces, in source order.
	pub Shape_Names:Vec<String>,

	/// Shape interface name -> exact `$` method names, in source order.
	pub Shape_Methods:BBTreeMap<String, Vec<String>>,

	/// Shape interface name -> rich parsed signatures for every `*Shape`
	/// interface (including `ExtHost*` and digit-suffixed `Shape2`).
	#[serde(default)]
	pub Shape_Signatures:BBTreeMap<String, super::Protocol::Shape>,

	/// `$` method signatures inside those interfaces.
	pub Dollar_Methods:usize,

	/// `$register*` method signatures inside those interfaces.
	pub Register_Methods:usize,

	/// `createProxyIdentifier(...)` calls anywhere in the program.
	pub Proxy_Identifiers:usize,

	/// `MainContext` proxy shapes in declaration order; runtime numeric
	/// channel ids are 1-based indexes into this list.
	#[serde(default)]
	pub Proxy_Order:Vec<String>,
}

/// Whether `Name` ends with `Shape` followed by one or more ASCII digits.
fn Shape_Digits(Name:&str) -> bool {
	let Trimmed = Name.trim_end_matches(|Each:char| Each.is_ascii_digit());

	Trimmed.len() < Name.len() && Trimmed.ends_with("Shape")
}

/// AST parsers for the declaration and protocol inventories.
pub mod Parse {
	use super::*;

	/// Parses the `declare module 'vscode'` declarations from `Text`.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path and every parse diagnostic.
	pub fn Fn(Text:&str, Path:&Path) -> Result<super::Dts, String> {
		let Allocator = Allocator::default();

		let Parsed = Parser::new(
			&Allocator,
			Text,
			crate::Classify::SourceType::Fn(&Path.to_string_lossy()),
		)
		.parse();

		super::super::Check_Diagnostics(&Parsed.diagnostics, Path)?;

		let mut Out = super::Dts::default();

		for Statement in &Parsed.program.body {
			if let Statement::TSExternalModuleDeclaration(Module) = Statement {
				if Module.id.value.as_str() != Some("vscode") {
					continue;
				}

				if let Some(Body) = &Module.body {
					Dts_Body(Body, &mut Out);
				}
			}
		}

		Ok(Out)
	}

	/// Parses the shape interfaces and proxy calls from `Text`.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path and every parse diagnostic.
	pub fn Protocol(Text:&str, Path:&Path) -> Result<super::Protocol, String> {
		let Allocator = Allocator::default();

		let Parsed = Parser::new(
			&Allocator,
			Text,
			crate::Classify::SourceType::Fn(&Path.to_string_lossy()),
		)
		.parse();

		super::super::Check_Diagnostics(&Parsed.diagnostics, Path)?;

		let mut Out = super::Protocol::default();

		for Statement in &Parsed.program.body {
			if let Statement::ExportDeclaration(Export) = Statement {
				if let Declaration::TSInterfaceDeclaration(Interface) =
					&Export.declaration
				{
					let Name = Interface.id.name.to_string();

					let Plain_Shape = Name.ends_with("Shape");

					let Digit_Shape = !Plain_Shape && Shape_Digits(&Name);

					if Plain_Shape || Digit_Shape {
						if Plain_Shape {
							Out.Shapes += 1;

							Out.Shape_Names.push(Name.clone());
						}

						let mut Methods:Vec<String> = Vec::new();

						for Member in &Interface.body.body {
							let TSSignature::TSMethodSignature(Method) = Member
							else {
								continue;
							};

							let Some(Method_Name) = Key_Name(&Method.key)
							else {
								continue;
							};

							if Method_Name.starts_with('$') {
								if Plain_Shape {
									Out.Dollar_Methods += 1;

									if Method_Name.starts_with("$register") {
										Out.Register_Methods += 1;
									}
								}

								Methods.push(Method_Name.clone());
							}
						}

						Out.Shape_Methods.insert(Name, Methods);
					}
				}
			}
		}

		let mut Collector = Proxy_Collector { Count:0 };

		Collector.visit_program(&Parsed.program);

		Out.Proxy_Identifiers = Collector.Count;

		Out.Shape_Signatures =
			super::super::Protocol::Collect_Shapes(&Parsed.program, Text);

		if let Ok(Parsed) = super::super::Protocol::Parse(Text, Path) {
			Out.Proxy_Order = Parsed.Proxy_Order;
		}

		Ok(Out)
	}

	/// Walks the statements of `declare module 'vscode'`.
	fn Dts_Body(Body:&TSModuleBlock<'_>, Out:&mut Dts) {
		for Statement in &Body.body {
			match Statement {
				Statement::ExportDeclaration(Export) => {
					match &Export.declaration {
						Declaration::TSNamespaceDeclaration(Namespace) => {
							let Name = Namespace.id.name.to_string();

							if !Name.is_empty() {
								Out.Namespaces += 1;

								Namespace_Members(Namespace, &Name, true, Out);
							}
						},

						Declaration::TSInterfaceDeclaration(_)
						| Declaration::ClassDeclaration(_)
						| Declaration::TSEnumDeclaration(_)
						| Declaration::TSTypeAliasDeclaration(_)
						| Declaration::FunctionDeclaration(_) => {
							Out.Declarations += 1;
						},

						Declaration::VariableDeclaration(Variable)
							if Variable.kind
								== VariableDeclarationKind::Const =>
						{
							Out.Declarations += 1;
						},

						_ => {},
					}
				},

				Statement::TSNamespaceDeclaration(Namespace) => {
					Namespace_Members(Namespace, "", false, Out);
				},

				_ => {},
			}
		}
	}

	/// Walks one top-level namespace's immediate exported declarations.
	fn Namespace_Members(
		Namespace:&TSNamespaceDeclaration<'_>,

		Current:&str,

		Surface:bool,

		Out:&mut Dts,
	) {
		let TSNamespaceDeclarationBody::TSModuleBlock(Block) = &Namespace.body
		else {
			return;
		};

		for Statement in &Block.body {
			let Statement::ExportDeclaration(Export) = Statement else {
				continue;
			};

			let Some(Name) = Decl_Name(&Export.declaration) else {
				continue;
			};

			Out.Members += 1;

			if Surface {
				Out.Surface.push((Current.to_string(), Name));
			}
		}
	}

	/// Reads the declared name of an exported namespace member.
	fn Decl_Name(Declaration:&Declaration<'_>) -> Option<String> {
		match Declaration {
			Declaration::FunctionDeclaration(Function) => {
				Function.id.as_ref().map(|ID| ID.name.to_string())
			},

			Declaration::ClassDeclaration(Class) => {
				Some(Class.id.as_ref()?.name.to_string())
			},

			Declaration::TSInterfaceDeclaration(Interface) => {
				Some(Interface.id.name.to_string())
			},

			Declaration::TSEnumDeclaration(Enum) => {
				Some(Enum.id.name.to_string())
			},

			Declaration::TSTypeAliasDeclaration(Type) => {
				Some(Type.id.name.to_string())
			},

			Declaration::TSNamespaceDeclaration(Namespace) => {
				Some(Namespace.id.name.to_string())
			},

			Declaration::VariableDeclaration(Variable) => {
				let First = Variable.declarations.first()?;

				match &First.id {
					BindingPattern::BindingIdentifier(ID) => {
						Some(ID.name.to_string())
					},

					_ => None,
				}
			},

			_ => None,
		}
	}

	/// Counts `createProxyIdentifier` call expressions.
	struct Proxy_Collector {
		Count:usize,
	}

	impl<'a> Visit<'a> for Proxy_Collector {
		fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
			if let Expression::Identifier(ID) = &It.callee {
				if ID.name.as_str() == "createProxyIdentifier" {
					self.Count += 1;
				}
			}

			walk::walk_call_expression(self, It);
		}
	}
}
