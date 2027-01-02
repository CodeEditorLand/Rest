//! # Policy::Schema::Research::ReachTopic::ImplKind: Kind implementation, columns and row validation for ReachTopic

impl Kind for super::Kind::Struct {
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

	const Name: &'static str = "RestReachTopic";

	fn Columns() -> &'static [&'static str] { &["Topic", "Seed"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			Err(String::from("reach topic row needs a topic and seed module"))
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
