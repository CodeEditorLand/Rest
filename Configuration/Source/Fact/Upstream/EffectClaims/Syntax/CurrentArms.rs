//! # Fact::Upstream::EffectClaims::CurrentArms: the literal constructor arms of one domain directory
//!
//! ## Contract
//!
//! - `Fn(<domain dir>) -> Result<Vec<String>, String>`: parses every
//!   `CreateEffect.rs` in the directory and its nested family directories,
//!   reads the `Fn` (or legacy `CreateEffect`) constructor's literal `match
//!   MethodName` arms, and returns each method once: the directory's own arms
//!   first, then child directories in sorted path order.
//! - Refuses an unreadable or unparseable constructor file with `Err`; a file
//!   without the constructor function contributes no arms.
//!
//! ## Limits
//!
//! - Reads literal patterns only; a guard, binding or wildcard arm is not an
//!   arm.
//! - Only files named `CreateEffect.rs` are read.

/// The current literal `CreateEffect` arms of one domain directory.
pub fn Fn(Directory:&Path) -> Result<Vec<String>, String> {

	let mut Methods:Vec<String> = Vec::new();

	Walk(Directory, &mut Methods)?;

	Ok(Methods)
}

/// Visit one directory and its nested family directories in sorted order.
fn Walk(Directory:&Path, Methods:&mut Vec<String>) -> Result<(), String> {

	let EffectPath = Directory.join("CreateEffect.rs");

	if EffectPath.is_file() {
		let Text = std::fs::read_to_string(&EffectPath).map_err(|Cause| {
			format!(
				"effect claims constructor {}: {Cause}",

				EffectPath.display()
			)
		})?;

		let Source = syn::parse_file(&Text).map_err(|Cause| {
			format!(
				"effect claims constructor {}: {Cause}",

				EffectPath.display()
			)
		})?;

		if let Some(Effect) = Function::Fn(&Source, "Fn")
			.or_else(|| Function::Fn(&Source, "CreateEffect"))

		{
			for Arm in Arms::Fn(&Effect.block.stmts) {
				if !Methods.contains(&Arm) {
					Methods.push(Arm);
				}
			}
		}
	}

	let Entries = std::fs::read_dir(Directory).map_err(|Cause| {
		format!(
			"effect claims domain directory {}: {Cause}",

			Directory.display()
		)
	})?;

	let mut Children:Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry.map_err(|Cause| {
			format!(
				"effect claims domain directory {}: {Cause}",

				Directory.display()
			)
		})?;

		let Path = Entry.path();

		if Path.is_dir() {
			Children.push(Path);
		}
	}

	Children.sort();

	for Child in Children {
		Walk(&Child, Methods)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use super::{Arms, Function};
