//! # Policy::Schema::Packaging::ModulePlatform::ImplKind: Kind implementation, columns and row validation for ModulePlatform

impl Kind for super::Kind::Struct {
	type Body = &'static str;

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

	const Name: &'static str = "RestModulePlatform";

	fn Columns() -> &'static [&'static str] { &["Platform"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("module platform row needs a platform name"))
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
