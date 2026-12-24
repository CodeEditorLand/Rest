//! # Schema::Collect::Languages_Methods


/// Reads the `register*Provider` methods out of the `languages` object.
pub(crate) fn Fn(
	Object:&ObjectExpression<'_>,

	Text:&str,
) -> Result<Vec<Method>, String> {
	let mut Methods:Vec<Method> = Vec::new();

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

				let mut Collector = Target_Collector { Target:Vec::new() };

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
							Target_Collector { Target:Vec::new() };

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
							Target_Collector { Target:Vec::new() };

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

use std::path::Path;
use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::BindingRestElement;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::FormalParameterKind;
use oxc_ast::ast::FormalParameterRest;
use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSMethodSignatureKind;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSPropertySignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::GetSpan;
use oxc_span::SPAN;
use oxc_span::SourceType;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Shape::Method::Struct as Method;
use crate::Schema::Build::Method_From::Fn as Method_From;
use crate::Schema::Collect::Target_Collector::Struct as Target_Collector;
use crate::Schema::Collect::Is_Register_Provider::Fn as Is_Register_Provider;
use crate::Schema::Collect::Key_Name::Fn as Key_Name;
