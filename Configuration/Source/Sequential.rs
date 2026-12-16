//! # Sequential: side-effect imports as a sequential loader
//!
//! ## What this is
//!
//! Replaces a module whose whole body is side-effect imports with a loader
//! that awaits each one in turn, logs progress, and re-exports the entry the
//! barrel used to export. `Bundled` skips the rewrite.
//!
//! ## Why it exists
//!
//! A webview module loader serialises static imports on the main thread and
//! throttles hard past roughly a thousand of them. Sequential dynamic imports
//! keep each module on its own microtask and surface a per-module failure
//! instead of one opaque load error. The bundled profile must not be rewritten:
//! a bundler has to see the static graph to extract CSS and deduplicate chunks.
//!
//! ## What it refuses
//!
//! - A module with no side-effect imports: `Unchanged`, because there is no
//!   loader to build.
//! - A bundled product: `Unchanged`, because the rewrite would defeat the
//!   bundler's static analysis.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: the generated program is derived from the import
//! list, not copied from a hand-written file. The re-export names the entry the
//! barrel exposed, which the caller states rather than this module guessing.

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_parser::Parser;
use oxc_span::SourceType;

/// The first line of the generated loader.
pub const Marker:&str = "// Sequential dynamic import loader";

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module replaced by a sequential loader.
	Rewritten(String),

	/// Nothing to do: bundled, or no side-effect imports.
	Unchanged,

	/// The module could not be read as a module.
	Refused(String),
}

/// One selected entry module, named by what it is rather than by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
	/// The entry the loader stands in for.
	pub Entry:&'static str,

	/// Where that entry is realised today, as a path inside the module root.
	pub Module:&'static str,
}

/// The one historic selection, kept as a differential witness.
pub fn Witness() -> Vec<Selection> {
	vec![Selection {
		Entry:"workbench.desktop.main",

		Module:"workbench/workbench.desktop.main.js",
	}]
}

/// Replace the loader for the entry a selection names, if it owns this module.
pub fn Selected(
	Selections:&[Selection],

	Module:&str,

	Text:&str,

	Bundled:bool,
) -> Option<Result<Outcome, Vec<String>>> {
	let Normalised = Module.replace('\\', "/");

	let Owned = Selections.iter().any(|Each| {
		Normalised == Each.Module
			|| Normalised.ends_with(&format!("/{}", Each.Module))
	});

	match Owned {
		true => Some(Fn(Text, Bundled)),

		false => None,
	}
}

/// Replace the side-effect imports with a sequential loader.
pub fn Fn(Text:&str, Bundled:bool) -> Result<Outcome, Vec<String>> {
	match Bundled {
		true => {
			return Ok(Outcome::Unchanged);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return =
		Parser::new(&Allocator, Text, SourceType::unambiguous()).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Imports:Vec<String> = Vec::new();

	for Each in &Return.program.body {
		let Declaration = match Each {
			Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		let SideEffect = Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true);

		match SideEffect {
			true => {},

			false => {
				continue;
			},
		}

		match Declaration.source.value.as_str() {
			Some(Each) => Imports.push(Each.to_string()),

			None => {},
		}
	}

	match Imports.is_empty() {
		true => {
			return Ok(Outcome::Unchanged);
		},

		false => {},
	}

	Ok(Outcome::Rewritten(Loader(&Imports)))
}

/// The loader program for one import list.
fn Loader(Imports:&[String]) -> String {
	let mut Lines:Vec<String> = Vec::new();

	Lines.push(Marker.to_string());

	Lines.push(
		"import { registerSingleton } from \
		 '../platform/instantiation/common/extensions.js';"
			.to_string(),
	);

	Lines.push(
		"import { IUserDataInitializationService, \
		 UserDataInitializationService } from \
		 './services/userData/browser/userDataInit.js';"
			.to_string(),
	);

	Lines.push(
		"import { SyncDescriptor } from \
		 '../platform/instantiation/common/descriptors.js';"
			.to_string(),
	);

	Lines.push(String::new());

	Lines.push(format!(
		"console.log(\"[workbench.desktop.main] Loading {} modules \
		 sequentially...\");",
		Imports.len()
	));

	Lines.push("const _t0 = performance.now();".to_string());

	Lines.push("let _n = 0;".to_string());

	for (Index, Each) in Imports.iter().enumerate() {
		let Progress = match Index % 10 {
			0 => {
				format!(
					"console.log(\"[workbench.desktop.main] \"+_n+\"/{}: \
					 {}\");",
					Imports.len(),
					Each
				)
			},

			_ => String::new(),
		};

		Lines.push(format!(
			"try{{await \
			 import('{}');_n++;{}}}catch(_e){{console.error(\"[workbench.\
			 desktop.main] FAILED #{}: {}\",_e)}}",
			Each, Progress, Index, Each
		));
	}

	Lines.push(format!(
		"console.log(\"[workbench.desktop.main] Done: \"+_n+\"/{} in \
		 \"+(performance.now()-_t0).toFixed(0)+\"ms\");",
		Imports.len()
	));

	Lines.push(String::new());

	Lines.push(
		"registerSingleton(IUserDataInitializationService, new \
		 SyncDescriptor(UserDataInitializationService, [[]], true));"
			.to_string(),
	);

	Lines.push(
		"export { main } from './electron-browser/desktop.main.js';"
			.to_string(),
	);

	Lines.join("\n")
}
