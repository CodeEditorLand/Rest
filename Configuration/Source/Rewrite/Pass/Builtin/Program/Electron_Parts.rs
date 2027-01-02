//! # Rewrite::Pass::Builtin::Program::Electron_Parts: the imports and wrapper of the compiled `Builtin/Electron` program, split at its marker: import lines after the `URI` import anchor and a wrapper at the module tail

/// The imports and wrapper of the compiled `Builtin/Electron` program, split
/// at its marker: the import lines inserted after the `URI` import anchor and
/// the wrapper appended at the module tail.
///
/// The split point is the marker comment's OXC `Comment` span, not a byte
/// search for the marker text.
pub(crate) fn Fn() -> (String, String) {
	let Program = Electron_Program();

	static CACHE: LazyLock<Mutex<Option<(String, (String, String))>>> =
		LazyLock::new(|| Mutex::new(None));

	let mut Cached =
		CACHE.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some((Source, Result)) = Cached.as_ref() {
		if Source == &Program {
			return Result.clone();
		}
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Program,
		SourceType::ts().with_commonjs(true),
	);

	if !Parsed.diagnostics.has_errors() {
		for Each in &Parsed.program.comments {
			let Span = Each.span;

			let Some(Raw) = Program.get(Span.start as usize..Span.end as usize)
			else {
				continue;
			};

			if Raw.contains("LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON") {
				let Result = (
					Program[..Span.start as usize].to_string(),
					Program[Span.start as usize..].to_string(),
				);

				*Cached = Some((Program.clone(), Result.clone()));

				return Result;
			}
		}
	}

	let Result = (String::new(), Program);

	*Cached = Some((Result.1.clone(), Result.clone()));

	Result
}

use std::{
	path::{Path, PathBuf},
	sync::{LazyLock, Mutex},
};

use Syntactic::TypeScript::Oxc::{Allocator, SourceType};

use crate::Rewrite::Pass::Builtin::{
	Constants::ElectronMarker::Const as ElectronMarker,
	Program::Electron_Program::Fn as Electron_Program,
};
