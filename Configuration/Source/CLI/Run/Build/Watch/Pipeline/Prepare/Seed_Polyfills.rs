//! # CLI::Run::Build::Watch::Pipeline::Prepare::Seed_Polyfills: bundle the shell polyfills
//!
//! ## Contract
//!
//! - `Seed_Polyfills(&self) -> Result<usize, String>`: bundles each named
//!   polyfill into `Dev/Polyfill/<Name>.js` and returns the count.
//!
//! ## Limits
//!
//! - It bundles the fixed `Server::Polyfill::Names` list.

impl Runner {

	/// Bundle the shell polyfills into the live payload directory so the
	/// transform has them before the first polyfill edit (they are no longer
	/// embedded in the Rest binary; `Server::Polyfill` bundles them into the
	/// tree at tree-build time).
	pub fn Seed_Polyfills(&self) -> Result<usize, String> {
		let Source = self
			.Land
			.join("Element/Rest/Configuration/Source/Rewrite/Polyfill");

		let Wind = self.Land.join("Element/Wind");

		let Out = self.Dev.join("Polyfill");

		let mut Count = 0;

		for Name in crate::Server::Polyfill::Names::Const {
			crate::Bundler::Build::Fn(
				&self.Land,

				&Source.join(format!("{Name}.ts")),

				&Out.join(format!("{Name}.js")),

				true,

				Some(&Wind),
			)?;

			Count += 1;
		}

		Ok(Count)
	}
}

use super::super::Runner;
