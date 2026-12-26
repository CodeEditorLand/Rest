//! # Schema::Fixture::Feature::Ext_Host_With_Prelude

/// Builds `extHost.api.impl.ts` and its Gate ambient prelude from one OXC AST.
pub(crate) fn Fn(Model:&Model) -> Result<(String, String), String> {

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

	Ok((Codegen::new().build(&Program).code, Prelude))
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

use crate::Schema::{
	Fixture::Build::{
		Ambient_Prelude::Fn as Ambient_Prelude,
		Build_Method_Property::Fn as Build_Method_Property,
		Find_Languages_Object::Fn as Find_Languages_Object,
	},
	Shape::Model::Struct as Model,
};
