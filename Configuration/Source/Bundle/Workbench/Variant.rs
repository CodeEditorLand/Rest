//! # Bundle::Workbench::Variant: the bundle variant to boot entry mapping as Schema + Instance<S: Schema>
//!
//! ## Contract
//!
//! - `BundleVariantSchema` implements `Common::Surface::Schema::Schema` with
//!   `Row = (&'static str, &'static str)`: the bundle variant name and its
//!   working boot entry, projected from `Bundle::Manifest::Schema::Variants`
//!   and the `Common::Bundle::Workbench::Entries` constants.
//! - `Entry_Of(Variant) -> Option<&'static str>` is the single variant to boot
//!   entry lookup used by `Bundle::Workbench::Fn`; an unknown variant yields
//!   `None` so the caller keeps its existing error message.
//! - `Rows()` and `Instances()` project every declared manifest variant as one
//!   row / `Common::Surface::Schema::Instance<BundleVariantSchema>` with a
//!   `Policy` guard and `Rest.Bundle.Workbench.Variant` provenance.
//! - `Validate(Row)` requires a non-empty variant and a relative forward-slash
//!   boot entry (no leading `/` and no backslashes).
//! - `MUST NOT` author a variant list: `Bundle::Manifest::Schema::Variants`
//!   stays the single closed vocabulary and `Entries` stays the single owner of
//!   each boot entry path.
//!
//! ## Limits
//!
//! - Pure in-memory mapping; `Bundle::Workbench::Fn` keeps validating the
//!   request schema, mode, logical entry and compiled tree.

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

fn Provenance_Of() -> Provenance::Struct {
	Provenance::Struct {
		Generator:String::from("Rest.Bundle.Workbench.Variant"),

		Upstream_Version:String::new(),

		Upstream_Digest:String::new(),

		Certificate:String::new(),
	}
}

fn Policy_Of() -> Policy::Struct {
	Policy::Struct {
		Reply:String::new(),

		Effect:String::new(),

		Guard:String::from("Policy"),

		Scope:String::from("Global"),

		Capability:String::from("Bundle.Workbench"),

		Tier:String::from("All"),
	}
}

/// Map one known bundle variant name to its working boot entry.
fn Entry_For(Variant:&str) -> Option<&'static str> {
	match Variant {
		"electron" => Some(Common::Bundle::Workbench::Entries::Electron::Const),

		"browser" | "workbench" => {
			Some(Common::Bundle::Workbench::Entries::Browser::Const)
		},

		"sessions" => Some(Common::Bundle::Workbench::Entries::Sessions::Const),

		_ => None,
	}
}

/// The working boot entry for one bundle variant, or `None` when the variant is
/// not in the closed manifest vocabulary.
pub fn Entry_Of(Variant:&str) -> Option<&'static str> {
	if !crate::Bundle::Manifest::Schema::Variants.contains(&Variant) {
		return None;
	}

	Entry_For(Variant)
}

/// One bundle variant and its working boot entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleVariantSchema;

impl Kind for BundleVariantSchema {
	type Row = (&'static str, &'static str);

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for BundleVariantSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestBundleVariant";

	fn Columns() -> &'static [&'static str] {
		&["Variant", "Entry"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			return Err(String::from(
				"bundle variant row needs a variant and boot entry",
			));
		}

		if Row.1.starts_with('/') || Row.1.contains('\\') {
			return Err(format!(
				"bundle variant `{}`: entry `{}` must be a relative forward-slash module path",
				Row.0, Row.1
			));
		}

		Ok(())
	}
}

/// Every manifest variant paired with its working boot entry.
pub fn Rows() -> Vec<(&'static str, &'static str)> {
	crate::Bundle::Manifest::Schema::Variants
		.iter()
		.filter_map(|Variant| Entry_For(Variant).map(|Entry| (*Variant, Entry)))
		.collect()
}

/// Wrap every declared bundle variant as an `Instance<BundleVariantSchema>`.
pub fn Instances() -> Vec<Instance<BundleVariantSchema>> {
	Rows()
		.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("BundleVariant@{}", Row.0),

				Row,

				Policy_Of(),

				Provenance_Of(),
			)
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use Common::Surface::Schema::Schema as _;

	#[test]
	fn Every_Manifest_Variant_Maps_To_One_Entry() {
		let Variants = crate::Bundle::Manifest::Schema::Variants;

		let Rows = super::Rows();

		assert_eq!(Rows.len(), Variants.len());

		for Variant in Variants {
			assert!(
				super::Entry_Of(Variant).is_some(),
				"manifest variant `{Variant}` must map to a boot entry"
			);
		}

		assert_eq!(
			super::Entry_Of("electron"),
			Some(Common::Bundle::Workbench::Entries::Electron::Const)
		);

		assert_eq!(
			super::Entry_Of("browser"),
			Some(Common::Bundle::Workbench::Entries::Browser::Const)
		);

		assert_eq!(
			super::Entry_Of("workbench"),
			Some(Common::Bundle::Workbench::Entries::Browser::Const)
		);

		assert_eq!(
			super::Entry_Of("sessions"),
			Some(Common::Bundle::Workbench::Entries::Sessions::Const)
		);

		assert_eq!(super::Entry_Of("unknown"), None);
	}

	#[test]
	fn Bundle_Variant_Instances_Project_To_Valid_Knowledge() {
		let Instances = super::Instances();

		assert_eq!(
			Instances.len(),
			crate::Bundle::Manifest::Schema::Variants.len()
		);

		let Knowledge =
			Common::Surface::Schema::Knowledge::<super::BundleVariantSchema>::From(
				Instances,
				"1",
				"All",
				"Rest.Bundle.Workbench.Variant",
				"Default",
			);

		assert!(Knowledge.Validate().is_ok());

		assert!(super::BundleVariantSchema::Validate(&("", "vs/x.js")).is_err());

		assert!(
			super::BundleVariantSchema::Validate(&("electron", "/vs/x.js"))
				.is_err()
		);

		assert!(
			super::BundleVariantSchema::Validate(&("electron", "vs\\x.js"))
				.is_err()
		);
	}
}
