//! # Schema::Fixture::Build::Ambient_Prelude


/// Builds the minimal ambient prelude for either fixture's Gate:
/// `declare namespace <Name>` aliases for every qualified type reference and
/// `type <Name> = unknown;` for every undeclared bare type reference.
pub(crate) fn Fn(Program:&Program<'_>) -> String {
	let mut Declared:BTreeSet<String> = BTreeSet::new();

	for Each in &Program.body {
		match Each {
			Statement::TSTypeAliasDeclaration(Decl) => {
				Declared.insert(Decl.id.name.to_string());
			},

			Statement::TSInterfaceDeclaration(Decl) => {
				Declared.insert(Decl.id.name.to_string());
			},

			_ => {},
		}
	}

	let mut References = Type_References::default();

	References.visit_program(Program);

	let mut Lines:Vec<String> = Vec::new();

	for (Namespace, Members) in &References.Qualified {
		let Members = Members
			.iter()
			.map(|Name| Ambient_Alias(Name))
			.collect::<Vec<_>>()
			.join(" ");

		Lines.push(format!("declare namespace {Namespace} {{ {Members} }}"));
	}

	for Name in &References.Bare {
		if !Declared.contains(Name.as_str())
			&& !References.Qualified.contains_key(Name.as_str())
		{
			Lines.push(Ambient_Alias(Name));
		}
	}

	Lines.join("\n")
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
use crate::Schema::Fixture::Build::Ambient_Alias::Fn as Ambient_Alias;
use crate::Schema::Fixture::Build::Type_References::Struct as Type_References;
