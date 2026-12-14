//! # Classify::SourceType: the language a file path names
//!
//! ## What this is
//!
//! The one mapping from a file path's extension to the OXC `SourceType` the
//! parser is handed.
//!
//! ## Why it exists
//!
//! Three modules each wrote this mapping and they did not agree.
//! `Compiler::Parse` answered `tsx()` for `.tsx`, `mjs()` for `.mjs`, `cjs()`
//! for `.cjs` and `jsx()` for `.jsx`; `Strip` tested only `.ts`/`.mts` and
//! called everything else unambiguous; `Substitute::Infer` matched the middle
//! set but folded `.jsx` into unambiguous JavaScript.
//!
//! So a `.tsx` module parsed as TSX on the compile path and as plain
//! JavaScript on the rewrite and inference paths, where its JSX is a syntax
//! error - and a `.jsx` module compiled but could not be inferred. One
//! question, three answers, and no call site named the others, so nothing
//! pointed at the divergence.
//!
//! ## What it refuses
//!
//! - A guess: an extension it does not know is unambiguous JavaScript, never
//!   TypeScript. Guessing TS turns a plain `.js` file's valid syntax into a
//!   parse error.
//! - A second copy: there is one mapping, so a language cannot be enabled on
//!   one path through the pipeline and not another.
//! - A `ends_with` test: the extension is read as a path component, so a
//!   directory named `ts` and a file named `foo.ts.map` are both read right.

use oxc_span::SourceType;

/// The source type the file's extension names.
pub fn Fn(FilePath:&str) -> SourceType {
	let Extension = std::path::Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" => SourceType::ts(),

		"tsx" => SourceType::tsx(),

		"mjs" => SourceType::mjs(),

		"cjs" => SourceType::cjs(),

		"js" => SourceType::unambiguous(),

		"jsx" => SourceType::jsx(),

		_ => SourceType::unambiguous(),
	}
}
