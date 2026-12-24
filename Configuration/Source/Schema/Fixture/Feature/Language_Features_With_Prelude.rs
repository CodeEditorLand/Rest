//! # Schema::Fixture::Feature::Language_Features_With_Prelude


/// Builds `languageFeatures.ts` and its Gate ambient prelude from one OXC AST.
pub(crate) fn Fn(
	Model:&Model,
) -> Result<(String, String), String> {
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
		let mut Members:oxc_allocator::Vec<'_, TSSignature<'_>> =
			oxc_allocator::Vec::new_in(&Builder);

		for Field in &Interface.Fields {
			let Type = crate::Schema::Build::Parse_Type::Fn(&Field.Type, &Allocator)?;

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

		let Extends:oxc_allocator::Vec<'_, TSInterfaceHeritage<'_>> =
			oxc_allocator::Vec::new_in(&Builder);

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

	let Code = Codegen::new().build(&Program).code;

	Ok((Code, Prelude))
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
use crate::Schema::Fixture::Build::Provider_Types::Fn as Provider_Types;
use crate::Schema::Fixture::Build::Ambient_Prelude::Fn as Ambient_Prelude;
