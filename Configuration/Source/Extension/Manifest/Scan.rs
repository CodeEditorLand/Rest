//! # Extension::Manifest::Scan: read every extension directory under one root
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Vec<Found>`: reads every extension directory under one
//!   root, resolving `package.nls.json` placeholders, in sorted directory
//!   order.
//!
//! ## Limits
//!
//! - An unreadable root, directory or manifest is skipped silently.

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde_json::Value;

use super::Found::Struct as Found;
use super::Messages;
use super::Resolve;

/// Read every extension directory under one root.
pub(super) fn Fn(Base:&Path) -> Vec<Found> {
	// Every extension directory is its own pair of small JSON reads, so the
	// scan runs on rayon's pool and the results keep the sorted directory
	// order, so a duplicate id resolves the same way on every filesystem.
	{
		let mut Eliminated:Vec<PathBuf> = Compositional::Recover! {
			Result: std::fs::read_dir(Base),

			Miss: return vec![],
		}
		.flatten()
		.map(|Each| Each.path())
		.filter(|Directory| Directory.is_dir())
		.collect();

		Eliminated.sort();

		Eliminated
	}
	.par_iter()
	.filter_map(|Directory:&PathBuf| -> Option<Found> {
		let Entry = match R!(Name(Directory)) {
			Some(Each) if !Each.starts_with('.') => Each.to_string(),

			_ => return None,
		};

		let Raw = Compositional::Recover! {
			Result: std::fs::read_to_string(Directory.join("package.json")),
			Miss: return None,
		};

		let mut Manifest:Value = Compositional::Recover! {
			Result: serde_json::from_str(&Raw),
			Miss: return None,
		};

		// `package.nls.json` holds the strings a manifest refers to as
		// `%key%`. Resolved here rather than at read time by the consumer,
		// so every consumer gets the same text.
		let NLS = R!(std::fs::read_to_string(Directory.join("package.nls.json"))
					.ok()
					.and_then(|Each| serde_json::from_str::<Value>(&Each).ok())
					.map(|Each| Messages::Fn(&Each))
					|> Default);

		if !NLS.is_empty() {
			Resolve::Fn(&mut Manifest, &NLS);
		}

		let Publisher = R!(Manifest
				|> Key("publisher")
				|> Texted
				|> Map(|Each| Each.to_string())
				|> Or(Entry
					.split('.')
					.next()
					.unwrap_or("unknown")
					.to_string()));

		let Name = R!(Manifest
				|> Key("name")
				|> Texted
				|> Map(|Each| Each.to_string())
				|> Or(Entry
					.split('.')
					.skip(1)
					.collect::<Vec<_>>()
					.join(".")));

		let Path = R!(Directory |> Lossy).replace('\\', "/");

		Some(Found {
			Builtin:false,

			ID:format!(
				"{}.{}",
				Publisher,
				(match Name.is_empty() {
					true => Entry.clone(),

					false => Name,
				})
			),

			Manifest,

			Path,
		})
	})
	.collect()
}
