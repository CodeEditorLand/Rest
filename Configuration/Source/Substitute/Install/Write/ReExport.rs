//! # Substitute::Install::Write::ReExport: the re-export text for a contract, with its marker comment

/// The re-export text for a contract, with its marker comment.
pub(crate) fn Fn(
	Contract: &Type::Substitution::TypeSubstitution,

	Marker: &str,
) -> Result<String, String> {
	match Materialize::Fn(Contract) {
		Type::Materialization::TypeMaterialization::Ok { Source, .. } => {
			Ok(format!("/*! {Marker} */\n{Source}"))
		},

		Type::Materialization::TypeMaterialization::Refused { Reason } => {
			Err(Reason)
		},
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
