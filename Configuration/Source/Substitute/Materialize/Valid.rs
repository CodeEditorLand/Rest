//! # Substitute::Materialize::Valid: whether a logical module identity is root-relative and stays inside it

/// Whether a logical module identity is root-relative and stays inside it.
pub(crate) fn Fn(Module: &str) -> Result<(), String> {
	match Module.trim().is_empty() {
		true => {
			return Err("a module identity is empty".to_string());
		},

		false => {},
	}

	let Replaced = Spatial::Path::Slash::Fn(Module);

	match Replaced.starts_with('/') {
		true => {
			return Err(
				"a module identity must be relative to its root".to_string()
			);
		},

		false => {},
	}

	let Head: Vec<char> = Replaced.chars().take(2).collect();

	match Head.len() == 2 && Head[1] == ':' {
		true => {
			return Err("a module identity must not name a filesystem volume"
				.to_string());
		},

		false => {},
	}

	for Segment in Replaced.split('/') {
		match Segment == ".." {
			true => {
				return Err("a module identity must not traverse above its \
				            root"
					.to_string());
			},

			false => {},
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::Type;
