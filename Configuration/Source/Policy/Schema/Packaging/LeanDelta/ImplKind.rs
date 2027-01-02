//! # Policy::Schema::Packaging::LeanDelta::ImplKind: Kind implementation, columns and row validation for LeanDelta

impl Kind for super::Kind::Struct {
	type Body = (&'static str, &'static [&'static str]);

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

	const Name: &'static str = "RestLeanDelta";

	fn Columns() -> &'static [&'static str] { &["Feature", "Packages"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.is_empty() {
			return Err(String::from(
				"lean delta row needs a feature name and at least one package",
			));
		}

		if Row.1.iter().any(|Each| Each.trim().is_empty()) {
			return Err(format!(
				"lean delta `{}` contains an empty package name",
				Row.0
			));
		}

		Ok(())
	}
}

use Common::Notice::{
	AbilityFields,
	Channel,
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
