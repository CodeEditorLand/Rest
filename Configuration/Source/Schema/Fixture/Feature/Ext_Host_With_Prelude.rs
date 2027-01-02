//! # Schema::Fixture::Feature::Ext_Host_With_Prelude: builds `extHost.api.impl.ts` and its Gate ambient prelude from one OXC AST

/// Builds `extHost.api.impl.ts` and its Gate ambient prelude from one OXC AST.
pub(crate) fn Fn(Model: &Model) -> Result<(String, String), String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		concat!(
			"declare const vscode:any;\n",
			"declare const extHostLanguageFeatures:any;\n",
			"declare const extension:any;\n",
			"declare function checkSelector(selector: any):any;\n",
			"const languages: typeof vscode.languages = {};\n",
		),
		SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"extHost.api.impl.ts: parse errors: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Program = Parsed.program;

	{
		let Object = Find_Languages_Object(&mut Program).ok_or_else(|| {
			String::from("extHost.api.impl.ts: languages object not found")
		})?;

		for Method in &Model.Methods {
			Object.push(Build_Method_Property(Method, &Allocator)?);
		}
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
		Build_Method_Property::Fn as Build_Method_Property,
		Find_Languages_Object::Fn as Find_Languages_Object,
	},
	Shape::Model::ShapeModelRow as Model,
};
