//! # Modules::Exclusions: what a placed package never needs at runtime

use super::Host_Platform::Fn as Host_Platform;
use super::Platforms::Const as Platforms;
use super::Prune::Const as Prune;

/// What a placed package never needs at runtime: the declared `Prune`
/// patterns plus the prebuild directories of every platform but the host's.
pub fn Fn() -> Vec<String> {
	let Host = Host_Platform();

	let mut Patterns:Vec<String> =
		Prune.iter().map(|(Pattern, _)| Pattern.to_string()).collect();

	for Platform in Platforms {
		if *Platform != Host.as_str() {
			Patterns.push(format!("{Platform}/"));
		}
	}

	Patterns
}
