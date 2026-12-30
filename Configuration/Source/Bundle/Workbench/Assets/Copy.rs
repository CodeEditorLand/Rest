//! # Bundle::Workbench::Assets::Copy: mirror runtime assets into the staging tree
//!
//! ## Contract
//!
//! - `Fn(Tree: &Path, Staging: &Path) -> Result<Vec<Asset>>`: walks `Tree` in
//!   sorted order, selects every runtime asset `Assets::Kind::Fn` names, copies
//!   it to the same relative path under `Staging` unless that destination
//!   already exists (the bundler's own output always wins), and returns the
//!   asset rows sorted by destination path with byte length and SHA-256.
//! - Refuses a walk, read, directory-create or write failure as `Err`
//!   (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - It reads every selected asset into memory to hash it.
//! - It does not copy source maps, declarations or built-in extensions.
//! - Records one `Rest.Asset.Bundle` `Hosted::Stage` row around the copy batch
//!   with wall, CPU and peak working set for the Asset workload; telemetry is
//!   best-effort observation and never changes the returned rows or error.

/// Copy every selected runtime asset from `Tree` into `Staging`.
pub(in crate::Bundle::Workbench) fn Fn(
	Tree:&Path,

	Staging:&Path,
) -> Result<Vec<Asset>> {
	let (Outcome, Measured) =
		Hosted::Stage::Measure(|| Fn_Inner(Tree, Staging));

	let Detail = match &Outcome {
		Ok(Assets) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(!Assets.is_empty())
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Asset.Bundle",
		"Element/Rest/Configuration/Source/Bundle/Workbench/Assets/Copy.rs",
		Measured,
		Detail,
	));

	Outcome
}

fn Fn_Inner(Tree:&Path, Staging:&Path) -> Result<Vec<Asset>> {
	let mut Assets:Vec<Asset> = Vec::new();

	for Each in walkdir::WalkDir::new(Tree).sort_by_file_name() {
		let Item = Each.map_err(|Cause| {
			anyhow!("asset walk {}: {Cause}", Tree.display())
		})?;

		if !Item.file_type().is_file() {
			continue;
		}

		let Path = Item.path();

		let Relative = Path.strip_prefix(Tree).map_err(|Cause| {
			anyhow!("asset relative {}: {Cause}", Path.display())
		})?;

		let Relative = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		let Some(Kind) = super::Kind::Fn(&Relative) else {
			continue;
		};

		let Destination = Staging.join(&Relative);

		// The bundler's output always wins: an asset mirror never overwrites a
		// chunk Rolldown emitted.
		if Destination.exists() {
			continue;
		}

		let Bytes = std::fs::read(Path).map_err(|Cause| {
			anyhow!("asset read {}: {Cause}", Path.display())
		})?;

		Hosted::File::WriteChangedBytes::Fn(&Destination, &Bytes).map_err(
			|Cause| anyhow!("asset write {}: {Cause}", Destination.display()),
		)?;

		Assets.push(Asset {
			Path:Relative.clone(),

			Source:Relative,

			Kind:Kind.to_string(),

			Bytes:Bytes.len() as u64,

			SHA256:Hash_Bytes::Fn(&Bytes),
		});
	}

	Assets.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok(Assets)
}

use std::path::Path;

use anyhow::{Result, anyhow};

use crate::Bundle::Manifest::{
	Hash::Bytes as Hash_Bytes,
	Model::Asset::Struct as Asset,
};
