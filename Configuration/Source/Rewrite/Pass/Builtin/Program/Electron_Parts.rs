//! # Rewrite::Pass::Builtin::Program::Electron_Parts

/// The imports and wrapper of the compiled `Builtin/Electron` program, split
/// at its marker: the import lines inserted after the `URI` import anchor and
/// the wrapper appended at the module tail.
///
/// The split point is the marker comment's OXC `Comment` span, not a byte
/// search for the marker text.
pub(crate) fn Fn() -> (String, String) {
	let Program = Electron_Program();

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Program,
		SourceType::ts().with_commonjs(true),
	);

	if !Parsed.diagnostics.has_errors() {
		for Each in &Parsed.program.comments {
			let Span = Each.span;

			let Some(Raw) =
				Program.get(Span.start as usize..Span.end as usize)
			else {
				continue;
			};

			if Raw.contains("LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON") {
				return (
					Program[..Span.start as usize].to_string(),
					Program[Span.start as usize..].to_string(),
				);
			}
		}
	}

	(String::new(), Program)
}

use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::Rewrite::Pass::Builtin::{
	Constants::ElectronMarker::Const as ElectronMarker,
	Program::Electron_Program::Fn as Electron_Program,
};
