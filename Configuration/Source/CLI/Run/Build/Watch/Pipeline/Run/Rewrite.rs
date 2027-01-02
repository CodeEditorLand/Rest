//! # CLI::Run::Build::Watch::Pipeline::Run::Rewrite: rebuild the live payload
//!
//! ## Contract
//!
//! - `Rewrite(&self, <File>) -> Result<(), String>`: compiles the changed TS
//!   into the live payload directory (a `Polyfill/` helper re-bundles every
//!   polyfill entry, `Program/` plain) or copies a changed stylesheet, then
//!   recompiles every module a rewrite family owns from source and realises
//!   them; a stylesheet change also re-extracts the drag selectors.
//!
//! ## Limits
//!
//! - A program that owns a module outside `Owned_Modules` needs it compiled
//!   from source by hand.

impl Runner {
	/// Rebuild the live payload for one Rest rewrite source.
	pub(crate) fn Rewrite(&self, File: &Path) -> Result<(), String> {
		let Rewrite =
			self.Land.join("Element/Rest/Configuration/Source/Rewrite");

		let Relative =
			File.strip_prefix(&Rewrite).map_err(|Each| Each.to_string())?;

		let Text = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		if Text.ends_with(".css") {
			let Dest = self.Dev.join("Style").join(
				File.file_name().and_then(|Each| Each.to_str()).ok_or_else(
					|| format!("{}: no file name", File.display()),
				)?,
			);

			if let Some(Parent) = Dest.parent() {
				std::fs::create_dir_all(Parent)
					.map_err(|Each| Each.to_string())?;
			}

			Hosted::File::Writes::CopyChanged::Fn(File, &Dest)
				.map_err(|Why| Why.to_string())?;

			let Sheets = crate::Rewrite::Shapes::Payload::Apply::Files::Fn(
				&self.Out(),
				Flag!("Disable"),
				Flag!("DisableUIFixes"),
			);

			println!(
				"[watch] stylesheets written={} unchanged={}",
				Sheets.Written.len(),
				Sheets.Unchanged
			);

			// The sheet is now in the tree: re-extract the drag/no-drag
			// selectors it may declare so the `Drag` program stops rendering
			// the first-run lists for the rest of the watch session.
			self.Refresh_Drag()?;

			return Ok(());
		}

		if Text.starts_with("Polyfill/") {
			// A shared helper (`Claim.ts`, `Tauri.ts`, ...) is not a payload
			// entry: bundle every entry so the change reaches the four bundles
			// `Payload::Entries` reads.
			let Count = self.Seed_Polyfills()?;

			println!("[watch] polyfills {Count} bundle(s) written");
		} else {
			let Dest = match Text.strip_prefix("Program/") {
				Some(Rest) => {
					self.Dev.join("Program").join(Rest).with_extension("js")
				},

				None => {
					self.Dev.join("Program").join(Relative).with_extension("js")
				},
			};

			if let Some(Parent) = Dest.parent() {
				std::fs::create_dir_all(Parent)
					.map_err(|Each| Each.to_string())?;
			}

			crate::Bundler::Build::Fn(&self.Land, File, &Dest, false, None)?;
		}

		// Recompile every module a rewrite family owns from source so the live
		// payload/program applies to a base without the previous markers.
		for Module in Owned_Modules::Fn() {
			let Source = self.Src().join(&Module).with_extension("ts");

			if !Source.is_file() {
				continue;
			}

			self.Compile(&Source)?;

			self.Realize_File(&Module)?;
		}

		// The one-module rewrites (`Builtin`, `Search`, `Telemetry`) read their
		// live program from `RestPayloadDir`; re-run them (and the payload
		// pass, which also patches `pre/index.html`) so an edited program
		// reaches the tree without a Rest rebuild.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}
}

use std::path::Path;

use super::super::{Owner::Owned_Modules, Runner};
