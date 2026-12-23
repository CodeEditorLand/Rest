//! # Server::Product: the product policy a live module is realised under
//!
//! ## Contract
//!
//! - `Struct`: the product policy one tree (or one live module) is transformed
//!   under - `Defines` (store fold rules for the active variant), `Drag`
//!   (selectors extracted from the tree's CSS), `Disable` and `DisableUIFixes`
//!   (the gates the caller read once), and the selections resolved from the
//!   store's `Freeze` rows and the product's declared facts (`Contracts`,
//!   `Disabled`, `Configure_Selections`, `Sequential_Selections`).
//! - `Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct`: resolves the
//!   store's fold rules (`Define::Rules` with `Define::Variant`), extracts the
//!   drag selectors (`Rewrite::Drag::Extract`), and resolves the selection
//!   families (`Resolve`): `Configure` from `Configure` rows, `Contracts` from
//!   `Substitute` rows, and the product's declared disabled and sequential
//!   selections (`Disable::Witness`, `Sequential::Witness`) when no `Disable`
//!   or `Sequential` row is present. When the store carries no `Substitute`
//!   row, `Contracts` is `Substitute::Contract::Realised()` (the contracts Rest
//!   ships a provider for). A missing store still resolves the declared
//!   selections and prints a note; it never falls back to `Witness` for
//!   `Contracts`.
//! - `Policy(&self) -> Apply::Policy<'_>`: the whole-tree policy
//!   `Apply::Configured` takes, carrying the resolved selections.
//! - `Realize(&self, Module:&str, Text:&str) -> Realize::Outcome`: runs
//!   `Realize::Fn` on one module with the same policy and resolved selections
//!   (`MapExists: false`, `Bundled: false`).
//! - `Configured(&self, Out:&Path) -> Apply::Report`: the whole-tree walk with
//!   `Policy`.
//! - `MUST` be the one owner of the policy: `Server::Fn` and the live watch
//!   both build it here, so a gate, fold rule or selection cannot differ
//!   between a tree build and a watched module.
//! - `MUST NOT` use `Witness()` for `Contracts`: a family with no store row
//!   resolves from the declared contract registry or stays empty.
//!
//! ## Limits
//!
//! - Extracts drag selectors from `Out` on every call; it does not cache them.
//! - `Realize` does not consult a `.map` sibling (`MapExists: false`).
//! - A `Disable` row names the module in `Target`, the subject in `Key` and the
//!   subject kind (`Capability` or `Contribution`) in `Value`; a `Disable` row
//!   may also swap `Key` and `Value`. A `Sequential` row names the module in
//!   `Target`, the entry in `Key` and any JSON literal in `Value` as the
//!   selection marker. A row of either kind supersedes the corresponding
//!   declared witness. The Store `Freeze` schema (outside this element) must
//!   admit both kinds before such rows can be written; until then the families
//!   resolve from the declared witnesses.
//! - A `Configure` row fills `Selection` only as far as its fields go: `Key`
//!   names the property, `Target` names the module (`.js` appended when absent,
//!   `vs/` kept), and `Value`'s JSON literal type supplies the registration
//!   shape (`true`/`false` -> `Boolean`, a JSON string -> `Schema`); any other
//!   JSON type is skipped with a printed note. The row's value is shape
//!   evidence only: `Configure` flips to fixed constants, so a selection
//!   carries no desired value.
//! - A `Substitute` row is resolved against `Substitute::Contract::Registry`:
//!   `Target` names the original module, `Key` names the service token or
//!   contract identity, and a string `Value` names a registered provider
//!   module; an object `Value` may carry `providerModule`, `exports`,
//!   `includeDefault`, `identity` and `surface`. A row that names no registered
//!   contract is skipped with a printed note.
//! - The whole-tree `Apply` pass is restricted to `telemetryService`: the
//!   update contracts are registration surfaces (not materialisable) and
//!   `Substitute::Install` places the gallery provider beside a copied upstream
//!   module whose marker is load-bearing, so re-materialising that original
//!   would let the next install copy the re-export over the native copy.
//!   `Substitute::Install` remains the owner of the update and gallery provider
//!   placement. An explicit `Substitute` Freeze row lifts this default
//!   restriction (the row is the product's decision). No store reader exists
//!   for service tokens; the token list is the product's declared decision.
//!
//! Because: a gate, fold rule or selection is one product fact, and a tree
//! build and a watched module must not disagree about it.

use std::path::Path;

use crate::{
	Apply,
	Configure,
	Define,
	Disable,
	Realize,
	Rewrite,
	Sequential,
	Substitute,
};

/// The product policy one tree (or one live module) is transformed under.
pub struct Struct {
	/// The store's fold rules for the active variant.
	pub Defines:Vec<Define::Rule>,

	/// The drag/no-drag selectors extracted from the tree's CSS.
	pub Drag:Rewrite::Drag::Selectors,

	/// The master `Disable` gate: true skips every payload and transform.
	pub Disable:bool,

	/// The `DisableUIFixes` gate: true skips the UI/rendering payloads.
	pub DisableUIFixes:bool,

	/// The substitution contracts the store and the declared registry
	/// resolved.
	pub Contracts:Vec<Substitute::Type::Substitution>,

	/// The disabled subjects the product declared.
	pub Disabled:Vec<Disable::Selection>,

	/// The configuration selections the store's `Configure` rows resolved.
	pub Configure_Selections:Vec<Configure::Selection>,

	/// The sequential entries the product declared.
	pub Sequential_Selections:Vec<Sequential::Selection>,
}

/// The selection families the store's `Freeze` rows and the product's declared
/// facts resolve to.
struct Resolved {
	/// The substitution contracts.
	Contracts:Vec<Substitute::Type::Substitution>,

	/// The disabled subjects.
	Disabled:Vec<Disable::Selection>,

	/// The configuration selections.
	Configure:Vec<Configure::Selection>,

	/// The sequential entries.
	Sequential:Vec<Sequential::Selection>,
}

/// Resolve the policy for `Out` under the caller's gates.
pub fn Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct {
	let Variant = crate::Define::Variant();

	let Store = crate::CLI::Run::Store::Path();

	let Store = Path::new(&Store);

	let Resolved = Resolve(Store, Variant.as_deref());

	Struct {
		Defines:match crate::Define::Rules(Store, Variant.as_deref()) {
			Ok(Each) => Each,

			Err(Cause) => {
				println!("refused\tfreeze rules: {Cause}");

				Vec::new()
			},
		},

		Drag:crate::Rewrite::Drag::Extract(Out),

		Disable,

		DisableUIFixes,

		Contracts:Resolved.Contracts,

		Disabled:Resolved.Disabled,

		Configure_Selections:Resolved.Configure,

		Sequential_Selections:Resolved.Sequential,
	}
}

/// The contracts Rest ships a provider for.
fn Default_Contracts() -> Vec<Substitute::Type::Substitution> {
	Substitute::Contract::Realised()
}

/// The service tokens the whole-tree `Apply` pass may materialise.
///
/// The update contracts are registration surfaces and the gallery provider is
/// installed beside a copied upstream module by `Substitute::Install`; only
/// the telemetry re-export is safe to apply here.
const Services:&[&str] = &["telemetryService"];

/// Resolve the selection families from the store's `Freeze` rows and the
/// product's declared facts.
///
/// A missing or unreadable store leaves `Configure` empty, uses the declared
/// contract registry and the declared `Disable`/`Sequential` selections, and
/// prints a note; it never falls back to `Witness` for contracts.
fn Resolve(Store:&Path, Variant:Option<&str>) -> Resolved {
	let mut Out = Resolved {
		Contracts:Default_Contracts(),

		Disabled:Disable::Witness(),

		Configure:Vec::new(),

		Sequential:Sequential::Witness(),
	};

	let mut Disable_Rows:Vec<Disable::Selection> = Vec::new();

	let mut Sequential_Rows:Vec<Sequential::Selection> = Vec::new();

	let mut Saw_Disable = false;

	let mut Saw_Sequential = false;

	if !Store.is_file() {
		println!(
			"note\tproduct selections: store {} is absent; Configure resolves \
			 empty, Contracts use the declared registry, Disable and \
			 Sequential use the declared selections",
			Store.display()
		);

		return Out;
	}

	let Rows = match Variant {
		Some(Each) => Store::Freeze::For_Variant(Store, Each),

		None => Store::Freeze::Read(Store),
	};

	let Rows = match Rows {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused\tfreeze selections: {Cause}");

			return Out;
		},
	};

	let mut Freeze_Contracts:Vec<Substitute::Type::Substitution> = Vec::new();

	let mut Saw_Substitute = false;

	for Each in Rows {
		match Each.Kind.as_str() {
			"Configure" => {
				let Subject = match serde_json::from_str::<serde_json::Value>(
					&Each.Value,
				) {
					Ok(serde_json::Value::Bool(_)) => {
						Configure::Subject::Boolean
					},

					Ok(serde_json::Value::String(_)) => {
						Configure::Subject::Schema
					},

					_ => {
						println!(
							"skipped\tconfigure freeze {}: value `{}` is neither a boolean nor a string literal",
							Each.ID, Each.Value
						);

						continue;
					},
				};

				let Module = match Each.Target.ends_with(".js") {
					true => Each.Target.clone(),

					false => format!("{}.js", Each.Target),
				};

				Out.Configure.push(Configure::Selection {
					Subject,

					Property:Each.Key.clone(),

					Module,
				});
			},

			"Substitute" => {
				Saw_Substitute = true;

				match Freeze_Contract(&Each) {
					Some(Contract) => Freeze_Contracts.push(Contract),

					None => {
						println!(
							"skipped\tsubstitute freeze {}: target `{}`, key `{}` and value `{}` name no registered substitution contract",
							Each.ID, Each.Target, Each.Key, Each.Value
						);
					},
				}
			},

			"Disable" => {
				Saw_Disable = true;

				match Disable_Row(&Each) {
					Some(Selection) => Disable_Rows.push(Selection),

					None => {
						println!(
							"skipped\tdisable freeze {}: target `{}`, key `{}` and value `{}` name no disable selection (expected a `Capability` or `Contribution` value)",
							Each.ID, Each.Target, Each.Key, Each.Value
						);
					},
				}
			},

			"Sequential" => {
				Saw_Sequential = true;

				match Sequential_Row(&Each) {
					Some(Selection) => Sequential_Rows.push(Selection),

					None => {
						println!(
							"skipped\tsequential freeze {}: value `{}` is not a JSON literal",
							Each.ID, Each.Value
						);
					},
				}
			},

			_ => {},
		}
	}

	if Saw_Substitute {
		Out.Contracts = Freeze_Contracts;
	}

	if Saw_Disable {
		Out.Disabled = Disable_Rows;
	}

	if Saw_Sequential {
		Out.Sequential = Sequential_Rows;
	}

	Out
}

/// One `Disable` Freeze row as a disable selection: `Target` is the module,
/// `Key` the subject name and `Value` the JSON string `Capability` or
/// `Contribution` (the kind and name may be swapped).
fn Disable_Row(Row:&Store::Freeze::Type) -> Option<Disable::Selection> {
	let Kind = match serde_json::from_str::<serde_json::Value>(&Row.Value) {
		Ok(serde_json::Value::String(Text)) => Text,

		_ => return None,
	};

	// The declared convention is `Key` = subject name and `Value` = subject
	// kind; also accept the two swapped, so a row that puts the kind in `Key`
	// still resolves.
	let Is_Kind = matches!(Kind.as_str(), "Capability" | "Contribution");

	let (Kind, Name) = match Is_Kind {
		true => (Kind, Row.Key.clone()),

		false => {
			match Row.Key.as_str() {
				"Capability" | "Contribution" => (Row.Key.clone(), Kind),

				_ => return None,
			}
		},
	};

	let Subject = match Kind.as_str() {
		"Capability" => Disable::Subject::Capability(Name),

		"Contribution" => Disable::Subject::Contribution(Name),

		_ => return None,
	};

	Some(Disable::Selection { Subject, Module:Row.Target.clone() })
}

/// One `Sequential` Freeze row as a sequential selection: `Target` is the
/// module and `Key` the entry; `Value` is the selection marker.
fn Sequential_Row(Row:&Store::Freeze::Type) -> Option<Sequential::Selection> {
	serde_json::from_str::<serde_json::Value>(&Row.Value).ok()?;

	Some(Sequential::Selection {
		Entry:Row.Key.clone(),

		Module:Row.Target.clone(),
	})
}

/// One `Substitute` Freeze row as a substitution contract.
fn Freeze_Contract(
	Row:&Store::Freeze::Type,
) -> Option<Substitute::Type::Substitution> {
	let Value:serde_json::Value = serde_json::from_str(&Row.Value).ok()?;

	let Known = || -> Option<Substitute::Type::Substitution> {
		Substitute::Contract::Registry().into_iter().find(|Each| {
			Each.OriginalModule == Row.Target
				|| Each.Service == Row.Key
				|| Each.Identity == Row.Key
		})
	};

	match Value {
		serde_json::Value::Bool(false) => None,

		serde_json::Value::Bool(true) => Known(),

		serde_json::Value::String(Text) => {
			match Known() {
				Some(Each) => Some(Each),

				None => {
					Substitute::Contract::Registry().into_iter().find(|Each| {
						Each.ProviderModule == Text || Each.Identity == Text
					})
				},
			}
		},

		serde_json::Value::Object(Object) => {
			let Provider = Object
				.get("providerModule")
				.or_else(|| Object.get("provider"))
				.and_then(|Each| Each.as_str())?
				.to_string();

			let mut Exports:Vec<Substitute::Type::ExportBinding> = Vec::new();

			if let Some(Items) =
				Object.get("exports").and_then(|Each| Each.as_array())
			{
				for Item in Items {
					match Item {
						serde_json::Value::String(Name) => {
							Exports.push(Substitute::Type::ExportBinding {
								Original:Name.clone(),

								Replacement:Name.clone(),
							});
						},

						serde_json::Value::Object(Prop) => {
							let Some(Original) = Prop
								.get("original")
								.and_then(|Each| Each.as_str())
								.map(str::to_string)
							else {
								continue;
							};

							let Replacement = Prop
								.get("replacement")
								.and_then(|Each| Each.as_str())
								.map(str::to_string)
								.unwrap_or_else(|| Original.clone());

							Exports.push(Substitute::Type::ExportBinding {
								Original,

								Replacement,
							});
						},

						_ => {},
					}
				}
			}

			let IncludeDefault = Object
				.get("includeDefault")
				.and_then(|Each| Each.as_bool())
				.unwrap_or(false);

			let Identity = Object
				.get("identity")
				.and_then(|Each| Each.as_str())
				.unwrap_or(Row.ID.as_str())
				.to_string();

			let Surface = match Object
				.get("surface")
				.and_then(|Each| Each.as_str())
				.unwrap_or("Export")
			{
				"Registration" => Substitute::Type::Surface::Registration,

				_ => Substitute::Type::Surface::Export,
			};

			let Service = Substitute::Contract::Registry()
				.into_iter()
				.find(|Each| {
					Each.Service == Row.Key
						|| Each.Identity == Row.Key
						|| Each.OriginalModule == Row.Target
				})
				.map(|Each| Each.Service)
				.unwrap_or("");

			Some(Substitute::Type::Substitution {
				Exports,

				Identity,

				IncludeDefault,

				OriginalModule:Row.Target.clone(),

				ProviderModule:Provider,

				Service,

				Surface,
			})
		},

		_ => None,
	}
}

impl Struct {
	/// The service tokens the whole-tree `Apply` pass may materialise.
	///
	/// An explicit `Substitute` Freeze row is authoritative and lifts the
	/// default restriction to `telemetryService`.
	fn Applied_Services(&self) -> &'static [&'static str] {
		let Explicit = self.Contracts.iter().any(|Each| {
			!Substitute::Contract::Realised()
				.iter()
				.any(|Known| Known.Identity == Each.Identity)
		});

		match Explicit {
			true => &[],

			false => Services,
		}
	}

	/// The whole-tree policy `Apply::Configured` takes.
	pub fn Policy(&self) -> Apply::Policy<'_> {
		Apply::Policy {
			Contracts:&self.Contracts,

			Disable:&self.Disabled,

			Configure:&self.Configure_Selections,

			Defines:&self.Defines,

			Drag:Some(&self.Drag),

			Sequential:&self.Sequential_Selections,

			Services:self.Applied_Services(),

			Skip:self.Disable,

			SkipUI:self.DisableUIFixes,

			..Apply::Policy::Empty()
		}
	}

	/// Realise one module through the same policy the tree build applies.
	pub fn Realize(&self, Module:&str, Text:&str) -> Realize::Outcome {
		Realize::Fn(
			Module,
			Text,
			&Realize::Context {
				Contracts:&self.Contracts,

				MapExists:false,

				Bundled:false,

				Disable:&self.Disabled,

				Configure:&self.Configure_Selections,

				Defines:&self.Defines,

				Sequential:&self.Sequential_Selections,

				Services:self.Applied_Services(),

				Skip:self.Disable,

				SkipUI:self.DisableUIFixes,

				Drag:Some(&self.Drag),
			},
		)
	}

	/// Apply the policy to every module under `Out`.
	pub fn Configured(&self, Out:&Path) -> Apply::Report {
		Apply::Configured(Out, &self.Policy())
	}
}
