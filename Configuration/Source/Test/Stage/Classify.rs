//! # Test::Stage::Classify: the upstream runner eligibility and direct
//! requirements of one unit-test module
//!
//! ## Contract
//!
//! - `Fn(<Module>, <Source>) -> Struct`: classifies one compiled unit module id
//!   (`vs/.../*.test`) from its path and source text:
//!   - `Layer`: the existing `Layer::Fn` value (`common`, `browser`, `node`,
//!     `electron`, `unknown`);
//!   - `Host`: the upstream unit runners that select the module and can run its
//!     direct requirements:
//!     - `Node`: the upstream node runner's `**/test/**/*.test.js` glob minus
//!       its excluded layer segments (`browser`, `electron-*`) and its named
//!       exclusions (`nativeModules.test`, `storage.test`,
//!       `workbench/contrib/testing/test/**`, `sessions/test/web.test`), and
//!       false for a direct `electron` import or a direct CSS import (Node
//!       cannot load either);
//!     - `Browser`: the upstream browser runner's `**/*.test.js` glob minus its
//!       excluded layer segments (`node`, `electron-*`), and false for a direct
//!       node-builtin import or a direct `electron` import;
//!     - `Electron`: the upstream electron runner's `**/test/**/*.test.js` glob
//!       (every unit module under a `test` directory);
//!     - `Electron_Only`: `Electron && !Node && !Browser`.
//!   - `Requirements`: direct dependency flags read from the module's own
//!     source: `Node_Builtin` (a runtime import of a Node builtin; bare
//!     `assert` is excluded because the harness import map resolves it to the
//!     vendored browser shim and Node resolves it to its builtin), `Electron`,
//!     `Sinon`, `Sinon_Test`, `CSS` (a runtime import whose specifier ends in
//!     `.css`), `File_Access` (a word-boundary `FileAccess`/`IFileAccess`
//!     reference) and `Fixture` (a `fixtures/`-style path, `testData`,
//!     `__fixtures__` or `__dirname` reference).
//! - `MUST` read runtime module specifiers from the parsed OXC AST through
//!   `Syntactic::TypeScript::Parse::File::Fn` and the shared
//!   `Syntactic::TypeScript::Traverse` visitor: static `import`/`export ...
//!   from`, dynamic `import('x')` and `require('x')` calls are collected from
//!   the real syntax tree, so comments, ordinary string literals, template
//!   literals and member calls such as `object.require('fs')` are never
//!   dependencies.
//! - `MUST` ignore type-only imports and re-exports (`import type ...`, `export
//!   type ... from`, `export type * from`): they are elided by the TypeScript
//!   transform and are not runtime dependencies (mechanism: the visitor keeps
//!   only `ImportOrExportKind::Value` declarations).
//!
//! ## Limits
//!
//! - The flags are direct dependencies of the test module itself, not of its
//!   transitive imports. A helper's node builtin does not flag the test that
//!   imports the helper.
//! - `Fixture` is a path-convention heuristic and `File_Access` a word-boundary
//!   identifier scan, not a resolved reference check; the manifest's `fixture`
//!   flag is a signal, not proof that every referenced asset was staged.
//! - A mixed `import { type A, B } from 'x'` is treated as a runtime import;
//!   only an all-type `import type`/`export type` declaration is ignored.
//!
//! Because: the driver chooses a host from the module's upstream layer and
//! direct requirements, and the manifest must say which upstream runners can
//! actually load the module rather than listing a wishful host list.

/// The upstream runners that select a module and can run its requirements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Host {

	/// The upstream node runner selects and can run this module.
	pub Node:bool,

	/// The upstream browser runner selects and can run this module.
	pub Browser:bool,

	/// The upstream electron runner selects this module.
	pub Electron:bool,

	/// Only the electron runner can run this module.
	pub Electron_Only:bool,
}

/// The direct dependencies found in the module's own source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Requirements {

	/// A runtime import of a Node builtin (bare `assert` excluded).
	pub Node_Builtin:bool,

	/// A runtime import of `electron` or `original-fs`.
	pub Electron:bool,

	/// A runtime import of `sinon`.
	pub Sinon:bool,

	/// A runtime import of `sinon-test`.
	pub Sinon_Test:bool,

	/// A runtime import of a `.css` module.
	pub CSS:bool,

	/// A `FileAccess`/`IFileAccess` reference.
	pub File_Access:bool,

	/// A fixture path convention (`fixtures/`, `testData`, `__dirname`, ...).
	pub Fixture:bool,
}

/// One module's layer, host eligibility and direct requirements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {

	/// The upstream layer (same value as `Layer::Fn`).
	pub Layer:&'static str,

	/// Which upstream unit runners can load this module.
	pub Host:Host,

	/// The direct dependency flags of this module's own source.
	pub Requirements:Requirements,
}

/// Classify one unit module from its module id and source text.
pub fn Fn(Module:&str, Source:&str) -> Struct {

	let Requirements = Requirements_Of(Source);

	let Layer = super::Layer::Fn(Module);

	let Segments:Vec<&str> = Module.split('/').collect();

	let Has_Test = Segments.iter().any(|Each| *Each == "test");

	let Node_Excluded_Segment = Segments.iter().any(|Each| {
		matches!(
			*Each,
			"browser"
				| "electron-browser"
				| "electron-main"
				| "electron-utility"
		)
	});

	let Browser_Excluded_Segment = Segments.iter().any(|Each| {
		matches!(
			*Each,
			"node" | "electron-browser" | "electron-main" | "electron-utility"
		)
	});

	let Node_Named_Exclusion = Module
		== "vs/platform/environment/test/node/nativeModules.test"
		|| Module == "vs/base/parts/storage/test/node/storage.test"
		|| Module.starts_with("vs/workbench/contrib/testing/test/")

		|| Module == "vs/sessions/test/web.test";

	let Node_Runner =
		Has_Test && !Node_Excluded_Segment && !Node_Named_Exclusion;

	let Browser_Runner = !Browser_Excluded_Segment;

	let Electron_Runner = Has_Test;

	let Node = Node_Runner && !Requirements.Electron && !Requirements.CSS;

	let Browser =
		Browser_Runner && !Requirements.Node_Builtin && !Requirements.Electron;

	let Electron = Electron_Runner;

	Struct {
		Layer,

		Host:Host {
			Browser,

			Electron,

			Electron_Only:Electron && !Node && !Browser,

			Node,
		},

		Requirements,
	}
}

/// The direct requirements read from one source text.
fn Requirements_Of(Source:&str) -> Requirements {

	let mut Requirements = Requirements {
		File_Access:Contains_Word(Source, "FileAccess")

			|| Contains_Word(Source, "IFileAccess"),

		Fixture:Has_Fixture_Reference(Source),

		..Requirements::default()
	};

	for Specifier in Runtime_Specifiers(Source) {
		if Specifier.ends_with(".css") {
			Requirements.CSS = true;
		}

		if Is_Node_Builtin(&Specifier) {
			Requirements.Node_Builtin = true;
		}

		if Specifier == "electron"
			|| Specifier.starts_with("electron/")

			|| Specifier == "original-fs"
		{
			Requirements.Electron = true;
		}

		if Specifier == "sinon" || Specifier.starts_with("sinon/") {
			Requirements.Sinon = true;
		}

		if Specifier == "sinon-test" || Specifier.starts_with("sinon-test/") {
			Requirements.Sinon_Test = true;
		}
	}

	Requirements
}

/// Every runtime module specifier in one source text, collected by walking the
/// OXC AST with the shared TypeScript parser/traverser.
fn Runtime_Specifiers(Source:&str) -> Vec<String> {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Source,

		"land-test-module.ts",
	);

	let mut Collector = Specifier_Collector { Out:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	Collector.Out
}

/// Collects value-only runtime specifiers: static imports/re-exports, dynamic
/// `import('x')` expressions and `require('x')` calls.
struct Specifier_Collector {

	Out:Vec<String>,
}

impl<'a> Visit<'a> for Specifier_Collector {

	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		if It.import_kind == ImportOrExportKind::Value {
			if let Some(Each) = It.source.value.as_str() {
				self.Out.push(Each.to_string());
			}
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It:&ExportAllDeclaration<'a>) {
		if It.export_kind == ImportOrExportKind::Value {
			if let Some(Each) = It.source.value.as_str() {
				self.Out.push(Each.to_string());
			}
		}

		walk::walk_export_all_declaration(self, It);
	}

	fn visit_export_from_declaration(&mut self, It:&ExportFromDeclaration<'a>) {
		if It.export_kind == ImportOrExportKind::Value {
			if let Some(Each) = It.source.value.as_str() {
				self.Out.push(Each.to_string());
			}
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::Identifier(Callee) = &It.callee {
			if Callee.name.as_str() == "require" {
				if let Some(Argument::StringLiteral(One)) = It.arguments.first()

				{
					if let Some(Each) = One.value.as_str() {
						self.Out.push(Each.to_string());
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_import_expression(&mut self, It:&ImportExpression<'a>) {
		if let Expression::StringLiteral(Each) = &It.source {
			if let Some(Text) = Each.value.as_str() {
				self.Out.push(Text.to_string());
			}
		}

		walk::walk_import_expression(self, It);
	}
}

/// Whether a specifier names a Node builtin. Bare `assert` is deliberately
/// excluded: Node resolves it to `assert`, while the browser harness import map
/// resolves it to the vendored upstream shim, so it is not a node-only
/// dependency.
fn Is_Node_Builtin(Specifier:&str) -> bool {

	let Name = Specifier.strip_prefix("node:").unwrap_or(Specifier);

	let Head = Name.split('/').next().unwrap_or("");

	matches!(
		Head,

		"fs" | "path"
			| "os"
			| "util"
			| "events"
			| "stream"
			| "child_process"
			| "url"
			| "crypto"
			| "http"
			| "https"
			| "net"
			| "zlib"
			| "buffer"
			| "process"
			| "module"
			| "worker_threads"
			| "v8"
			| "vm"
			| "tty"
			| "readline"
			| "dns"
			| "querystring"
			| "string_decoder"
			| "timers"
			| "tls"
			| "dgram"
			| "cluster"
			| "inspector"
			| "perf_hooks"
			| "async_hooks"
			| "constants"
			| "domain"
			| "punycode"
			| "repl"
			| "trace_events"
			| "wasi"
			| "diagnostics_channel"
			| "sea"
			| "sqlite"
	)
}

/// Whether `Word` occurs as an identifier-like word in `Text`.
fn Contains_Word(Text:&str, Word:&str) -> bool {

	let mut Start = 0usize;

	while let Some(Index) = Text[Start..].find(Word) {
		let At = Start + Index;

		let Before = Text[..At].chars().next_back();

		let After = Text[At + Word.len()..].chars().next();

		let Word_Char = |Each:Option<char>| {
			Each.map(|Each| Each.is_ascii_alphanumeric() || Each == '_')
				.unwrap_or(false)
		};

		if !Word_Char(Before) && !Word_Char(After) {
			return true;
		}

		Start = At + Word.len();
	}

	false
}

/// Whether the source names a fixture by an upstream path convention.
fn Has_Fixture_Reference(Source:&str) -> bool {

	[
		"fixtures/",

		"fixtures\\",

		"fixtures'",

		"fixtures\"",

		"fixture/",

		"fixture\\",

		"fixture'",

		"fixture\"",

		"testData",

		"test-data",

		"__fixtures__",

		"__dirname",
	]
	.iter()
	.any(|Each| Source.contains(Each))
}

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			Argument,
			CallExpression,
			ExportAllDeclaration,
			ExportFromDeclaration,
			Expression,
			ImportDeclaration,
			ImportExpression,
			ImportOrExportKind,
		},
	},
	Traverse::{Visit, walk},
};
