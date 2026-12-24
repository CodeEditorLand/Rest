//! # Schema::Parse::Fn_With_API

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


	/// Parse `LanguageFeatures`, `ExtHost` and `VSCodeDts` into a `Model`.
	///
	/// # Errors
	///
	/// Returns an `Err` under the same conditions as `Fn`, plus a missing,
	/// unparsable or module-less `VSCodeDts`.
	pub fn Fn(
		LanguageFeatures:&Path,

		ExtHost:&Path,

		VSCodeDts:&Path,
	) -> Result<Model, String> {
		let (Interfaces, Methods) = Parse_Pair(LanguageFeatures, ExtHost)?;

		let API = API(VSCodeDts)?;

		Ok(Model { Interfaces, Methods, API, Types:Types(VSCodeDts)? })
	}
