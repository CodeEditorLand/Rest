//! # Server::Maps: a map is a fact about the bytes it ships beside
//!
//! ## What this is
//!
//! Drops the source map and the `sourceMappingURL` comment of every module the
//! transform pass rewrote after the compile.
//!
//! ## Why it exists
//!
//! The compile writes a map that describes the text it produced. The transform
//! pass (`Apply::Configured`) then rewrites some of those modules in place -
//! the CSS import strip alone touches 594 of them - and the map no longer
//! describes the bytes on disk: positions drift and a debugger lands on the
//! wrong line while looking authoritative. A stale map is worse than no map.
//!
//! ## What it refuses
//!
//! - A silent failure: a map that cannot be removed or a module that cannot be
//!   rewritten is an error, not a skip.
//! - A missing map treated as a defect: a module compiled without maps has no
//!   sibling `.map`, and that is the normal off state.
//! - A comment left behind: `Strip::SourceMap` removes the trailing `//#
//!   sourceMappingURL=` line once the map is gone, so the module points at
//!   nothing instead of pointing at a lie.

use std::path::PathBuf;

/// Drop the maps and the map comments of the rewritten modules.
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

		let Text = std::fs::read_to_string(Module).map_err(|Why| {
			anyhow::anyhow!("Cannot read {}: {}", Module.display(), Why)
		})?;

		match crate::Strip::SourceMap(&Text, false) {
			Some(Each) => {
				Write!(Module, Each);
			},

			None => {},
		}
	}

	Ok(Dropped)
}
