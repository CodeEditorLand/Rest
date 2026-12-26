//! # Server::Map: a map is a fact about the bytes it ships beside
//!
//! ## Contract
//!
//! - `Fn(&[PathBuf]) -> anyhow::Result<usize>`: for each rewritten module,
//!   removes the sibling `<module>.map` when present and strips a trailing `//#
//!   sourceMappingURL=` or `//@ sourceMappingURL=` line through
//!   `Strip::SourceMap::Fn`, returning the number of maps removed.
//! - `MUST` treat a missing map as the normal off state, not a defect
//!   (mechanism: the `ErrorKind::NotFound` match).
//! - `MUST` remove the comment once the map is gone, so the module does not
//!   point at a missing file (mechanism: `Strip::SourceMap::Fn(&Text, false)`
//!   and `Write!`).
//! - Refuses a map that cannot be removed, or a module that cannot be read or
//!   rewritten, as `Err` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - Only the map beside each given module is considered; a map named by
//!   another path is not removed.
//! - Counts removed maps only: a module whose comment was stripped without a
//!   map is not counted.
//!
//! Because: the compile writes a map that describes the text it produced, and
//! the transform pass (`Apply::Configured::Fn`) rewrites some of those modules
//! in place, so the map no longer describes the bytes on disk.

/// Drop the maps and the map comments of the rewritten modules.
///
/// # Errors
///
/// Returns an error when a map exists and cannot be removed, or when a module
/// cannot be read or written.
pub fn Fn(Written:&[PathBuf]) -> anyhow::Result<usize> {

	let mut Dropped = 0usize;

	for Module in Written {
		let Map = format!("{}.map", Module.display());

		match std::fs::remove_file(&Map) {
			Ok(()) => {
				Dropped += 1;
			},

			Err(Why) => {
				match Why.kind() == std::io::ErrorKind::NotFound {
					true => {},

					false => {
						return Err(anyhow::anyhow!(
							"Cannot remove {}: {}",

							Map,

							Why
						));
					},
				}
			},
		}

		match crate::Strip::SourceMap::Fn(
			&std::fs::read_to_string(Module).map_err(|Why| {
				anyhow::anyhow!("Cannot read {}: {}", Module.display(), Why)
			})?,

			false,
		) {
			Some(Each) => {
				Write!(Module, Each);
			},

			None => {},
		}
	}

	Ok(Dropped)
}

use std::path::PathBuf;
