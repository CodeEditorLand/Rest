//! # Modules::Exclusions: what a placed package never needs at runtime
//!
//! ## Contract
//!
//! - `Fn(Package: &str) -> Vec<String>`: the declared `Prune` patterns plus the
//!   prebuild directories of every platform but the host's.
//! - A TypeScript compiler distribution (`typescript` or any `@typescript/*`
//!   package) keeps its `*.d.ts` files: its `lib/lib.*.d.ts` declarations are
//!   runtime compiler data loaded by language servers, not compile-time-only
//!   typings for the package's JavaScript API.

/// Whether `Package` is a TypeScript compiler distribution whose declaration
/// files are runtime data (`lib.*.d.ts`, default libraries).
fn Keeps_Declarations(Package:&str) -> bool {
	Package == "typescript" || Package.starts_with("@typescript/")
}

/// What a placed package never needs at runtime: the declared `Prune`
/// patterns plus the prebuild directories of every platform but the host's.
/// TypeScript compiler distributions keep their `*.d.ts` library files.
pub fn Fn(Package:&str) -> Vec<String> {
	let Host = Host_Platform();

	let mut Patterns:Vec<String> = Prune
		.iter()
		.filter(|(Pattern, _)| {
			!(Keeps_Declarations(Package) && *Pattern == "*.d.ts")
		})
		.map(|(Pattern, _)| Pattern.to_string())
		.collect();

	for Platform in Platforms {
		if *Platform != Host.as_str() {
			Patterns.push(format!("{Platform}/"));
		}
	}

	Patterns
}

use super::{
	Host_Platform::Fn as Host_Platform,
	Platforms::Const as Platforms,
	Prune::Const as Prune,
};
