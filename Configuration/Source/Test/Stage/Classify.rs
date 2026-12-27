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
//!     `Sinon`, `Sinon_Test`, `Css` (a runtime import whose specifier ends in
//!     `.css`), `File_Access` (a word-boundary `FileAccess`/`IFileAccess`
//!     reference) and `Fixture` (a `fixtures/`-style path, `testData`,
//!     `__fixtures__` or `__dirname` reference).
//! - `MUST` ignore comments, ordinary string literals and template literals
//!   when looking for imports: `require('fs')` inside a test fixture string is
//!   not a dependency (mechanism: `Tokens` skips comments and template bodies
//!   and only `Specifiers` turns import/require syntax into specifiers).
//! - `MUST` ignore type-only imports (`import type ...`, `export type ...`):
//!   they are elided by the TypeScript transform and are not runtime
//!   dependencies (mechanism: the token scan stops at `type`).
//!
//! ## Limits
//!
//! - The flags are direct dependencies of the test module itself, not of its
//!   transitive imports. A helper's node builtin does not flag the test that
//!   imports the helper.
//! - `Fixture` is a path-convention heuristic, not a resolved file check; the
//!   manifest's `fixture` flag is a signal, not proof that every referenced
//!   asset was staged.
//! - A mixed `import { type A, B } from 'x'` is treated as a runtime import;
//!   only an all-type `import type`/`export type` statement is ignored.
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
	pub Css:bool,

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

	let Node = Node_Runner && !Requirements.Electron && !Requirements.Css;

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
	let Tokens = Tokens(Source);

	let mut Requirements = Requirements {
		File_Access:Contains_Word(Source, "FileAccess")
			|| Contains_Word(Source, "IFileAccess"),

		Fixture:Has_Fixture_Reference(Source),

		..Requirements::default()
	};

	for Specifier in Specifiers(&Tokens) {
		if Specifier.ends_with(".css") {
			Requirements.Css = true;
		}

		if Is_Node_Builtin(Specifier) {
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

/// One lexical token that matters for import detection. String content is the
/// raw text between the quotes (no escape decoding is needed for specifiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token<'a> {
	Ident(&'a str),

	String(&'a str),

	Punct(char),
}

/// Split source into identifiers, quoted strings and punctuation, dropping
/// comments and template literals. Template bodies are dropped whole so a
/// `require('fs')` inside a template-literal fixture string is not an import.
fn Tokens<'a>(Source:&'a str) -> Vec<Token<'a>> {
	let Bytes = Source.as_bytes();

	let mut Tokens:Vec<Token<'a>> = Vec::new();

	let mut Index = 0usize;

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		match Byte {
			b'/' if Index + 1 < Bytes.len() && Bytes[Index + 1] == b'/' => {
				Index += 2;

				while Index < Bytes.len() && Bytes[Index] != b'\n' {
					Index += 1;
				}
			},

			b'/' if Index + 1 < Bytes.len() && Bytes[Index + 1] == b'*' => {
				Index += 2;

				while Index + 1 < Bytes.len()
					&& !(Bytes[Index] == b'*' && Bytes[Index + 1] == b'/')
				{
					Index += 1;
				}

				Index = (Index + 2).min(Bytes.len());
			},

			b'\'' | b'"' => {
				let Quote = Byte;

				let Start = Index + 1;

				Index += 1;

				while Index < Bytes.len() {
					if Bytes[Index] == b'\\' {
						Index = (Index + 2).min(Bytes.len());

						continue;
					}

					if Bytes[Index] == Quote {
						break;
					}

					Index += 1;
				}

				let End = Index.min(Bytes.len());

				if let Some(Text) = Source.get(Start..End) {
					Tokens.push(Token::String(Text));
				}

				Index = (Index + 1).min(Bytes.len());
			},

			b'`' => {
				Index += 1;

				while Index < Bytes.len() {
					if Bytes[Index] == b'\\' {
						Index = (Index + 2).min(Bytes.len());

						continue;
					}

					if Bytes[Index] == b'`' {
						Index += 1;

						break;
					}

					Index += 1;
				}
			},

			_ if Is_Ident_Start(Byte) => {
				let Start = Index;

				Index += 1;

				while Index < Bytes.len() && Is_Ident_Continue(Bytes[Index]) {
					Index += 1;
				}

				if let Some(Text) = Source.get(Start..Index) {
					Tokens.push(Token::Ident(Text));
				}
			},

			_ if Byte < 128 => {
				if Byte.is_ascii_whitespace() {
					Index += 1;

					continue;
				}

				Tokens.push(Token::Punct(Byte as char));

				Index += 1;
			},

			_ => {
				Index += Source[Index..]
					.chars()
					.next()
					.map(|Each| Each.len_utf8())
					.unwrap_or(1);
			},
		}
	}

	Tokens
}

/// The runtime module specifiers in one token stream: `import 'x'`,
/// `import ... from 'x'`, `export ... from 'x'`, `import('x')` and
/// `require('x')`. Type-only `import type`/`export type` statements are
/// ignored.
fn Specifiers<'a>(Tokens:&[Token<'a>]) -> Vec<&'a str> {
	let mut Specifiers:Vec<&'a str> = Vec::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		match Tokens[Index] {
			Token::Ident("import") => {
				let Previous_Dot =
					Index > 0 && matches!(Tokens[Index - 1], Token::Punct('.'));

				if Previous_Dot {
					Index += 1;

					continue;
				}

				match Tokens.get(Index + 1) {
					Some(Token::String(Each)) => {
						Specifiers.push(Each);

						Index += 2;
					},

					Some(Token::Punct('(')) => {
						if let Some(Token::String(Each)) = Tokens.get(Index + 2)
						{
							Specifiers.push(Each);
						}

						Index += 3;
					},

					Some(Token::Punct('.')) => {
						Index += 2;
					},

					Some(Token::Ident("type")) => {
						Index = Skip_Statement(Tokens, Index + 1);
					},

					_ => {
						match Find_From(Tokens, Index + 1) {
							Some((Each, Next)) => {
								Specifiers.push(Each);

								Index = Next;
							},

							None => {
								Index += 1;
							},
						}
					},
				}
			},

			Token::Ident("export") => {
				match Tokens.get(Index + 1) {
					Some(Token::Ident("type")) => {
						Index = Skip_Statement(Tokens, Index + 1);
					},

					Some(Token::Punct('*')) | Some(Token::Punct('{')) => {
						match Find_From(Tokens, Index + 1) {
							Some((Each, Next)) => {
								Specifiers.push(Each);

								Index = Next;
							},

							None => {
								Index += 1;
							},
						}
					},

					_ => {
						Index += 1;
					},
				}
			},

			Token::Ident("require") => {
				let Previous_Dot =
					Index > 0 && matches!(Tokens[Index - 1], Token::Punct('.'));

				if !Previous_Dot
					&& matches!(Tokens.get(Index + 1), Some(Token::Punct('(')))
				{
					if let Some(Token::String(Each)) = Tokens.get(Index + 2) {
						Specifiers.push(Each);
					}
				}

				Index += 1;
			},

			_ => {
				Index += 1;
			},
		}
	}

	Specifiers
}

/// Find the string after a `from` keyword, stopping at a statement boundary.
fn Find_From<'a>(Tokens:&[Token<'a>], Start:usize) -> Option<(&'a str, usize)> {
	let Limit = (Start + 256).min(Tokens.len());

	let mut Index = Start;

	while Index < Limit {
		match Tokens[Index] {
			Token::Punct(';') => {
				return None;
			},

			Token::Ident("from") => {
				if let Some(Token::String(Each)) = Tokens.get(Index + 1) {
					return Some((Each, Index + 2));
				}

				return None;
			},

			Token::Ident("import") | Token::Ident("export")
				if Index > Start =>
			{
				return None;
			},

			_ => {
				Index += 1;
			},
		}
	}

	None
}

/// Skip a type-only import/export statement through its terminating `;` (or
/// the next statement keyword when the semicolon is omitted).
fn Skip_Statement(Tokens:&[Token<'_>], Start:usize) -> usize {
	let Limit = (Start + 256).min(Tokens.len());

	let mut Index = Start;

	while Index < Limit {
		match Tokens[Index] {
			Token::Punct(';') => {
				return Index + 1;
			},

			Token::Ident("import") | Token::Ident("export")
				if Index > Start =>
			{
				return Index;
			},

			_ => {
				Index += 1;
			},
		}
	}

	Limit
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

fn Is_Ident_Start(Byte:u8) -> bool {
	Byte.is_ascii_alphabetic() || Byte == b'_' || Byte == b'$'
}

fn Is_Ident_Continue(Byte:u8) -> bool {
	Byte.is_ascii_alphanumeric() || Byte == b'_' || Byte == b'$'
}
