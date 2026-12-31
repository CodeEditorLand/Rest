//! # Substitute::Contract::Schema: substitution contracts as Schema + Instance<S: Schema>
//!
//! ## Contract
//!
//! - `SubstitutionSchema` implements `Common::Surface::Schema::Schema` with
//!   `Row = Substitute::Type::Substitution::Struct` (the existing typed contract
//!   row; no parallel row type or table).
//! - `Instances()` wraps every `Registry::Registry::Fn()` contract as a
//!   `Common::Surface::Schema::Instance<SubstitutionSchema>` with a `Declared`
//!   policy and `Rest.Substitute.Contract.Registry` provenance;
//!   `Realised_Instances()` wraps the `Registry::Realised::Fn()` subset (the
//!   contracts `Substitute::Install` places a real Mountain-backed provider for)
//!   with a `Realised` policy, so the declared and realised contract sets are
//!   one typed owner with policy rows.
//! - `Validate(Row)` requires non-empty `Identity`, `OriginalModule`,
//!   `ProviderModule` and `Service`, relative forward-slash module paths (no
//!   leading `/` and no backslashes), and non-empty `Original`/`Replacement` on every
//!   declared `ExportBinding` (a contract may declare zero exports, as the
//!   browser workbench update registration does).
//! - `MUST NOT` read files, author rows or duplicate a registry: callers pass
//!   the rows the existing `Contract::Registry` owners return.
//!
//! ## Limits
//!
//! - In-memory schema/instance projection only; `Substitute::Select`,
//!   `Materialize` and `Install` keep their existing behaviour and APIs.
//! - `Witness` file existence checks stay in `Contract::Registry::Witness`.

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

fn Provenance_Of(Generator:&str) -> Provenance::Struct {
	Provenance::Struct {
		Generator:Generator.to_string(),

		Upstream_Version:String::new(),

		Upstream_Digest:String::new(),

		Certificate:String::new(),
	}
}

fn Policy_Of(Guard:&str) -> Policy::Struct {
	Policy::Struct {
		Reply:String::new(),

		Effect:String::new(),

		Guard:Guard.to_string(),

		Scope:String::from("Global"),

		Capability:String::from("Substitute.Contract"),

		Tier:String::from("All"),
	}
}

/// One substitution contract row: an upstream module replaced by a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SubstitutionSchema;

impl Kind for SubstitutionSchema {
	type Row = crate::Substitute::Type::Substitution::Struct;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for SubstitutionSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestSubstitutionContract";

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

	fn Visitors() -> &'static [&'static str] { &["Validate", "Witness"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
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

/// Wrap every declared contract as an `Instance<SubstitutionSchema>`.
pub fn Instances() -> Vec<Instance<SubstitutionSchema>> {
	crate::Substitute::Contract::Registry::Registry::Fn()
		.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("Substitution@{}", Row.Identity),

				Row,

				Policy_Of("Declared"),

				Provenance_Of("Rest.Substitute.Contract.Registry"),
			)
		})
		.collect()
}

/// Wrap every contract `Substitute::Install` places a provider for.
pub fn Realised_Instances() -> Vec<Instance<SubstitutionSchema>> {
	crate::Substitute::Contract::Registry::Realised::Fn()
		.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("Substitution@{}", Row.Identity),

				Row,

				Policy_Of("Realised"),

				Provenance_Of("Rest.Substitute.Contract.Registry.Realised"),
			)
		})
		.collect()
}

#[cfg(test)]
mod Tests {
	use Common::Surface::Schema::{Knowledge, Schema as _};

	#[test]
	fn Substitution_Contracts_Project_To_Valid_Knowledge() {
		let Declared = super::Instances();

		assert_eq!(
			Declared.len(),
			crate::Substitute::Contract::Registry::Registry::Fn().len()
		);

		let Declared_Knowledge =
			Knowledge::<super::SubstitutionSchema>::From(
				Declared,
				"1",
				"All",
				"Rest.Substitute.Contract.Registry",
				"Declared",
			);
		assert_eq!(
			Declared_Knowledge.Len(),
			crate::Substitute::Contract::Registry::Registry::Fn().len()
		);
		assert!(Declared_Knowledge.Validate().is_ok());

		let Realised = super::Realised_Instances();

		assert_eq!(Realised.len(), 4);

		let Realised_Knowledge =
			Knowledge::<super::SubstitutionSchema>::From(
				Realised,
				"1",
				"All",
				"Rest.Substitute.Contract.Registry.Realised",
				"Realised",
			);
		assert!(Realised_Knowledge.Validate().is_ok());
		let Declared_Rows = Declared_Knowledge.Project();

		for Row in crate::Substitute::Contract::Registry::Realised::Fn() {
			assert!(
				Declared_Rows.iter().any(|Each| Each.Identity == Row.Identity),
				"realised contract `{}` must also be declared",
				Row.Identity
			);
		}
	}

	#[test]
	fn Substitution_Schema_Refuses_Invalid_Contracts() {
		let Base = crate::Substitute::Contract::Service::TelemetryService::Fn();

		assert!(super::SubstitutionSchema::Validate(&Base).is_ok());

		let mut NoIdentity = Base.clone();

		NoIdentity.Identity.clear();

		assert!(super::SubstitutionSchema::Validate(&NoIdentity).is_err());

		let mut AbsoluteModule = Base.clone();

		AbsoluteModule.OriginalModule = String::from("/vs/platform/x.js");

		assert!(super::SubstitutionSchema::Validate(&AbsoluteModule).is_err());

		let mut BackslashModule = Base.clone();

		BackslashModule.ProviderModule = String::from("vs\\\\platform\\\\x.js");

		assert!(super::SubstitutionSchema::Validate(&BackslashModule).is_err());

		let mut EmptyExport = Base.clone();

		EmptyExport.Exports[0].Replacement.clear();

		assert!(super::SubstitutionSchema::Validate(&EmptyExport).is_err());

		let mut NoService = Base;

		NoService.Service = "";

		assert!(super::SubstitutionSchema::Validate(&NoService).is_err());
	}
}
