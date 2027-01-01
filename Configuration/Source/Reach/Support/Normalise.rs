//! # Reach::Support::Normalise: collapse .. and . without touching the filesystem

/// Collapse `..` and `.` without touching the filesystem.
pub(in crate::Reach) fn Fn(Path: &Path) -> Option<PathBuf> {
	let mut Out: Vec<Component> = Vec::new();

	for Each in Path.components() {
		match Each {
			Component::CurDir => {},

			Component::ParentDir => {
				match Out.last() {
					Some(Component::Normal(_)) => {
						Out.pop();
					},

					_ => Out.push(Each),
				}
			},

			_ => Out.push(Each),
		}
	}

	let mut Result = PathBuf::new();

	for Each in Out {
		Result.push(Each.as_os_str());
	}

	Some(Result)
}

use std::path::{Component, Path, PathBuf};
