//! # Define::Folding::Fold_Once: one fold pass over one text

/// One fold pass over one text.
pub(in crate::Define) fn Fn(
	Text:&str,

	Path:&str,
) -> Result<Option<String>, Vec<String>> {
	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Path);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Folder = Folder { Edits:Vec::new(), Text };

	Syntactic::TypeScript::Traverse::Fn(&Return.program, &mut Folder);

	match Folder.Edits.is_empty() {
		true => Ok(None),

		false => {
			match Patch::Fn::Fn(Text, &Folder.Edits) {
				Ok(Each) => Ok(Some(Each)),

				Err(Each) => {
					Err(vec![format!("define fold refused: {Each:?}")])
				},
			}
		},
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Traverse::Visit;

use crate::Patch;
use super::Folder::Struct as Folder;
