//! AST parsers for the declaration and protocol inventories.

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
use crate::Schema::Inventory::Parse::Dts_Body::Fn as Dts_Body;

#[path = "Parse/Protocol.rs"]
pub mod Protocol;

#[path = "Parse/Dts_Body.rs"]
pub mod Dts_Body;

#[path = "Parse/Namespace_Members.rs"]
pub mod Namespace_Members;

#[path = "Parse/Decl_Name.rs"]
pub mod Decl_Name;

#[path = "Parse/Proxy_Collector.rs"]
pub mod Proxy_Collector;


	/// Parses the `declare module 'vscode'` declarations from `Text`.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path and every parse diagnostic.
	pub fn Fn(Text:&str, Path:&Path) -> Result<crate::Schema::Inventory::Dts::Struct, String> {
		let Allocator = Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::File::Fn(
			&Allocator,
			Text,
			&Path.to_string_lossy(),
		);

		crate::Schema::Operation::Check_Diagnostics::Fn(&Parsed.diagnostics, Path)?;

		let mut Out = crate::Schema::Inventory::Dts::Struct::default();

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
