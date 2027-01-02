//! # Policy::Schema::Extension::EntrySource::ImplKind: Kind implementation, columns and row validation for EntrySource

impl Kind for super::Kind::Struct {
	type Body = (&'static str, &'static str, &'static str);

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

	const Name: &'static str = "RestExtensionEntrySource";

	fn Columns() -> &'static [&'static str] {
		&["Extension", "ManifestEntry", "SourceModule"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty()
			|| Row.1.trim().is_empty()
			|| Row.2.trim().is_empty()
		{
			Err(String::from(
				"extension entry source row needs extension, manifest entry and source module",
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
