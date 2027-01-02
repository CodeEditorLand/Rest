//! # Extension::Manifest::Scan: read every extension directory under one root
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Vec<Found>`: reads every extension directory under one root,
//!   resolving `package.nls.json` placeholders, in sorted directory order.
//!
//! ## Limits
//!
//! - An unreadable root, directory or manifest is skipped silently.

/// Read every extension directory under one root.
pub(super) fn Fn(Base: &Path) -> Vec<Found> {
	// Every extension directory is its own pair of small JSON reads, so the
	// scan runs on rayon's pool and the results keep the sorted directory
	// order, so a duplicate id resolves the same way on every filesystem.
	{
		let mut Eliminated: Vec<PathBuf> = Hosted::Walk::Entries::Fn(Base)
			.into_iter()
			.filter(|Directory| Directory.is_dir())
			.collect();

		Eliminated.sort();

		Eliminated
	}
	.par_iter()
	.filter_map(|Directory: &PathBuf| -> Option<Found> {
		let Entry = match R!(Name(Directory)) {
			Some(Each) if !Each.starts_with('.') => Each.to_string(),

			_ => return None,
		};

		let mut Manifest: Value = crate::Modules::Manifest::Read_At(Directory)?;

		// `package.nls.json` holds the strings a manifest refers to as
		// `%key%`. Resolved here rather than at read time by the consumer,
		// so every consumer gets the same text.
		let NLS = R!(std::fs::File::open(Directory.join("package.nls.json"))
					.ok()
					.and_then(|File| {
						serde_json::from_reader::<_, Value>(
							std::io::BufReader::new(File),
						)
						.ok()
					})
					.map(|Each| Hosted::ExtensionManifest::Localization::Messages::Fn(&Each))
					|> Default);

		if !NLS.is_empty() {
			Hosted::ExtensionManifest::Localization::Resolve::Fn(
				&mut Manifest,
				&NLS,
			);
		}

		let Parsed = Hosted::ExtensionManifest::Parse::Fn(&Entry, &Manifest);

		Some(Found {
			Builtin: false,

			ID: Parsed.ID.clone(),

			Normalized: Hosted::ExtensionManifest::Projection::Normalized::Fn(
				&Parsed,
			),

			Path: Spatial::Path::Slash::Fn(&Directory.to_string_lossy()),
		})
	})
	.collect()
}

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde_json::Value;

use super::Found::ManifestFound as Found;
