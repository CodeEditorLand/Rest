//! # Modules::Peers: check a package's peer dependencies
//!
//! ## Contract
//!
//! - `Warnings(<Manifest>, <Directory>, <Roots>) -> Vec<String>`: for every
//!   required `peerDependencies` entry that is not installed or whose installed
//!   version does not satisfy the declared range, one warning string.
//! - `MUST` resolve a peer from the requiring package's real directory first
//!   and then from the workspace `node_modules` roots (mechanism:
//!   `Modules::ResolveFrom::Fn` and `Roots`).
//! - `MUST` stay silent for an optional peer (`peerDependenciesMeta.<name>.
//!   optional: true`) and for an unparseable peer range or version.
//! - `MUST` warn rather than refuse or place: peers are provided by the host or
//!   another package, and the closure `Modules::Place::Fn` copies is the
//!   package's own `dependencies` and `optionalDependencies` (mechanism:
//!   warnings only, never queued).
//!
//! ## Limits
//!
//! - Peers are not added to the placement closure; a missing peer is reported
//!   for the caller to resolve, matching pnpm's peer warning rather than npm
//!   7+'s automatic install.
//! - A peer installed as a pnpm virtual-store sibling is found by
//!   `ResolveFrom::Fn`; a peer hoisted to a different workspace root is found
//!   through `Roots`.

/// Warnings for required peers that are missing or incompatible.
pub(in crate::Modules) fn Warnings(
	Manifest:&serde_json::Value,

	Directory:&std::path::Path,

	Roots:&[std::path::PathBuf],
) -> Vec<String> {
	let Some(Peers) =
		Manifest.get("peerDependencies").and_then(|Each| Each.as_object())
	else {
		return Vec::new();
	};

	let Meta =
		Manifest.get("peerDependenciesMeta").and_then(|Each| Each.as_object());

	let mut Warnings = Vec::new();

	for (Peer, Range) in Peers {
		let Optional = Meta
			.and_then(|Each| Each.get(Peer))
			.and_then(|Each| Each.get("optional"))
			.and_then(|Each| Each.as_bool())
			.unwrap_or(false);

		if Optional {
			continue;
		}

		let Range = Range.as_str().unwrap_or("*");

		let Found =
			crate::Modules::ResolveFrom::Fn(Directory, Peer).or_else(|| {
				Roots
					.iter()
					.map(|Root| Root.join(Peer))
					.find(|Candidate| Candidate.join("package.json").is_file())
			});

		let Some(Found) = Found else {
			Warnings.push(format!(
				"requires peer {Peer}@{Range} but it is not installed"
			));

			continue;
		};

		let Version = std::fs::read_to_string(Found.join("package.json"))
			.ok()
			.and_then(|Raw| {
				serde_json::from_str::<serde_json::Value>(&Raw).ok()
			})
			.and_then(|Parsed| {
				Parsed
					.get("version")
					.and_then(|Each| Each.as_str())
					.map(str::to_string)
			});

		let Some(Version) = Version else {
			continue;
		};

		if crate::Modules::Semver::Satisfies(Range, &Version) == Some(false) {
			Warnings.push(format!(
				"requires peer {Peer}@{Range} but found {Version}"
			));
		}
	}

	Warnings
}

#[cfg(test)]
mod Tests;
