//! # Extension::Catalog::Dependency_Names: packages the shipped extensions need
//!
//! ## Contract
//!
//! - `Fn(&[Store::Interface::Extension::Type], &[String]) -> Vec<String>`: the
//!   distinct package names the non-excluded rows depend on, sorted.
//!
//! ## Limits
//!
//! - An excluded extension's packages do not leak into the dependency set.

/// The distinct package names the shipped extensions depend on, sorted.
///
/// `Excluded` carries the directory names the product does not ship (the
/// `BuiltIn` exclusion family), so an excluded extension's packages do not
/// leak into the dependency set.
pub fn Fn(
	Rows:&[Store::Interface::Extension::Type],

	Excluded:&[String],
) -> Vec<String> {

	let mut Names:Vec<String> = Vec::new();

	for Row in Rows {
		if Excluded.iter().any(|Each| Each == &Row.Directory) {
			continue;
		}

		for Dependency in &Row.Dependencies {
			let Name = Dependency
				.rsplit_once('@')
				.map(|(Name, _)| Name.to_string())
				.unwrap_or_else(|| Dependency.clone());

			if !Names.contains(&Name) {
				Names.push(Name);
			}
		}
	}

	Names.sort();

	Names
}
