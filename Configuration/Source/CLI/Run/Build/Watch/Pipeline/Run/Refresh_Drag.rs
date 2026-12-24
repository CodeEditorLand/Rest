//! # CLI::Run::Build::Watch::Pipeline::Run::Refresh_Drag: re-extract the drag selectors
//!
//! ## Contract
//!
//! - `Refresh_Drag(&self) -> Result<(), String>`: re-extracts the drag/no-drag
//!   selectors from the tree's stylesheets into the product policy; when they
//!   changed, recompiles the `Drag` titlebar modules from source and re-runs
//!   the tree rewrites.
//!
//! ## Limits
//!
//! - A poisoned product lock is an error.

use super::super::Owner::Drag_Modules;
use super::super::Runner;

impl Runner {
	/// Re-extract the drag/no-drag selectors from the tree's stylesheets
	/// (`Rewrite::Shapes::Drag::Extract` over `Out`, the root
/// `Server::Product::Fn::Fn` reads) into the product policy; when they changed,
	/// recompile the `Drag` titlebar modules from source and re-run the tree
	/// rewrites so their rendered selector lists follow the sheet.
	pub(crate) fn Refresh_Drag(&self) -> Result<(), String> {
		let Selectors = crate::Rewrite::Shapes::Drag::Extract::Fn(&self.Out());

		let Changed = {
			let mut Product = self
				.Product
				.write()
				.map_err(|_| String::from("product lock poisoned"))?;

			let Changed = Product.Drag != Selectors;

			Product.Drag = Selectors;

			Changed
		};

		if !Changed {
			return Ok(());
		}

		println!("[watch] drag selectors re-extracted");

		for Module in Drag_Modules::Const {
			let Source = self.Src().join(Module).with_extension("ts");

			if !Source.is_file() {
				continue;
			}

			self.Compile(&Source)?;

			self.Realize_File(Module)?;
		}

		// Recompiling from source drops the one-module markers; re-run the
		// tree rewrites so they land again.
		self.Apply_Tree_Rewrites()?;

		Ok(())
	}
}
