//! # CLI::Run::Build::Watch::Pipeline::Prepare::Apply_Tree_Rewrites: re-run the tree rewrites
//!
//! ## Contract
//!
//! - `Apply_Tree_Rewrites(&self) -> Result<usize, String>`: runs the substitute
//!   pass, the file-level rewrites (`Builtin`, `Static`, `Search`, `Telemetry`,
//!   `Asset`, `Icon`, `ExtHostAPIBinding`), the payload pass, the accessor pass
//!   over the tree; returns how many files changed.
//!
//! ## Limits
//!
//! - The substitute pass runs first so the providers are reinstalled before the
//!   file-level rewrites run over the tree.

impl Runner {

	/// Apply the file-level rewrites that own one module each (`Builtin`,
	/// `Static`, `Search`, `Telemetry`, `ExtHostAPIBinding`), the payload pass
	/// (`Payload::Files`) and the accessor pass (`Expose::Files`) and the
	/// substitute pass (`Substitute::Install`) to the tree; returns how many
	/// files changed.
	pub fn Apply_Tree_Rewrites(&self) -> Result<usize, String> {
		let Out = self.Out();

		let Disable = Flag!("Disable");

		// The substitute pass replaces the upstream telemetry, update and
		// extension-gallery modules. A watched compile of one of those
		// upstream sources writes the plain compiled module back, so the
		// providers must be reinstalled here exactly as `Server::Run::Fn::Fn`
		// does at tree-build time, before the file-level rewrites run over the
		// tree.
		let Substitutes = crate::Substitute::Install::Fn(&Out, Disable);

		for Each in &Substitutes.Refused {
			println!("refused\tsubstitute: {}", Each);
		}

		let Builtins =
			crate::Rewrite::Pass::Builtin::Result::Files::Fn(&Out, Disable);

		let Static_Aliases =
			crate::Rewrite::Pass::Static::Files::Fn(&Out, Disable);

		let ExtHostAPIBinding =
			crate::Rewrite::Pass::ExtHostAPIBinding::Files::Fn(&Out, Disable);

		if !ExtHostAPIBinding.Refused.is_empty() {
			return Err(format!(
				"extHost API binding rewrite refused: {}",

				ExtHostAPIBinding.Refused.join("; ")
			));
		}

		let Searches = crate::Rewrite::Pass::Search::Files::Fn(&Out, Disable);

		let Filesystems = crate::Rewrite::Pass::Filesystem::Fn(&Out, Disable);

		let Telemetry =
			crate::Rewrite::Pass::Telemetry::Files::Fn(&Out, Disable);

		let Asset = crate::Rewrite::Pass::Asset::Files::Fn(&Out, Disable);

		let Icons = crate::Rewrite::Pass::Icon::Files::Fn(&Out, Disable);

		let Payloads = crate::Rewrite::Shapes::Payload::Apply::Files::Fn(
			&Out,

			Disable,

			Flag!("DisableUIFixes"),
		);

		let Accessor = crate::Expose::Accessor::Files::Fn(&Out, Disable);

		let Refused:Vec<String> = [
			&Builtins.Refused,

			&Static_Aliases.Refused,

			&Searches.Refused,

			&Filesystems.Refused,

			&Telemetry.Refused,

			&Asset.Refused,

			&Icons.Refused,

			&Accessor.Refused,
		]
		.into_iter()
		.flat_map(|Each| Each.iter().cloned())
		.collect();

		if !Refused.is_empty() {
			return Err(format!(
				"tree rewrite refused: {}",

				Refused.join("; ")
			));
		}

		let _ = Hosted::Scan::Cache::Invalidate_Prefix(std::path::Path::new(&Out));

		Ok(Builtins.Written.len()
			+ Static_Aliases.Written.len()
			+ ExtHostAPIBinding.Written.len()
			+ Searches.Written.len()
			+ Filesystems.Written.len()
			+ Telemetry.Written.len()
			+ Asset.Written.len()
			+ Icons.Written.len()
			+ Payloads.Written.len()
			+ Accessor.Written.len()
			+ Substitutes.Written.len())
	}
}

use super::super::Runner;
