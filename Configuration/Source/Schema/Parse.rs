//! Parses the VS Code sources into the typed schema model.

use std::path::Path;
use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::BindingRestElement;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::FormalParameterKind;
use oxc_ast::ast::FormalParameterRest;
use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSMethodSignatureKind;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSPropertySignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::GetSpan;
use oxc_span::SPAN;
use oxc_span::SourceType;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Parse::API::Fn as API;
use crate::Schema::Parse::Types::Fn as Types;
use crate::Schema::Parse::Parse_Pair::Fn as Parse_Pair;
use crate::Schema::Shape::Model::Struct as Model;

#[path = "Parse/Fn_With_API.rs"]
pub mod Fn_With_API;

/// Exported `vscode.d.ts` API function parsing.
#[path = "Parse/API.rs"]
pub mod API;

/// `vscode.d.ts` declaration inventory parsing.
#[path = "Parse/Types.rs"]
pub mod Types;

#[path = "Parse/Parse_Pair.rs"]
pub mod Parse_Pair;


	/// Parse `LanguageFeatures` and `ExtHost` into a `Model` without API
	/// methods (`API` is empty).
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path when a file is missing or unparsable,
	/// or when the interface or `languages` object is missing or duplicated.
	pub fn Fn(LanguageFeatures:&Path, ExtHost:&Path) -> Result<Model, String> {
		Parse_Pair(LanguageFeatures, ExtHost).map(|(Interfaces, Methods)| {
			Model {
				Interfaces,
				Methods,
				API:Vec::new(),
				Types:crate::Schema::Types::Struct::default(),
			}
		})
	}
