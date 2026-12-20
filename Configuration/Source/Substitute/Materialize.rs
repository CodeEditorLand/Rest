//! # Substitute::Materialize: one substitution as an ESM re-export
//!
//! ## Contract
//!
//! - `Specifier(<OriginalModule>, <ProviderModule>) -> Option<String>`: the
//!   relative ESM specifier from the original module's directory to the
//!   provider, or `None` when the provider is not reachable from the module
//!   root.
//! - `Source(<Substitution>, <Specifier>) -> String`: the ESM text that
//!   re-exports each provider name under the original name, plus `default` when
//!   `IncludeDefault` is set.
//! - `Fn(<Substitution>) -> Type::Materialization`: materialises one
//!   substitution or returns `Refused` with the reason.
//! - Refuses a `Registration` surface, an empty original or provider module, no
//!   exports and no default, an invalid module identity, the same module on
//!   both sides, a duplicate original export name, and an unreachable provider
//!   (mechanism: `Materialization::Refused`).
//! - `MUST` produce deterministic text: the same substitution yields the same
//!   bytes (no timestamp, environment or directory listing).
//!
//! ## Limits
//!
//! - Does not write the module or verify that the exports exist; `Apply` writes
//!   it and `Infer` verifies the names.
//! - `Specifier` requires the original module to have a directory and the
//!   provider to share at least one leading segment with it.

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
		Text.push_str(
			(match Export.Replacement == Export.Original {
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
			})
			.trim_end(),
		);

		Text.push('\n');
	}

	if Each.IncludeDefault {
		Text.push_str(
			crate::Rewrite::Programs::Substitute_Re_Export_Default(Specifier)
				.trim_end(),
		);

		Text.push('\n');
	}

	Text
}

/// Materialise one substitution, or refuse it with the reason.
///
/// Returns `Refused` with a reason rather than an error; the reason names the
/// rule the contract breaks.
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
