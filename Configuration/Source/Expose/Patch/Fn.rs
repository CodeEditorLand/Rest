//! # Expose::Patch::Fn: patch one module, if it is one of the three that create a workbench

use oxc_allocator::Allocator;
use oxc_ast_visit::Visit;

use super::Anchors::Struct as Anchors;
use super::Marker::Const as Marker;
use super::Outcome::Enum as Outcome;
use super::Owns::Fn as Owns;

/// Patch one module, if it is one of the three that create a workbench.
pub fn Fn(Text:&str, Path:&str) -> Outcome {
	match Text.contains(Marker) {
		true => {
			return Outcome::Unchanged;
		},

		false => {},
	}

	if !Owns(Path) {
		return Outcome::Unchanged;
	}

	let Normalised = Path.replace('\\', "/");

	let Desktop =
		Normalised.ends_with("vs/workbench/electron-browser/desktop.main.js");

	let Factory = Normalised.ends_with("vs/workbench/browser/web.factory.js");

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Path);

	if !Parsed.diagnostics.is_empty() {
		return Outcome::Unchanged;
	}

	let mut Finder =
		Anchors { Desktop, Factory, Import:None, Ready:None, Startup:None };

	Finder.visit_program(&Parsed.program);

	let (Import, Injection) = match Finder.Import {
		Some(At) => {
			(
				At,
				match (Finder.Desktop, Finder.Factory) {
					(true, _) => {
						"\nimport { ExposeAccessor as __CEL_ExposeAccessor } \
						 from '../browser/CELExposeAccessor.js';"
					},

					(false, true) => {
						"\nimport { ExposeAccessor as __CEL_ExposeAccessor, \
						 OnWorkbenchReady as __CEL_OnWorkbenchReady } \
						 from './CELExposeAccessor.js';"
					},

					(false, false) => {
						"\nimport { ExposeAccessor as __CEL_ExposeAccessor } \
						 from './CELExposeAccessor.js';"
					},
				},
			)
		},

		None => {
			return Outcome::Unchanged;
		},
	};

	// Insertions run back to front so every offset stays valid.
	let mut Edits:Vec<(usize, &'static str)> = vec![(Import, Injection)];

	match (Finder.Factory, Finder.Ready, Finder.Startup) {
		(true, Some(At), _) => {
			Edits.push((At, "\n        __CEL_OnWorkbenchReady(workbench);"));
		},

		(false, _, Some(At)) => {
			Edits.push((
				At,
				"\n        __CEL_ExposeAccessor(instantiationService);",
			));
		},

		_ => {
			return Outcome::Unchanged;
		},
	}

	Edits.sort_by(|Left, Right| Right.0.cmp(&Left.0));

	let mut Out = Text.to_string();

	for (At, Text) in Edits {
		Out.insert_str(At, Text);
	}

	Outcome::Rewritten(Out)
}
