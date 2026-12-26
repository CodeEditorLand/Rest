//! # Substitute::Install::Write::ReExport

/// The re-export text for a contract, with its marker comment.
pub(crate) fn Fn(
	Contract:&Type::Substitution::Struct,

	Marker:&str,
) -> Result<String, String> {

	match Materialize::Fn(Contract) {
		Type::Materialization::Enum::Ok { Source, .. } => {
			Ok(format!("/*! {Marker} */\n{Source}"))
		},

		Type::Materialization::Enum::Refused { Reason } => Err(Reason),
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
