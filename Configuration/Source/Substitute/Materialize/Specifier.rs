//! # Substitute::Materialize::Specifier: the relative ESM specifier from the original module to the provider

/// The relative ESM specifier from the original module to the provider.
///
/// Returns `None` when the provider is not reachable from the original
/// module without leaving the module root.
pub fn Fn(OriginalModule: &str, ProviderModule: &str) -> Option<String> {
	let From = Segments(OriginalModule);

	let To = Segments(ProviderModule);

	// A module needs a directory before a relative path exists at all.
	if From.len() < 2 || To.is_empty() {
		return None;
	}

	let Directory = &From[..From.len() - 1];

	let mut Shared = 0;

	while Shared < Directory.len()
		&& Shared + 1 < To.len()
		&& Directory[Shared] == To[Shared]
	{
		Shared += 1;
	}

	let Up = Directory.len() - Shared;

	// Leaving the root means the placement is outside the module tree.
	if Up > Directory.len() - 1 {
		return None;
	}

	let Down = &To[Shared..];

	let mut Parts: Vec<&str> = Vec::new();

	for _ in 0..Up {
		Parts.push("..");
	}

	for Each in Down {
		Parts.push(Each.as_str());
	}

	let Relative = Parts.join("/");

	match Relative.starts_with('.') {
		true => Some(Relative),

		false => Some(format!("./{}", Relative)),
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::{Materialize::Segments::Fn as Segments, Type};
