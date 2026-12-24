//! # Schema::Fixture::Build::Type_Argument

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::BindingIdentifier;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Function;
use oxc_ast::ast::FunctionBody;
use oxc_ast::ast::FunctionType;
use oxc_ast::ast::IdentifierName;
use oxc_ast::ast::ObjectMethodKind;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::Program;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceBody;
use oxc_ast::ast::TSInterfaceHeritage;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::SPAN;
use oxc_span::SourceType;

use crate::Schema::Shape::Model::Struct as Model;


/// Extracts `T` from `LanguageFeatureRegistry<T>` by parsing the type with
/// OXC and rendering its first type argument through OXC codegen.
pub(crate) fn Fn(Type:&str) -> Result<Option<String>, String> {
	let Allocator = Allocator::default();

	let Parsed = crate::Schema::Build::Parse_Type::Fn(Type, &Allocator)?;

	let TSType::TSTypeReference(Reference) = Parsed else {
		return Ok(None);
	};

	let TSTypeName::IdentifierReference(Name) = &Reference.type_name else {
		return Ok(None);
	};

	if Name.name.as_str() != "LanguageFeatureRegistry" {
		return Ok(None);
	}

	let Some(Arguments) = &Reference.type_arguments else {
		return Ok(None);
	};

	let Some(First) = Arguments.params.first() else {
		return Ok(None);
	};

	let mut Codegen = Codegen::new();

	First.print(&mut Codegen, Context::default().with_typescript());

	Ok(Some(Codegen.into_source_text()))
}
