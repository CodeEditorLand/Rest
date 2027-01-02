//! # Policy::Schema::Rewrite::OwnedModule::ImplKind: Kind implementation, columns and row validation for OwnedModule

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

	const Name: &'static str = "RestRewriteOwnedModule";

	fn Columns() -> &'static [&'static str] { &["Owner", "Module"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.0.trim().is_empty() || Row.1.trim().is_empty() {
			return Err(String::from(
				"rewrite-owned module row needs an owner and module",
			));
		}

		if Row.1.starts_with('/')
			|| Row
				.1
				.split('/')
				.any(|Segment| Segment.is_empty() || Segment == "..")
		{
			return Err(format!(
				"rewrite-owned module `{}` must be a contained tree-relative path",
				Row.1
			));
		}

		Ok(())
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
