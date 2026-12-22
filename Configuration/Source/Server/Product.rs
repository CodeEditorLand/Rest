//! # Server::Product: the product policy a live module is realised under
//!
//! ## Contract
//!
//! - `Struct`: the product policy one tree (or one live module) is transformed
//!   under - `Defines` (store fold rules for the active variant), `Drag`
//!   (selectors extracted from the tree's CSS), `Disable` and `DisableUIFixes`
//!   (the gates the caller read once), and the selections resolved from the
//!   store's `Freeze` rows (`Contracts`, `Disabled`, `Configure_Selections`,
//!   `Sequential_Selections`).
//! - `Fn(Out:&Path, Disable:bool, DisableUIFixes:bool) -> Struct`: resolves the
//!   store's fold rules (`Define::Rules` with `Define::Variant`), extracts the
//!   drag selectors (`Rewrite::Drag::Extract`), and resolves the selection
//!   families from the store's `Freeze` rows (`Resolve`). A missing store
//!   resolves empty selections and prints a note; it never falls back to
//!   `Witness`.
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
//! - `MUST NOT` use `Witness()` in a production path: a family with no store
//!   row resolves empty.
//!
//! ## Limits
//!
//! - Extracts drag selectors from `Out` on every call; it does not cache them.
//! - `Realize` does not consult a `.map` sibling (`MapExists: false`).
//! - The `Freeze` schema has no `Disable` or `Sequential` kind, so `Disabled`
//!   and `Sequential_Selections` resolve empty until the store carries a row
//!   kind for them.
//! - A `Configure` row fills `Selection` only as far as its fields go: `Key`
//!   names the property, `Target` names the module (`.js` appended when
//!   absent, `vs/` kept), and `Value`'s JSON literal type supplies the
//!   registration shape (`true`/`false` -> `Boolean`, a JSON string ->
//!   `Schema`); any other JSON type is skipped with a printed note. The row's
//!   value is shape evidence only: `Configure` flips to fixed constants, so a
//!   selection carries no desired value.
//! - A `Substitute` row cannot fill `Substitute::Type::Substitution`:
//!   `Identity`, `OriginalModule`, `ProviderModule`, `Exports`,
//!   `IncludeDefault`, `Service` (still `&'static str`) and `Surface` have no
//!   `Freeze` fields and no row encoding is defined; `Freeze::Derive` never
//!   emits `Configure` or `Substitute` rows either. Such rows are skipped
//!   with a printed note and `Contracts` resolves empty.
//! - `Services` is always empty: no store reader exists for service tokens.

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

	/// The substitution contracts the store resolved (empty: no `Substitute`
	/// row maps to `Substitution` yet).
	pub Contracts:Vec<Substitute::Type::Substitution>,

	/// The disabled subjects the store resolved (empty: no `Disable` kind).
	pub Disabled:Vec<Disable::Selection>,

	/// The configuration selections the store's `Configure` rows resolved.
	pub Configure_Selections:Vec<Configure::Selection>,

	/// The sequential entries the store resolved (empty: no `Sequential`
	/// kind).
	pub Sequential_Selections:Vec<Sequential::Selection>,
}

/// The selection families the store's `Freeze` rows resolve to.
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

/// Resolve the selection families from the store's `Freeze` rows.
///
/// A missing or unreadable store resolves every family empty and prints a
/// note; it never falls back to `Witness`.
fn Resolve(Store:&Path, Variant:Option<&str>) -> Resolved {
	let mut Out = Resolved {
		Contracts:Vec::new(),

		Disabled:Vec::new(),

		Configure:Vec::new(),

		Sequential:Vec::new(),
	};

	if !Store.is_file() {
		println!(
			"note\tproduct selections: store {} is absent; Disable, Configure, Sequential and Substitute resolve empty",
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

	for Each in Rows {
		match Each.Kind.as_str() {
			"Configure" => {
				let Subject =
					match serde_json::from_str::<serde_json::Value>(&Each.Value) {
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
					Subject:Subject,

					Property:Each.Key.clone(),

					Module:Module,
				});
			},

			"Substitute" => {
				println!(
					"skipped\tsubstitute freeze {}: one Freeze row cannot fill a Substitution contract",
					Each.ID
				);
			},

			_ => {},
		}
	}

	Out
}

impl Struct {
	/// The whole-tree policy `Apply::Configured` takes.
	pub fn Policy(&self) -> Apply::Policy<'_> {
		Apply::Policy {
			Contracts:&self.Contracts,

			Disable:&self.Disabled,

			Configure:&self.Configure_Selections,

			Defines:&self.Defines,

			Drag:Some(&self.Drag),

			Sequential:&self.Sequential_Selections,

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

				Services:&[],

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
