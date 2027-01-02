//! # Policy::Schema::Product::Replacement::ImplKind: Kind implementation, columns and row validation for Replacement

impl Kind for super::Kind::Struct {
	type Body = (&'static str, String);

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

	const Name: &'static str = "RestProductReplacement";

	fn Columns() -> &'static [&'static str] { &["From", "To"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() || Row.0 == Row.1
		{
			Err(String::from(
				"product replacement row needs two distinct non-empty identities",
			))
		} else {
			Ok(())
		}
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
