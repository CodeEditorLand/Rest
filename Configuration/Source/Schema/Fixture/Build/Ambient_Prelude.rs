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

	Syntactic::TypeScript::Traverse::Fn(Program, &mut References);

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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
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
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, Context, Gen};
use Syntactic::TypeScript::Oxc::{SPAN, SourceType};

use crate::Schema::{
	Fixture::Build::{
		Ambient_Alias::Fn as Ambient_Alias,
		Type_References::Struct as Type_References,
	},
	Shape::Model::Struct as Model,
};
