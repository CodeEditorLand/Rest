//! # Substitute::Materialize: one substitution as an ESM re-export
//!
//! ## What this is
//!
//! Turns one selected substitution into the module that replaces the upstream
//! file: the relative specifier, computed from the two module identities, and
//! the export list that forwards the provider's names under the original
//! module's names.
//!
//! ## Why it exists
//!
//! The re-export is the whole module. Writing it by hand per service is the
//! duplication Output carried: a contract, a path, and a copy step that had to
//! agree. Here the path is a function of the placement, so it cannot drift,
//! and the same substitution produces the same bytes - no timestamp, no
//! environment, no directory listing.
//!
//! ## What it refuses
//!
//! - A substitution missing either module: refused, because there is no
//!   re-export to compute.
//! - A substitution with no exports: refused, because an empty re-export erases
//!   the module rather than replacing it.
//! - A provider outside the original module's root: refused, because the
//!   relative path would have to leave the module tree, which is a placement
//!   error and not a path to render.
//!
//! Implementation detail: `Segments` normalises separators once, and
//! `Specifier` and `Source` are the two halves `Fn` composes.

use super::Type;

/// Split a module identity into path segments.
fn Segments(Module:&str) -> Vec<String> {
	Module
		.replace('\\', "/")
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.map(|Each| Each.to_string())
		.collect()
}

/// The relative ESM specifier from the original module to the provider.
///
/// Returns `None` when the provider is not reachable from the original
/// module without leaving the module root.
pub fn Specifier(OriginalModule:&str, ProviderModule:&str) -> Option<String> {
	let From = Segments(OriginalModule);

	let To = Segments(ProviderModule);

	// A module needs a directory before a relative path exists at all.
	if From.len() < 2 || To.is_empty() {
		return None;
	}

	let Directory = &From[..From.len() - 1];

	let mut Shared = 0;

	while Shared < Directory.len()
		&& Shared + 1 < To.len()
		&& Directory[Shared] == To[Shared]
	{
		Shared += 1;
	}

	let Up = Directory.len() - Shared;

	// Leaving the root means the placement is outside the module tree.
	if Up > Directory.len() - 1 {
		return None;
	}

	let Down = &To[Shared..];

	let mut Parts:Vec<&str> = Vec::new();

	for _ in 0..Up {
		Parts.push("..");
	}

	for Each in Down {
		Parts.push(Each.as_str());
	}

	let Relative = Parts.join("/");

	match Relative.starts_with('.') {
		true => Some(Relative),

		false => Some(format!("./{}", Relative)),
	}
}

/// The ESM text that replaces one upstream module.
pub fn Source(Each:&Type::Substitution, Specifier:&str) -> String {
	let mut Text = String::new();

	let Lines:Vec<String> = Each
		.Exports
		.iter()
		.map(|Each| {
			match Each.Replacement == Each.Original {
				true => format!("\t{},", Each.Original),

				false => {
					format!("\t{} as {},", Each.Replacement, Each.Original)
				},
			}
		})
		.collect();

	if !Lines.is_empty() {
		Text.push_str(&format!(
			"export {{\n{}\n}} from \"{}\";\n",
			Lines.join("\n"),
			Specifier
		));
	}

	if Each.IncludeDefault {
		Text.push_str(&format!(
			"export {{ default }} from \"{}\";\n",
			Specifier
		));
	}

	Text
}

/// Materialise one substitution, or refuse it with the reason.
pub fn Fn(Each:&Type::Substitution) -> Type::Materialization {
	if Each.OriginalModule.is_empty() || Each.ProviderModule.is_empty() {
		return Type::Materialization::Refused {
			Reason:"a substitution needs both an original module and a \
			        provider"
				.to_string(),
		};
	}

	if Each.Exports.is_empty() && !Each.IncludeDefault {
		return Type::Materialization::Refused {
			Reason:"a substitution with no exports would erase the module"
				.to_string(),
		};
	}

	let Relative = match Specifier(&Each.OriginalModule, &Each.ProviderModule) {
		Some(Each) => Each,

		None => {
			return Type::Materialization::Refused {
				Reason:"the provider is not reachable from the original \
				        module's root"
					.to_string(),
			};
		},
	};

	Type::Materialization::Ok {
		Specifier:Relative.clone(),

		Source:Source(Each, &Relative),
	}
}
