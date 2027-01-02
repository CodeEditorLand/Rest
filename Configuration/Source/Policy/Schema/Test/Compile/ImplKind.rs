//! # Policy::Schema::Test::Compile::ImplKind: Kind implementation, columns and row validation for Compile

#[cfg(feature = "TestStage")]
impl Kind for super::Kind::Struct {
	type Body = crate::Test::Build::Extension::Catalog::Compile::Struct;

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

	const Name: &'static str = "RestTestCompile";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Extension", "Source", "Output", "Escape", "Skip"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.ID.trim().is_empty()
			|| Row.Extension.trim().is_empty()
			|| Row.Source.trim().is_empty()
			|| Row.Output.trim().is_empty()
		{
			Err(String::from(
				"test compile row needs id, extension, source and output",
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
