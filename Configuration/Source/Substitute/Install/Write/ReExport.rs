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

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
