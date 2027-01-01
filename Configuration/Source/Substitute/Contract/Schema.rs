//! # Substitute::Contract::Schema: substitution contracts as Container rows
//!
//! ## Contract
//!
//! - `SubstitutionKind` implements `Common::Notice::Kind` with `Body =
//!   Substitute::Type::Substitution::TypeSubstitution` (the existing typed
//!   contract row; no parallel row type or table).
//! - `Containers()` wraps every `Registry::Registry::Fn()` contract as a
//!   `Common::Notice::Container<SubstitutionKind>` with a `Declared` rule and
//!   `Rest.Substitute.Contract.Registry` origin; `Realised_Containers()` wraps
//!   the `Registry::Realised::Fn()` subset (the contracts `Substitute::Install`
//!   places a real Mountain-backed provider for) with a `Realised` rule, so the
//!   declared and realised contract sets are one typed owner with typed slots.
//! - `Validate(Row)` requires non-empty `Identity`, `OriginalModule`,
//!   `ProviderModule` and `Service`, relative forward-slash module paths (no
//!   leading `/` and no backslashes), and non-empty `Original`/`Replacement` on
//!   every declared `ExportBinding` (a contract may declare zero exports, as
//!   the browser workbench update registration does).
//! - `MUST NOT` read files, author rows or duplicate a registry: callers pass
//!   the rows the existing `Contract::Registry` owners return.
//!
//! ## Limits
//!
//! - In-memory typed projection only; `Substitute::Select`, `Materialize` and
//!   `Install` keep their existing behaviour and APIs.
//! - `Witness` file existence checks stay in `Contract::Registry::Witness`.

/// One substitution contract row: an upstream module replaced by a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SubstitutionKind;

impl Kind for SubstitutionKind {
	type Body = crate::Substitute::Type::Substitution::TypeSubstitution;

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

	const Name: &'static str = "RestSubstitutionContract";

	fn Columns() -> &'static [&'static str] {
		&[
			"Identity",
			"OriginalModule",
			"ProviderModule",
			"Service",
			"Exports",
			"IncludeDefault",
			"Surface",
		]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		for (Name, Value) in [
			("Identity", Row.Identity.as_str()),
			("OriginalModule", Row.OriginalModule.as_str()),
			("ProviderModule", Row.ProviderModule.as_str()),
			("Service", Row.Service),
		] {
			if Value.trim().is_empty() {
				return Err(format!(
					"substitution contract `{}`: {Name} must not be empty",
					Row.Identity
				));
			}
		}

		for (Name, Value) in [
			("OriginalModule", Row.OriginalModule.as_str()),
			("ProviderModule", Row.ProviderModule.as_str()),
		] {
			if Value.starts_with('/') || Value.contains('\\') {
				return Err(format!(
					"substitution contract `{}`: {Name} `{Value}` must be a relative forward-slash module path",
					Row.Identity
				));
			}
		}

		for Export in &Row.Exports {
			if Export.Original.trim().is_empty()
				|| Export.Replacement.trim().is_empty()
			{
				return Err(format!(
					"substitution contract `{}`: every export binding needs an Original and Replacement name",
					Row.Identity
				));
			}
		}

		Ok(())
	}
}

/// Wrap every declared contract as an `Container<SubstitutionKind>`.
pub fn Containers() -> Vec<Container<SubstitutionKind>> {
	crate::Substitute::Contract::Registry::Registry::Fn()
		.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<
				SubstitutionKind,
				ContainersPreset,
			>(format!("Substitution@{}", Row.Identity), Row)
		})
		.collect()
}

/// Wrap every contract `Substitute::Install` places a provider for.
pub fn Realised_Containers() -> Vec<Container<SubstitutionKind>> {
	crate::Substitute::Contract::Registry::Realised::Fn()
		.into_iter()
		.map(|Row| {
			Common::NoticeSupport::Wrap_Preset::<SubstitutionKind, RealisedPreset>(
				format!("Substitution@{}", Row.Identity),
				Row,
			)
		})
		.collect()
}

crate::Define_Rest_Preset!(
	ContainersPreset,
	"Substitute.Contract",
	"All",
	"Rest.Substitute.Contract.Registry",
	"Declared"
);

crate::Define_Rest_Preset!(
	RealisedPreset,
	"Substitute.Contract",
	"All",
	"Rest.Substitute.Contract.Registry.Realised",
	"Realised"
);

#[cfg(test)]
mod Tests {
	use Common::Notice::Kind as _;

	#[test]
	fn Substitution_Contracts_Project_To_Valid_Containers() {
		let Declared = super::Containers();

		assert!(!Declared.is_empty());

		for Row in &Declared {
			assert!(Row.Validate().is_ok(), "{}", Row.NoticeID);
		}

		let Realised = super::Realised_Containers();

		for Row in &Realised {
			assert!(Row.Validate().is_ok(), "{}", Row.NoticeID);
		}

		for Row in &Realised {
			assert!(
				Declared
					.iter()
					.any(|Each| Each.Body.Identity == Row.Body.Identity),
				"realised contract `{}` must also be declared",
				Row.Body.Identity
			);
		}
	}

	#[test]
	fn Substitution_Schema_Refuses_Invalid_Contracts() {
		let Base = crate::Substitute::Contract::Service::TelemetryService::Fn();

		assert!(super::SubstitutionKind::Validate(&Base).is_ok());

		let mut NoIdentity = Base.clone();

		NoIdentity.Identity.clear();

		assert!(super::SubstitutionKind::Validate(&NoIdentity).is_err());

		let mut AbsoluteModule = Base.clone();

		AbsoluteModule.OriginalModule = String::from("/vs/platform/x.js");

		assert!(super::SubstitutionKind::Validate(&AbsoluteModule).is_err());

		let mut BackslashModule = Base.clone();

		BackslashModule.ProviderModule = String::from("vs\\\\platform\\\\x.js");

		assert!(super::SubstitutionKind::Validate(&BackslashModule).is_err());

		let mut EmptyExport = Base.clone();

		EmptyExport.Exports[0].Replacement.clear();

		assert!(super::SubstitutionKind::Validate(&EmptyExport).is_err());

		let mut NoService = Base;

		NoService.Service = "";

		assert!(super::SubstitutionKind::Validate(&NoService).is_err());
	}

	crate::Define_Rest_Law_Test!(
		Law_Substitution_Declared,
		super::Containers,
		super::SubstitutionKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Substitution_Realised,
		super::Realised_Containers,
		super::SubstitutionKind
	);
}

use Common::Notice::{
	AbilityFields,
	Channel,
	Container,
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
