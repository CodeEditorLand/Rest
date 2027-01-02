//! # Schema::Fixture::Build::Ambient_Prelude: builds the minimal ambient prelude for either fixture's Gate: `declare namespace <Name>` aliases and `type <Name> = unknown;` for undeclared bare type references

/// Builds the minimal ambient prelude for either fixture's Gate:
/// `declare namespace <Name>` aliases for every qualified type reference and
/// `type <Name> = unknown;` for every undeclared bare type reference.
pub(crate) fn Fn(Program: &Program<'_>) -> String {
	let mut Declared: BBTreeSet<String> = BBTreeSet::new();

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

	Syntactic::TypeScript::Traverse::Fn(Program, &mut References);

	let mut Lines: Vec<String> = Vec::new();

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

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
			ast::{
				BindingIdentifier,
				BindingPattern,
				Expression,
				Function,
				FunctionBody,
				FunctionType,
				IdentifierName,
				ObjectMethodKind,
				ObjectPropertyKind,
				Program,
				PropertyKey,
				Statement,
				TSInterfaceBody,
				TSInterfaceHeritage,
				TSSignature,
				TSType,
				TSTypeAnnotation,
				TSTypeName,
				TSTypeReference,
			},
			builder::AstBuilder,
		},
		Codegen::{Codegen, Context, Gen},
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};

use crate::Schema::{
	Fixture::Build::{
		Ambient_Alias::Fn as Ambient_Alias,
		Type_References::BuildType_References as Type_References,
	},
	Shape::Model::ShapeModelRow as Model,
};
