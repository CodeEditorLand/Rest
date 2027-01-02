//! # Policy::Schema::Test::Package::ImplKind: Kind implementation, columns and row validation for Package

#[cfg(feature = "TestStage")]
impl Kind for super::Kind::Struct {
	type Body = crate::Test::Stage::Runtime::Package;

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

	const Name: &'static str = "RestTestPackage";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Requested", "Modules", "AllowDrift"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Name.trim().is_empty()
			|| Row.Requested.trim().is_empty()
			|| Row.Modules.is_empty()
		{
			Err(String::from(
				"test package row needs name, requested range and at least one module",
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
