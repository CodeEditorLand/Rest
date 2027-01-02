//! # Policy::Schema::Exclude::BuiltInOmission::ImplKind: Kind implementation, columns and row validation for BuiltInOmission

impl Kind for super::Kind::Struct {
	type Body = crate::Exclude::BuiltIn::Entry;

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

	const Name: &'static str = "RestBuiltInOmission";

	fn Columns() -> &'static [&'static str] {
		&["Directory", "Decision", "Capability", "Reason"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Directory.trim().is_empty()
			|| Row.Capability.trim().is_empty()
			|| Row.Reason.trim().is_empty()
		{
			return Err(String::from(
				"built-in omission row needs directory, capability and reason",
			));
		}

		if Row.Directory.starts_with('/') {
			return Err(format!(
				"built-in omission directory `{}` must not start with '/'",
				Row.Directory
			));
		}

		match Row.Decision {
			crate::Exclude::BuiltIn::Decision::Blocked { Dependency }
				if Dependency.trim().is_empty() =>
			{
				Err(String::from(
					"blocked built-in omission needs a dependency closure",
				))
			},

			_ => Ok(()),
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
