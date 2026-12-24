//! # Schema::Fixture::Feature::Ext_Host_With_Prelude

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
use crate::Schema::Fixture::Build::Build_Method_Property::Fn as Build_Method_Property;
use crate::Schema::Fixture::Build::Find_Languages_Object::Fn as Find_Languages_Object;
use crate::Schema::Fixture::Build::Ambient_Prelude::Fn as Ambient_Prelude;


/// Builds `extHost.api.impl.ts` and its Gate ambient prelude from one OXC AST.
pub(crate) fn Fn(Model:&Model) -> Result<(String, String), String> {
	let Allocator = Allocator::default();

	let Skeleton = concat!(
		"declare const vscode:any;\n",
		"declare const extHostLanguageFeatures:any;\n",
		"declare const extension:any;\n",
		"declare function checkSelector(selector: any):any;\n",
		"const languages: typeof vscode.languages = {};\n",
	);

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Skeleton,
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

	let Code = Codegen::new().build(&Program).code;

	Ok((Code, Prelude))
}
