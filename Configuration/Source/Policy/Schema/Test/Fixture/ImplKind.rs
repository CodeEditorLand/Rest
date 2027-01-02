//! # Policy::Schema::Test::Fixture::ImplKind: Kind implementation, columns and row validation for Fixture

#[cfg(feature = "TestStage")]
impl Kind for super::Kind::Struct {
	type Body = crate::Test::Stage::Runtime::Fixture;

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

	const Name: &'static str = "RestTestFixture";

	fn Columns() -> &'static [&'static str] { &["Path", "Directory"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Path.trim().is_empty() {
			Err(String::from("test fixture row needs a path"))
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
