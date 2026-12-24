//! # Schema::Protocol::Parse::Parse


/// Parses `extHost.protocol.ts` into the protocol model.
///
/// # Errors
///
/// Returns an `Err` naming the file and diagnostics when the source does not
/// parse, when `MainContext` proxy identifiers are absent, or when a channel's
/// shape interface is missing.
pub fn Fn(Text:&str, Path:&std::path::Path) -> Result<Protocol, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!(
			"{}: parse errors: {}",
			Path.display(),
			Errors.join("; ")
		));
	}

	Parse_Program(&Parsed.program, Text, Path)
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::TSConditionalType;
use oxc_ast::ast::TSFunctionType;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSIntersectionType;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSTupleElement;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::ast::TSUnionType;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::GetSpan;
use oxc_span::Span;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Protocol::Parse::Parse_Program::Fn as Parse_Program;
use crate::Schema::Protocol::Struct as Protocol;
