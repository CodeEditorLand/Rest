//! # Schema::Fixture::Feature::Language_Features_With_Prelude: builds `languageFeatures.ts` and its Gate ambient prelude from one OXC AST

/// Builds `languageFeatures.ts` and its Gate ambient prelude from one OXC AST.
pub(crate) fn Fn(Model: &Model) -> Result<(String, String), String> {
	if Model.Interfaces.is_empty() {
		return Err("schema model has no interface".to_string());
	}

	let Providers = Provider_Types(Model)?;

	let Allocator = Allocator::default();

	let Builder = AstBuilder::new(&Allocator);

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		"type LanguageFeatureRegistry<T> = unknown;",
		SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"languageFeatures.ts: parse errors: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Program = Parsed.program;

	for Provider in &Providers {
		Program.body.push(Statement::new_ts_type_alias_declaration(
			SPAN,
			BindingIdentifier::new(
				SPAN,
				Allocator.alloc_str(Provider),
				&Builder,
			),
			None,
			TSType::new_ts_unknown_keyword(SPAN, &Builder),
			false,
			&Builder,
		));
	}

	for Interface in &Model.Interfaces {
		let mut Members: Syntactic::TypeScript::Oxc::Vec<'_, TSSignature<'_>> =
			Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		for Field in &Interface.Fields {
			let Type =
				crate::Schema::Build::Parse_Type::Fn(&Field.Type, &Allocator)?;

			Members.push(TSSignature::new_ts_property_signature(
				SPAN,
				false,
				Field.Readonly,
				PropertyKey::new_static_identifier(
					SPAN,
					Allocator.alloc_str(&Field.Name),
					&Builder,
				),
				Some(TSTypeAnnotation::boxed(SPAN, Type, &Builder)),
				&Builder,
			));
		}

		for Method in &Interface.Methods {
			Members.push(crate::Schema::Build::Build_Method_Signature::Fn(
				&Method.Name,
				&Method.Params,
				&Method.Return,
				&Allocator,
			)?);
		}

		let Extends: Syntactic::TypeScript::Oxc::Vec<
			'_,
			TSInterfaceHeritage<'_>,
		> = Syntactic::TypeScript::Oxc::Vec::new_in(&Builder);

		Program.body.push(Statement::new_ts_interface_declaration(
			SPAN,
			BindingIdentifier::new(
				SPAN,
				Allocator.alloc_str(&Interface.Name),
				&Builder,
			),
			None,
			Extends,
			TSInterfaceBody::boxed(SPAN, Members, &Builder),
			false,
			&Builder,
		));
	}

	let Prelude = Ambient_Prelude(&Program);

	Ok((Syntactic::TypeScript::Emit::Program::Fn(&Program), Prelude))
}

use std::path::Path;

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
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};

use crate::Schema::{
	Fixture::Build::{
		Ambient_Prelude::Fn as Ambient_Prelude,
		Provider_Types::Fn as Provider_Types,
	},
	Shape::Model::ShapeModelRow as Model,
};
