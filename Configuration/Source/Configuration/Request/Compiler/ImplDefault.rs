//! # Configuration::Request::Compiler::ImplDefault: the standalone compiler defaults
//!
//! ## Contract
//!
//! - `Default`: `Target` `esnext`, `Module` `commonjs`, `ModuleFormat` `None`,
//!   `ExperimentalDecorators` true, `JSX` false, and every other flag false.
//!
//! ## Limits
//!
//! - The standalone default preserves what each file already wrote; `From`
//!   derives the format from `Module`.

impl Default for RequestCompilerRow {
	fn default() -> Self {
		Self {
			// Off keeps the bytes Rest emits today (comment-free modules);
			// upstream declares `removeComments: false`, which `From` inherits.
			Comments: false,

			// TypeScript's default, and VS Code's: its pinned
			// `tsconfig.base.json` sets `experimentalDecorators` but never
			// `emitDecoratorMetadata`. Emitting metadata adds a helper import
			// per decorated file - 3,173 of 12,389 in this tree - for a value
			// nothing reads.
			EmitDecoratorsMetadata: false,

			// VS Code's pinned `tsconfig.base.json` enables it; without it a
			// parameter decorator such as `@ILogService` reaches the output
			// verbatim and the emitted file is not JavaScript.
			ExperimentalDecorators: true,

			Minify: false,

			Mangle: false,

			// JSX is only enabled by a declared `compilerOptions.jsx` option,
			// the explicit `--JSX` flag, or a `.tsx`/`.jsx` path.
			JSX: false,

			Module: "commonjs".to_string(),

			// Derived from `Module` by `From` and the CLI; the standalone
			// default preserves what each file already wrote.
			ModuleFormat: ModuleFormat::ConfigurationModuleFormat::None,

			// VS Code's pinned `src/tsconfig.json` declares `sourceMap: false`.
			SourceMap: false,

			Target: "esnext".to_string(),

			// Compiled output is ordinary JavaScript unless the caller names
			// it a generated tree (the Configuration modules are tracked).
			Generated: false,

			// VS Code compatibility: the assignment form, which its pinned
			// tsconfig declares as `useDefineForClassFields: false`.
			UseDefineForClassFields: false,
		}
	}
}

use crate::Configuration::ModuleFormat;
use super::RequestCompilerRow;
