//! # Policy::Schema::Exclude::Family::ImplKind: Kind implementation, columns and row validation for Family

impl Kind for super::Kind::Struct {
	type Body = crate::Exclude::Exclusion::ExcludeExclusion;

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

	const Name: &'static str = "RestExcludeFamily";

	fn Columns() -> &'static [&'static str] {
		&["Identity", "Kind", "Patterns"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Identity.trim().is_empty() || Row.Patterns.is_empty() {
			Err(String::from("exclusion family needs an identity and patterns"))
		} else if Row.Patterns.iter().any(|Pattern| Pattern.trim().is_empty()) {
			Err(String::from("exclusion family pattern must not be empty"))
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
