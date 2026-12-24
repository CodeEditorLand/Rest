//! # Configuration::Request::Effective::Fn: read the declared settings
//!
//! ## Contract
//!
//! - `Fn(EditorRoot) -> Option<Declared>`: reads `src/tsconfig.base.json` and,
//!   when readable, `src/tsconfig.json`, merges the second over the first, and
//!   returns the declared settings; `ExtendsResolved` is true only when the
//!   second file was read.
//! - Refuses a missing or malformed base document: `None` (mechanism: `Option`
//!   from `Read`).
//!
//! ## Limits
//!
//! - Only the two files are read; an `extends` key is not parsed, and
//!   `ExtendsResolved` records only whether `src/tsconfig.json` was read.

use std::path::Path;

use super::Merge;
use super::Model::Declared::Struct as Declared;
use super::Read;

/// Read the declared settings of a pinned Editor source tree.
pub fn Fn(EditorRoot:&Path) -> Option<Declared> {
	let Base = Read::Fn(&EditorRoot.join("src/tsconfig.base.json"))?;

	let Extending = Read::Fn(&EditorRoot.join("src/tsconfig.json"));

	let mut Settings =
		Declared { ExtendsResolved:false, ..Declared::default() };

	Merge::Fn(&mut Settings, &Base);

	match Extending {
		Some(Each) => {
			Merge::Fn(&mut Settings, &Each);

			Settings.ExtendsResolved = true;
		},

		None => {},
	}

	Some(Settings)
}
