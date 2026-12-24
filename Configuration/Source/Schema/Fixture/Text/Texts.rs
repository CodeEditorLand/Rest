//! # Schema::Fixture::Text::Texts


/// Returns `(file name, text)` pairs for both generated fixtures without
/// writing them.
///
/// # Errors
///
/// Returns an `Err` under the same model conditions as `Fn`, except the parse
/// check, tsrs Gate and file writes.
pub fn Fn(Model:&Model) -> Result<Vec<(&'static str, String)>, String> {
	Ok(vec![
		("languageFeatures.ts", Language_Features(Model)?),
		("extHost.api.impl.ts", Ext_Host(Model)?),
	])
}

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
use crate::Schema::Fixture::Feature::Language_Features::Fn as Language_Features;
use crate::Schema::Fixture::Feature::Ext_Host::Fn as Ext_Host;
