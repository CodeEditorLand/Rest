//! # CLI::Run::Build::Watch::Pipeline::Query::Realize_File: realise one module
//!
//! ## Contract
//!
//! - `Realize_File(&self, <Module>) -> Result<(), String>`: realises one module
//!   in the Rest tree and writes the result when changed; a refused realisation
//!   is an error.
//!
//! ## Limits
//!
//! - A missing module is skipped; a poisoned product lock is an error.

impl Runner {
	/// Realise one module in the Rest tree and write the result when changed.
	pub(crate) fn Realize_File(&self, Module:&str) -> Result<(), String> {
		let At = self.Out().join(Module);

		let Ok(Text) = Hosted::Scan::File::Text(&At) else {
			return Ok(());
		};

		match self
			.Product
			.read()
			.map_err(|_| String::from("product lock poisoned"))?
			.Realize(Module, &Text)
		{
			crate::Realize::Outcome::Enum::Realized(Next) => {
				let Changed = Hosted::File::WriteChanged::Fn(&At, &Next)
					.map_err(|Each| format!("write {Module}: {Each}"))?;
	
				if Changed {
					let _ = Hosted::Scan::Cache::Invalidate_Any(&At);
				}
			},

			crate::Realize::Outcome::Enum::Unchanged
			| crate::Realize::Outcome::Enum::NotOwned => {},

			crate::Realize::Outcome::Enum::Refused(Reason) => {
				return Err(format!("realize {Module}: {Reason}"));
			},
		}

		Ok(())
	}
}

use super::super::Runner;
