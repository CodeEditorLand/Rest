//! # Bundle::Workbench::Variant: the bundle variant to boot entry mapping as Container rows
//!
//! ## Contract
//!
//! - `BundleVariantKind` implements `Common::Notice::Kind` with `Body =
//!   (&'static str, &'static str)`: the bundle variant name and its working
//!   boot entry, projected from `Bundle::Manifest::Schema::Variants` and the
//!   `Common::Bundle::Workbench::Entries` constants.
//! - `Entry_Of(Variant) -> Option<&'static str>` is the single variant to boot
//!   entry lookup used by `Bundle::Workbench::Fn`; an unknown variant yields
//!   `None` so the caller keeps its existing error message.
//! - `Rows()` and `Containers()` project every declared manifest variant as one
//!   row / `Common::Notice::Container<BundleVariantKind>` with a typed
//!   `RuleFields` guard and `Rest.Bundle.Workbench.Variant` origin.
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

/// Map one known bundle variant name to its working boot entry.
fn Entry_For(Variant: &str) -> Option<&'static str> {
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
pub fn Entry_Of(Variant: &str) -> Option<&'static str> {
	if !crate::Bundle::Manifest::Schema::Variants.contains(&Variant) {
		return None;
	}

	Entry_For(Variant)
}

/// One bundle variant and its working boot entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleVariantKind;

impl Kind for BundleVariantKind {
	type Body = (&'static str, &'static str);

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = NoFacets;

	const Name: &'static str = "RestBundleVariant";

	fn Columns() -> &'static [&'static str] { &["Variant", "Entry"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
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

/// Wrap every declared bundle variant as an `Container<BundleVariantKind>`.
pub fn Containers() -> Vec<Container<BundleVariantKind>> {
	Rows()
		.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<
				BundleVariantKind,
				ContainersPreset,
			>(format!("BundleVariant@{}", Row.0), Row)
		})
		.collect()
}

crate::Define_Rest_Preset!(
	ContainersPreset,
	"Bundle.Workbench",
	"All",
	"Rest.Bundle.Workbench.Variant"
);

#[cfg(test)]
mod Tests {
	use Common::Notice::Kind as _;

	#[test]
	fn Every_Manifest_Variant_Maps_To_One_Entry() {
		let Variants = crate::Bundle::Manifest::Schema::Variants;

		let Rows = super::Rows();

		assert!(!Rows.is_empty());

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
	fn Bundle_Variant_Containers_Project_To_Valid_Rows() {
		let Containers = super::Containers();

		assert!(!Containers.is_empty());

		for Row in &Containers {
			assert!(Row.Validate().is_ok(), "{}", Row.NoticeID);
		}

		assert!(super::BundleVariantKind::Validate(&("", "vs/x.js")).is_err());

		assert!(
			super::BundleVariantKind::Validate(&("electron", "/vs/x.js"))
				.is_err()
		);

		assert!(
			super::BundleVariantKind::Validate(&("electron", "vs\\x.js"))
				.is_err()
		);
	}

	crate::Define_Rest_Law_Test!(
		Law_BundleVariant,
		super::Containers,
		super::BundleVariantKind
	);
}

use Common::Notice::{
	AbilityFields,
	Channel,
	Container,
	ContainerMeasure,
	ContextFields,
	Kind,
	LayoutFields,
	LinkFields,
	NoFacets,
	NoticeStatus,
	OriginFields,
	RuleFields,
	ShapeFields,
	StoreFields,
	ViewFields,
	WireFields,
};
