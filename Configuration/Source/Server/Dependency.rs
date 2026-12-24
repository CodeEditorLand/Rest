//! # Server::Dependency: the runtime packages the compiled tree references
//!
//! ## Contract
//!
//! - `Fn(Paths: &Layout::Struct, Out: &str) -> anyhow::Result<Vec<(String,
//!   String)>>`: reads `Paths.Dependency/package.json`, scans every `.js` file
//!   under `<Out>/vs` via `Server::File::Fn`, and returns each referenced bare
//!   package with its declared version range or an empty string when
//!   undeclared, sorted by package name.
//! - `MUST` take specifiers from the AST via `Reach::Specifiers::Fn`, not from a
//!   text scan (mechanism: OXC `Visit`).
//! - `MUST` skip relative or absolute paths, Node builtins (`node:` stripped)
//!   and `electron` (mechanism: `Package` returning `None` and `Is_Builtin`
//!   check).
//! - Refuses an unreadable or unparsable manifest, or a manifest with no
//!   `dependencies` object, as `Err` (mechanism: `Result`/`ok_or_else`).
//!
//! ## Limits
//!
//! - Includes undeclared packages with an empty value; the set is not an
//!   intersection with the manifest.
//! - Reads only `dependencies`, not `devDependencies` or
//!   `optionalDependencies`.
//! - Does not check that a package is installed or resolve its subpath.
//!
//! Because: the package set is derived from the tree and the manifest rather
//! than kept as a hand-maintained list.

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Server::File;
use crate::Layout;
use crate::Server::Dependency::Sides::Fn as Sides;

#[path = "Dependency/Package.rs"]
pub mod Package;

#[path = "Dependency/Sides.rs"]
pub mod Sides;


pub fn Fn(Paths:&Layout::Struct, Out:&str) -> anyhow::Result<Vec<Package::Struct::Struct>> {
	let Manifest = Read!(Join!(Paths.Dependency, "package.json"));

	let Parsed:serde_json::Value = serde_json::from_str(&Manifest)?;

	let Declared =
		R!(Parsed |> Key("dependencies") |> Objected).ok_or_else(|| {
			anyhow::anyhow!(
				"no `dependencies` in {}/package.json",
				Paths.Dependency
			)
		})?;

	let mut Referenced:BBTreeMap<String, Package::Struct::Struct> = Default::default();

	for Entry in File::Fn(Out, "js") {
		let Text = Read!(Entry.path());

		// The specifiers come from the AST, not from matching a package name
		// against the file's text: a name that appears in a comment, a string
		// or an unrelated table is not a dependency, and a specifier reaching
		// into a subpath (`@scope/pkg/sub`) still names the package.
		//
		// Every bare package the tree mentions joins the set, whether or not
		// the dependency manifest declares it: `vsda` is loaded by a dynamic
		// import and never declared, yet the served page asks for its wasm. A
		// declared package keeps its declared range in the value; an
		// undeclared one has an empty value and is resolved from the workspace
		// `node_modules` only.
		for Specifier in crate::Reach::Specifiers::Fn(&Text, Entry.path()) {
			let Name = R!(Take_Some_Or(Package::Fn::Fn(&Specifier), Each, continue));

			// A Node builtin or a host-provided module (`electron` is replaced
			// by the product's service layer) is not an npm package to place.
			// `node:`-prefixed specifiers name the same builtins.

			if crate::Reach::Explore::Classify::Is_Builtin::Fn(
				Name.strip_prefix("node:").unwrap_or(&Name),
			) || Name == "electron"
			{
				continue;
			}

			let Version = match Declared.get(&Name) {
				Some(Each) => {
					R!(Each.as_str() |> Map(|Each| Each.to_string()) |> Default)
				},

				None => String::new(),
			};

			match Referenced.get_mut(&Name) {
				Some(Found) => {
					for Side in Sides(Entry.path()) {
						Found.Sides.insert(Side.to_string());
					}
				},

				None => {
					let mut Set = BBTreeSet::new();

					for Side in Sides(Entry.path()) {
						Set.insert(Side.to_string());
					}

					let _ = Referenced.insert(
						Name.clone(),
						Package::Struct::Struct { Name, Version, Sides:Set },
					);
				},
			}
		}
	}

	Ok(Referenced.into_iter().map(|(_, Each)| Each).collect())
}
