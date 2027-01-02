//! # Fact::Upstream::Contribution::Projection::Store::Read_Routes: read the typed route rows from the shared store
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Vec<Row::Route_Row::Struct>`: reads the typed
//!   `Store::Contract::Route` rows; an absent or unreadable store leaves route
//!   metadata empty rather than failing the fact stage.
//!
//! ## Limits
//!
//! - Read-only; store errors collapse to an empty route list.

/// Read the typed route rows from the shared knowledge store; an absent or
/// unreadable store leaves route metadata empty rather than failing the fact
/// stage.
pub fn Fn(StorePath: &Path) -> Vec<Row::Route_Row::Struct> {
	match Store::Contract::Route::Read(StorePath) {
		Ok(Rows) => {
			Rows.into_iter()
				.map(|Each| {
					Row::Route_Row::Struct {
						Command: Each.Command,

						Handler: Each.Handler,

						Owner: Each.Owner,

						Capability: Each.Capability,

						State: Each.State,
					}
				})
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

use std::path::Path;

use super::super::Row;
