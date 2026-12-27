//! # Modules::Alias: npm aliases and pure re-export facades
//!
//! ## Contract
//!
//! - `Npm_Target(<spec>) -> Option<&str>`: the target of an `npm:<name>[@range]`
//!   specifier, or `None` for every other specifier.
//! - `Target_Name(<spec>) -> Option<String>`: the package name an `npm:` alias
//!   installs (`npm:@scope/name@^1.2.3` -> `@scope/name`).
//! - `Leaves(<aliases>) -> Vec<(String, String)>`: keep only the leaf of an
//!   alias chain, where a placed name no other alias installs over is the one
//!   an extension resolves at run time.
//! - `Placed_Name(<aliases>, <name>) -> String`: the destination name for one
//!   hoisted package, applying an `(package, placed name)` alias.
//! - `Unwrap(<candidate>) -> Option<Candidate>`: the real distribution behind
//!   a pure re-export facade: a package with exactly one `npm:`-aliased
//!   dependency whose `main` module is only `module.exports =
//!   require("<dependency>");`.
//!
//! ## Limits
//!
//! - A facade is recognised only by its exact one-line CommonJS re-export;
//!   anything else keeps the original candidate.
//! - An alias target that cannot be resolved from the facade's installed
//!   directory leaves the candidate unchanged.

use super::Installed::{Candidate, Candidate_At};

/// The target of an `npm:<name>[@range]` specifier, or `None` for every other
/// specifier.
pub(crate) fn Npm_Target(Spec:&str) -> Option<&str> {
	Spec.strip_prefix("npm:")
}

/// The package name an `npm:` alias installs (`npm:@scope/name@^1.2.3` ->
/// `@scope/name`).
pub(crate) fn Target_Name(Spec:&str) -> Option<String> {

	let Alias = Npm_Target(Spec)?;

	Some(match Alias.rsplit_once('@') {
		Some((Name, _)) if !Name.is_empty() => Name.to_string(),

		_ => Alias.to_string(),
	})
}

/// Keep only the leaf of an alias chain: the placed name an extension
/// resolves at run time is the one no other alias installs over.
pub(crate) fn Leaves(Aliases:&[(String, String)]) -> Vec<(String, String)> {

	let mut Out:Vec<(String, String)> = Aliases
		.iter()
		.filter(|(Package, Placed)| {
			!Aliases.iter().any(|(Other, Each)| {
				Other != Package && Each == Package && Each != Placed
			})
		})
		.cloned()
		.collect();

	Out.sort();

	Out
}

/// The destination name for one hoisted package, applying an
/// `(package, placed name)` alias.
pub(crate) fn Placed_Name(Aliases:&[(String, String)], Name:&str) -> String {

	Aliases
		.iter()
		.find(|(Package, _)| Package == Name)
		.map(|(_, Alias)| Alias.clone())
		.unwrap_or_else(|| Name.to_string())
}

/// The real distribution behind a pure re-export facade.
///
/// A facade declares exactly one dependency as an npm alias and its `main`
/// module is only `module.exports = require("<dependency>");`. Resolving that
/// dependency from the facade's installed directory yields the package whose
/// files and manifest should be placed under the facade's (aliased) name.
/// Returns `None` for every other package and when the dependency cannot be
/// resolved, so the caller keeps the original candidate.
pub(crate) fn Unwrap(Candidate:&Candidate) -> Option<Candidate> {

	let Parsed = Candidate.Manifest.as_ref()?;

	let Main = super::Manifest::Main(Parsed)?;

	let Main = Main.trim();

	let Relative = Hosted::Path::Module::Fn(Main);

	if Relative.is_empty() || Relative.contains("..") {
		return None;
	}

	let Dependencies = super::Manifest::Object(Parsed, "dependencies")?;

	if Dependencies.len() != 1 {
		return None;
	}

	let (Name, Range) = Dependencies.iter().next()?;

	let Range = Range.as_str()?;

	Npm_Target(Range)?;

	let Text =
		std::fs::read_to_string(Candidate.Directory.join(Relative)).ok()?;

	let Text = Text.trim();

	let Double = format!("module.exports = require(\"{Name}\");");

	let Single = format!("module.exports = require('{Name}');");

	if Text != Double && Text != Single {
		return None;
	}

	let Directory = super::ResolveFrom::Fn(&Candidate.RealDirectory, Name)?;

	let Real = Candidate_At(Directory, false)?;

	match Real.RealDirectory == Candidate.RealDirectory {
		true => None,

		false => Some(Real),
	}
}

#[cfg(test)]
mod Tests {

	use super::{Leaves, Target_Name};

	#[test]
	fn npm_alias_target_keeps_scoped_names_whole() {

		assert_eq!(
			Target_Name("npm:@typescript/typescript6@^6.0.2"),

			Some(String::from("@typescript/typescript6"))
		);

		assert_eq!(
			Target_Name("npm:typescript@^6"),

			Some(String::from("typescript"))
		);

		assert_eq!(Target_Name("^1.2.3"), None);
	}

	#[test]
	fn alias_chain_keeps_only_its_leaf() {

		let Aliases = vec![
			(
				String::from("@typescript/typescript6"),

				String::from("typescript"),
			),

			(String::from("typescript"), String::from("@typescript/native")),
		];

		assert_eq!(
			Leaves(&Aliases),

			vec![(
				String::from("@typescript/typescript6"),

				String::from("typescript")
			)]
		);
	}
}
