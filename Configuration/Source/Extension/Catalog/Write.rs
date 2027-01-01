//! # Extension::Catalog::Write: write the derived rows into the store
//!
//! ## Contract
//!
//! - `Fn(&Path, &Outcome) -> Result<usize, String>`: writes the rows into the
//!   store's `extensions` projection with the scanned and skipped counts.
//! - Refuses a store write error with the store's message (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - It never creates the store from a facts run when it is absent.

/// Write the derived rows into the store under the `extensions` projection.
///
/// # Errors
///
/// Returns the store's error message when the rows cannot be written.
pub fn Fn(Store:&Path, Outcome:&Outcome) -> Result<usize, String> {

	// R17: never create the store from a facts run when it is absent.
	if !Store.is_file() {
		return Ok(0);
	}

	Store::Interface::Extension::Write_With(
		Store,

		&Outcome.Rows,

		Outcome.Scanned,

		Outcome.Skipped,

		"rest:extension-catalog",

		"extensions",
	)
}

use std::path::Path;

use super::Outcome::CatalogOutcomeRow as Outcome;
