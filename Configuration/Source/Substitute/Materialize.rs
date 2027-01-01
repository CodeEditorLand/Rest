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
//! - `Fn(<Type::Substitution::TypeSubstitution>) ->
//!   Type::Materialization::TypeMaterialization`: materialises one substitution
//!   or returns `Refused` with the reason.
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

pub mod Normalised;

pub mod Valid;

pub mod Segments;

pub mod Specifier;

pub mod Source;

/// Materialise one substitution, or refuse it with the reason.
///
/// Returns `Refused` with a reason rather than an error; the reason names the
/// rule the contract breaks.
pub fn Fn(
	Each: &Type::Substitution::TypeSubstitution,
) -> Type::Materialization::TypeMaterialization {
	match Each.Surface {
		crate::Substitute::Type::Surface::TypeSurfaceEnum::Registration => {
			return crate::Substitute::Type::Materialization::TypeMaterialization::Refused {
				Reason:format!(
					"{}: the contract is a registration effect, not an export \
					 surface",
					Each.Identity
				),
			};
		},

		crate::Substitute::Type::Surface::TypeSurfaceEnum::Export => {},
	}

	if Each.OriginalModule.is_empty() || Each.ProviderModule.is_empty() {
		return Type::Materialization::TypeMaterialization::Refused {
			Reason: "a substitution needs both an original module and a \
			        provider"
				.to_string(),
		};
	}

	if Each.Exports.is_empty() && !Each.IncludeDefault {
		return Type::Materialization::TypeMaterialization::Refused {
			Reason: "a substitution with no exports would erase the module"
				.to_string(),
		};
	}

	for Module in [&Each.OriginalModule, &Each.ProviderModule] {
		match Valid(Module) {
			Ok(_) => {},

			Err(Reason) => {
				return Type::Materialization::TypeMaterialization::Refused {
					Reason,
				};
			},
		}
	}

	if Normalised(&Each.OriginalModule) == Normalised(&Each.ProviderModule) {
		return Type::Materialization::TypeMaterialization::Refused {
			Reason: "a substitution must replace one module with another"
				.to_string(),
		};
	}

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Binding in &Each.Exports {
		match Seen.insert(Binding.Original.as_str()) {
			true => {},

			false => {
				return Type::Materialization::TypeMaterialization::Refused {
					Reason: "a substitution must not forward one export name \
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
			return Type::Materialization::TypeMaterialization::Refused {
				Reason: "the provider is not reachable from the original \
				        module's root"
					.to_string(),
			};
		}
	));

	Type::Materialization::TypeMaterialization::Ok {
		Source: Source(Each, &Relative),

		Specifier: Relative.clone(),
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Substitute::{
	Materialize::{
		Normalised::Fn as Normalised,
		Source::Fn as Source,
		Specifier::Fn as Specifier,
		Valid::Fn as Valid,
	},
	Type,
};
