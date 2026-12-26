//! # Schema::Fixture::Build::Build_Method_Property

/// Builds one `languages` object method from a structured `Method`.
pub(crate) fn Fn<'a>(
	Method:&crate::Schema::Shape::Method::Struct,

	Allocator:&'a Allocator,
) -> Result<ObjectPropertyKind<'a>, String> {

	let Builder = AstBuilder::new(Allocator);

	let Params =
		crate::Schema::Build::Build_Params::Fn(&Method.Params, Allocator)?;

	let Return_Type = match Method.Return.is_empty() {
		true => None,

		false => {
			Some(TSTypeAnnotation::boxed(
				SPAN,

				crate::Schema::Build::Parse_Type::Fn(
					&Method.Return,

					Allocator,
				)?,

				&Builder,
			))
		},
	};

	let mut Statements:oxc_allocator::Vec<'a, Statement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	if Method.Target.is_empty() {
		Statements.push(Statement::new_return_statement(
			SPAN,

			Some(Expression::new_identifier(
				SPAN,

				Allocator.alloc_str("undefined"),

				&Builder,
			)),

			&Builder,
		));
	} else {
		for (Index, Each) in Method.Target.iter().enumerate() {
			let Callee = Expression::new_static_member_expression(
				SPAN,

				Expression::new_identifier(
					SPAN,

					Allocator.alloc_str("extHostLanguageFeatures"),

					&Builder,
				),

				IdentifierName::new(SPAN, Allocator.alloc_str(Each), &Builder),

				false,

				&Builder,
			);

			let Call = Expression::new_call_expression(
				SPAN,

				Callee,

				None,

				{
					let Eliminated:oxc_allocator::Vec<
						'a,
						oxc_ast::ast::Argument<'a>,
					> = oxc_allocator::Vec::new_in(&Builder);

					Eliminated
				},

				false,

				&Builder,
			);

			if Index + 1 == Method.Target.len() {
				Statements.push(Statement::new_return_statement(
					SPAN,

					Some(Call),

					&Builder,
				));
			} else {
				Statements.push(Statement::new_expression_statement(
					SPAN, Call, &Builder,
				));
			}
		}
	}

	let Body = FunctionBody::boxed(
		SPAN,

		{
			let Eliminated:oxc_allocator::Vec<'a, oxc_ast::ast::Directive<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			Eliminated
		},

		Statements,

		&Builder,
	);

	let Method_Function = Function::boxed(
		SPAN,

		FunctionType::FunctionExpression,

		None,

		false,

		false,

		false,

		None,

		None,

		Params,

		Return_Type,

		Some(Body),

		&Builder,
	);

	let Key = PropertyKey::new_static_identifier(
		SPAN,

		Allocator.alloc_str(&Method.Name),

		&Builder,
	);

	Ok(ObjectPropertyKind::new_method_property(
		SPAN,

		ObjectMethodKind::Method,

		Key,

		Method_Function,

		&Builder,
	))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use oxc_allocator::Allocator;

use oxc_ast::{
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

use oxc_ast_visit::{Visit, walk};

use oxc_codegen::{Codegen, Context, Gen};

use oxc_span::{SPAN, SourceType};

use crate::Schema::Shape::Model::Struct as Model;
