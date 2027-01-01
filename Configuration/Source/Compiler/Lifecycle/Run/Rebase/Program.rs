//! # Compiler::Lifecycle::Run::Rebase::Program: rewrite specifiers on the parsed AST
//!
//! ## Contract
//!
//! - `Fn(&Allocator, &mut Program, &Context) -> usize`: rewrites each top-level
//!   import/export source literal that is relative and resolves outside
//!   `Context.Root` so it resolves from `Context.Destination`, allocating the
//!   replacement string in the same allocator that owns the AST; returns how
//!   many specifiers were rewritten.
//! - `MUST` read and write specifiers on the OXC AST, never from a text regex.
//! - `MUST` leave the literal's span untouched so the generated source map
//!   still points at the original source positions.
//! - `MUST` be applied only after the parse diagnostics were checked: this
//!   helper never sees unparseable text.
//!
//! ## Limits
//!
//! - Bare specifiers (`pkg`, `node:fs`), absolute specifiers and specifiers
//!   that resolve inside `Root` are left untouched.
//! - Only `value` is authoritative; `raw` is cleared on a rewrite, the same way
//!   OXC's own import-extension rewrite does it.

/// Rewrite escaping relative specifiers on an already parsed program in place.
pub fn Fn<'a>(
	Allocator:&'a Allocator,

	Program:&mut Program<'a>,

	Context:&super::Context::RebaseContextRow<'_>,
) -> usize {

	let mut Rewritten = 0usize;

	for Each in &mut Program.body {
		let Literal = match Each {
			Statement::ImportDeclaration(Value) => Some(&mut Value.source),

			Statement::ExportAllDeclaration(Value) => Some(&mut Value.source),

			Statement::ExportFromDeclaration(Value) => Some(&mut Value.source),

			_ => None,
		};

		let Some(Literal) = Literal else {
			continue;
		};

		let Some(Specifier) = Literal.value.as_str() else {
			continue;
		};

		if !Specifier.starts_with('.') {
			continue;
		}

		let Some(Rebased) = super::Rebased::Fn(
			Specifier,

			Context.File,

			Context.Root,

			Context.Destination,
		) else {
			continue;
		};

		if Rebased == Specifier {
			continue;
		}

		// The replacement lives in the AST's own allocator, so no string
		// outlives the program it was parsed with.
		Literal.value = Str::from_str_in(&Rebased, &Allocator).into();

		// `raw` is no longer the spelling of `value`; the code generator prints
		// from `value`, and clearing `raw` matches OXC's rewrite_extensions.
		Literal.raw = None;

		Rewritten += 1;
	}

	Rewritten
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{Program, Statement, Str},
};

#[cfg(test)]
mod Tests {
	use std::path::Path;

	use super::*;

	use crate::{Compiler::Lifecycle::Run::Rebase, Configuration};

	/// Compile one sample twice: the default text-rebase path and the
	/// single-parse AST-rebase path, and return both generated outputs.
	fn Both(
		Text:&str,

		File:&str,

		Root:&str,

		Destination:&Path,
	) -> (String, String) {
		let mut Config = Configuration::Request::Compiler::RequestCompilerRow::default();

		// Keep comments so the parity check covers trivia as well as
		// specifiers.
		Config.Comments = true;

		let Parser = Configuration::Stage::Parse::StageParse::Fn(&Config);

		let Options = Configuration::Stage::Transform::StageTransform::Fn(&Config);

		let Generator = Configuration::Stage::Generate::StageGenerateRowType::Fn(&Config);

		let Rebased = Rebase::Fn::Fn(Text, File, Root, Destination);

		let Default = crate::Compiler::Stage::Parse::Compile(
			&Rebased,

			File,

			&Parser,

			&Options,

			Destination,

			&Generator,
		)
		.expect("default path compiles")
		.Code;

		let Context = Rebase::Context::Fn(File, Root, Destination);

		let Feature = crate::Compiler::Stage::Parse::CompileRebased(
			Text,

			File,

			&Parser,

			&Options,

			Destination,

			&Generator,

			&Context,
		)
		.expect("single-parse path compiles")
		.Code;

		(Default, Feature)
	}

	/// The samples cover every specifier class the rebase distinguishes.
	const Samples:[(&str, &str); 8] = [
		(
			"escaping.ts",

			"import { a } from '../shared/a';\nexport { b } from '../shared/b';\nexport * from '../../outside/c';\n",
		),

		(
			"inside.ts",

			"import { a } from './a';\nexport * from './b';\nexport { c } from '../sibling/c';\n",
		),

		("bare.ts", "import fs from 'node:fs';\nexport * from 'pkg';\n"),

		(
			"absolute.ts",

			"import { a } from '/abs/a';\nexport * from '/abs/b';\n",
		),

		("plain.ts", "export const answer = 40 + 2;\n"),

		(
			"comments.ts",

			"// lead\nimport { a } from '../shared/a'; // trail\n/* block */\nexport { a };\n",
		),

		(
			"escaped.ts",

			"import { a } from \"../shared/\\x61\";\nexport * from '../shared/\\u0062';\n",
		),

		(
			"multi.ts",

			"import { a } from '../a';\nimport { b } from './b';\nimport { c } from '../../c';\nexport * from '../d';\n",
		),
	];

	#[test]
	fn single_parse_matches_default_for_every_specifier_class() {
		let Root = "D:/work/src";

		let Destination = Path::new("D:/work/out/nested/escaping.js");

		for (File, Text) in Samples {
			let FilePath = format!("{Root}/{File}");

			let (Default, Feature) = Both(Text, &FilePath, Root, Destination);

			assert_eq!(Default, Feature, "output differs for {File}");
		}
	}

	#[test]
	fn ast_rebase_rewrites_only_escaping_relative_specifiers() {
		let Root = "D:/work/src";

		let Destination = Path::new("D:/work/out/nested/escaping.js");

		let Text = "import { a } from '../shared/a';\nexport * from './local';\nexport * from 'pkg';\nexport * from '/abs';\n";

		let Allocator = Allocator::default();

		let Kind = crate::Classify::SourceType::Fn("D:/work/src/escaping.ts");

		let mut Return =
			Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Text, Kind);

		assert!(
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return).is_empty()
		);

		let Context =
			Rebase::Context::Fn("D:/work/src/escaping.ts", Root, Destination);

		let Count = Fn(&Allocator, &mut Return.program, &Context);

		assert_eq!(Count, 1);

		let Specifiers:Vec<String> = Return
			.program
			.body
			.iter()
			.filter_map(|Each| {
				match Each {
					Statement::ImportDeclaration(Value) => Some(&Value.source),

					Statement::ExportAllDeclaration(Value) => {
						Some(&Value.source)
					},

					Statement::ExportFromDeclaration(Value) => {
						Some(&Value.source)
					},

					_ => None,
				}
			})
			.map(|Each| Each.value.as_str().unwrap().to_string())
			.collect();

		assert_eq!(
			Specifiers,

			vec!["../../shared/a", "./local", "pkg", "/abs"]
		);
	}

	#[test]
	fn parse_error_fallback_is_untouched_by_default_and_refused_by_feature() {
		let Root = "D:/work/src";

		let Destination = Path::new("D:/work/out/escaping.js");

		let File = "D:/work/src/broken.ts";

		let Text = "import { a } from '../shared/a';\nexport const = ;\n";

		// Default path: Rebase leaves unparseable text untouched so the
		// compiler can report the parse error.
		assert_eq!(Rebase::Fn::Fn(Text, File, Root, Destination), Text);

		let Config = Configuration::Request::Compiler::RequestCompilerRow::default();

		let Parser = Configuration::Stage::Parse::StageParse::Fn(&Config);

		let Options = Configuration::Stage::Transform::StageTransform::Fn(&Config);

		let Generator = Configuration::Stage::Generate::StageGenerateRowType::Fn(&Config);

		let Context = Rebase::Context::Fn(File, Root, Destination);

		let Feature = crate::Compiler::Stage::Parse::CompileRebased(
			Text,

			File,

			&Parser,

			&Options,

			Destination,

			&Generator,

			&Context,
		);

		let Error = match Feature {
			Ok(_) => panic!("single-parse path refuses the parse error"),

			Err(Error) => Error,
		};

		assert!(
			Error.to_string().starts_with("Parse errors:"),

			"unexpected error: {Error}"
		);
	}
}
