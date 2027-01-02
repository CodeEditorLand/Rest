//! # Policy::Schema::Test::HarnessFile::ImplKind: Kind implementation, columns and row validation for HarnessFile

#[cfg(feature = "TestStage")]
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

	const Name: &'static str = "RestTestHarnessFile";

	fn Columns() -> &'static [&'static str] { &["File"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.trim().is_empty() {
			Err(String::from("test harness file row needs a file name"))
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
