//! # Schema::Collect::Languages_Methods: reads the `register*Provider` methods out of the `languages` object

/// Reads the `register*Provider` methods out of the `languages` object.
pub(crate) fn Fn(
	Object: &ObjectExpression<'_>,

	Text: &str,
) -> Result<Vec<Method>, String> {
	let mut Methods: Vec<Method> = Vec::new();

	for Property in &Object.properties {
		match Property {
			ObjectPropertyKind::MethodProperty(MethodProperty) => {
				let Some(Name) = Key_Name(&MethodProperty.key) else {
					continue;
				};

				if !Is_Register_Provider(&Name) {
					continue;
				}

				let mut Each = Method_From(
					&Name,
					"languages",
					&MethodProperty.value.params,
					MethodProperty.value.return_type.as_deref(),
					Text,
				)?;

				let mut Collector = Target_Collector { Target: Vec::new() };

				if let Some(Body) = &MethodProperty.value.body {
					Collector.visit_function_body(Body);
				}

				Each.Target = Collector.Target;

				Methods.push(Each);
			},

			ObjectPropertyKind::ObjectProperty(Property) => {
				let Some(Name) = Key_Name(&Property.key) else {
					continue;
				};

				if !Is_Register_Provider(&Name) {
					continue;
				}

				match &Property.value {
					Expression::ArrowFunctionExpression(Arrow) => {
						let mut Each = Method_From(
							&Name,
							"languages",
							&Arrow.params,
							Arrow.return_type.as_deref(),
							Text,
						)?;

						let mut Collector =
							Target_Collector { Target: Vec::new() };

						Collector.visit_arrow_function_expression(Arrow);

						Each.Target = Collector.Target;

						Methods.push(Each);
					},

					Expression::FunctionExpression(Function) => {
						let mut Each = Method_From(
							&Name,
							"languages",
							&Function.params,
							Function.return_type.as_deref(),
							Text,
						)?;

						let mut Collector =
							Target_Collector { Target: Vec::new() };

						if let Some(Body) = &Function.body {
							Collector.visit_function_body(Body);
						}

						Each.Target = Collector.Target;

						Methods.push(Each);
					},

					_ => {},
				}
			},

			_ => {},
		}
	}

	Ok(Methods)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
			ast::{
				BindingPattern,
				BindingRestElement,
				CallExpression,
				Declaration,
				Expression,
				FormalParameter,
				FormalParameterKind,
				FormalParameterRest,
				FormalParameters,
				ObjectExpression,
				ObjectPropertyKind,
				PropertyKey,
				Statement,
				TSInterfaceDeclaration,
				TSMethodSignature,
				TSMethodSignatureKind,
				TSModuleBlock,
				TSNamespaceDeclaration,
				TSNamespaceDeclarationBody,
				TSPropertySignature,
				TSSignature,
				TSType,
				TSTypeAnnotation,
				TSTypeName,
				VariableDeclarator,
			},
			builder::AstBuilder,
		},
		Codegen::{Codegen, Context, Gen},
		GetSpan,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Build::Method_From::Fn as Method_From,
	Collect::{
		Is_Register_Provider::Fn as Is_Register_Provider,
		Key_Name::Fn as Key_Name,
		Target_Collector::Struct as Target_Collector,
	},
	Shape::Method::ShapeMethod as Method,
};
