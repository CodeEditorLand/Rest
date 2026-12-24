//! # Schema::Inventory::Parse::Protocol

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use serde::Deserialize;
use serde::Serialize;

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
use crate::Schema::Inventory::Parse::Proxy_Collector::Struct as Proxy_Collector;
use crate::Schema::Inventory::Shape_Digits::Fn as Shape_Digits;


	/// Parses the shape interfaces and proxy calls from `Text`.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path and every parse diagnostic.
	pub fn Fn(Text:&str, Path:&Path) -> Result<crate::Schema::Inventory::Protocol::Struct, String> {
		let Allocator = Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::File::Fn(
			&Allocator,
			Text,
			&Path.to_string_lossy(),
		);

		crate::Schema::Operation::Check_Diagnostics::Fn(&Parsed.diagnostics, Path)?;

		let mut Out = crate::Schema::Inventory::Protocol::Struct::default();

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
			crate::Schema::Protocol::Parse::Collect_Shapes::Fn(&Parsed.program, Text);

		if let Ok(Parsed) = crate::Schema::Protocol::Parse::Parse::Fn(Text, Path) {
			Out.Proxy_Order = Parsed.Proxy_Order;
		}

		Ok(Out)
	}
