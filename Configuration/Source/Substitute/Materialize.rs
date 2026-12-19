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
//! duplication the retired pipeline carried: a contract, a path, and a copy
//! step that had to agree. Here the path is a function of the placement, so it
//! cannot drift, and the same substitution produces the same bytes - no
//! timestamp, no environment, no directory listing.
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

use bbtree::unsync::BBTreeSet;

use super::Type;

/// One spelling of a module identity: forward slashes, no leading `./`.
fn Normalised(Module:&str) -> String {
	Module.replace('\\', "/").trim_start_matches("./").to_string()
}

/// Whether a logical module identity is root-relative and stays inside it.
fn Valid(Module:&str) -> Result<(), String> {
	match Module.trim().is_empty() {
		true => {
			return Err("a module identity is empty".to_string());
		},

		false => {},
	}

	let Replaced = Module.replace('\\', "/");

	match Replaced.starts_with('/') {
		true => {
			return Err(
				"a module identity must be relative to its root".to_string()
			);
		},

		false => {},
	}

	let Head:Vec<char> = Replaced.chars().take(2).collect();

	match Head.len() == 2 && Head[1] == ':' {
		true => {
			return Err("a module identity must not name a filesystem volume"
				.to_string());
		},

		false => {},
	}

	for Segment in Replaced.split('/') {
		match Segment == ".." {
			true => {
				return Err("a module identity must not traverse above its \
				            root"
					.to_string());
			},

			false => {},
		}
	}

	Ok(())
}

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

	for Export in Each.Exports.iter() {
		let Statement = match Export.Replacement == Export.Original {
			true => {
				crate::Rewrite::Programs::Substitute_Re_Export_Bare(
					&Export.Original,
					Specifier,
				)
			},

			false => {
				crate::Rewrite::Programs::Substitute_Re_Export_Alias(
					&Export.Replacement,
					&Export.Original,
					Specifier,
				)
			},
		};

		Text.push_str(&Statement);

		Text.push('\n');
	}

	if Each.IncludeDefault {
		Text.push_str(&crate::Rewrite::Programs::Substitute_Re_Export_Default(
			Specifier,
		));

		Text.push('\n');
	}

	Text
}

/// Materialise one substitution, or refuse it with the reason.
pub fn Fn(Each:&Type::Substitution) -> Type::Materialization {
	match Each.Surface {
		crate::Substitute::Type::Surface::Registration => {
			return crate::Substitute::Type::Materialization::Refused {
				Reason:format!(
					"{}: the contract is a registration effect, not an export \
					 surface",
					Each.Identity
				),
			};
		},

		crate::Substitute::Type::Surface::Export => {},
	}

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

	for Module in [&Each.OriginalModule, &Each.ProviderModule] {
		match Valid(Module) {
			Ok(_) => {},

			Err(Reason) => {
				return Type::Materialization::Refused { Reason };
			},
		}
	}

	if Normalised(&Each.OriginalModule) == Normalised(&Each.ProviderModule) {
		return Type::Materialization::Refused {
			Reason:"a substitution must replace one module with another"
				.to_string(),
		};
	}

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	for Binding in &Each.Exports {
		match Seen.insert(Binding.Original.as_str()) {
			true => {},

			false => {
				return Type::Materialization::Refused {
					Reason:"a substitution must not forward one export name \
					        twice"
						.to_string(),
				};
			},
		}
	}

	let Relative = R!(Take_Some_Or(
		Specifier(&Each.OriginalModule, &Each.ProviderModule),
		Each,
		{
			return Type::Materialization::Refused {
				Reason:"the provider is not reachable from the original \
				        module's root"
					.to_string(),
			};
		}
	));

	Type::Materialization::Ok {
		Source:Source(Each, &Relative),

		Specifier:Relative.clone(),
	}
}
