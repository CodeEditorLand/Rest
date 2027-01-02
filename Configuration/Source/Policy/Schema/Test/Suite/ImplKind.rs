//! # Policy::Schema::Test::Suite::ImplKind: Kind implementation, columns and row validation for Suite

#[cfg(feature = "TestStage")]
impl Kind for super::Kind::Struct {
	type Body = crate::Test::Build::Extension::Catalog::Suite::Struct;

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

	const Name: &'static str = "RestTestSuite";

	fn Columns() -> &'static [&'static str] {
		&[
			"ID",
			"Extension",
			"Compile",
			"TestPrefix",
			"DevelopmentPath",
			"TestsPath",
			"Workspace",
		]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.ID.trim().is_empty()
			|| Row.Extension.trim().is_empty()
			|| Row.Compile.trim().is_empty()
			|| Row.Tests_Path.trim().is_empty()
		{
			Err(String::from(
				"test suite row needs id, extension, compile and tests path",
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
