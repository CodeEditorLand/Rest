//! # Policy::Schema::Rewrite::OwnedModule::Of: tree-relative modules owned by one rewrite family

/// Tree-relative modules owned by one rewrite family, from the schema rows.
pub fn Fn(Owner: &str) -> Vec<String> {
	Containers()
		.into_iter()
		.filter(|Each| Each.Body.0 == Owner)
		.map(|Each| String::from(Each.Body.1))
		.collect()
}

use super::Containers::Fn as Containers;
