//! # Fact::Upstream::Schema: Rest upstream fact families as Schema + Instance<S: Schema>
//!
//! ## Contract
//!
//! - Every Rest-owned upstream fact family is a `Common::Surface::Schema::Schema`
//!   implementation whose `Row` is the existing `Store::Upstream` row type (or
//!   `Identity::Upstream` / `Compatibility::OverlayRow`); no parallel row type
//!   or table is declared here.
//! - `*_Instances(...)` wrap existing typed rows as
//!   `Common::Surface::Schema::Instance<S>` (the single generic primitive) with
//!   `Policy`/`Provenance` rows and the schema's closed `NodeKind`; callers
//!   collect them in `Catalog<S>` and validate/measure through the shared
//!   `Contract`/`Catalog` owners.
//! - `Schema::Columns`/`Name`/`Validate` describe the existing rows; `All()`
//!   stays the default empty (dynamic rows come from the typed owners, never a
//!   hand-maintained ALL table here).
//! - `MUST NOT` read files, author rows or duplicate a Store family; consumers
//!   pass the rows they already read from `Store::Upstream`/Rest owners.
//!
//! ## Limits
//!
//! - In-memory schema/instance projection only; redb rows and generated
//!   projections stay with `Store::Upstream`/`Maintain` codegen.

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

fn Provenance_Of(Generator:&str, Version:&str, Digest:&str) -> Provenance::Struct {
	Provenance::Struct {
		Generator:Generator.to_string(),

		Upstream_Version:Version.to_string(),

		Upstream_Digest:Digest.to_string(),

		Certificate:String::new(),
	}
}

/// The upstream identity schema (`Identity::Upstream` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpstreamIdentitySchema;

impl Kind for UpstreamIdentitySchema {
	type Row = super::Identity::Upstream;

	const Kind:NodeKind::Enum = NodeKind::Enum::Version;
}

impl SurfaceSchema for UpstreamIdentitySchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "UpstreamIdentity";

	fn Columns() -> &'static [&'static str] {
		&["Root", "Version", "Commit", "Digest"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Root.trim().is_empty() {
			Err(String::from("upstream identity row needs a root"))
		} else {
			Ok(())
		}
	}
}

/// Wrap one resolved upstream identity as an `Instance<UpstreamIdentitySchema>`.
pub fn Identity_Instances(
	Identity:&super::Identity::Upstream,
) -> Vec<Instance<UpstreamIdentitySchema>> {
	let Anchor = if Identity.Version.trim().is_empty() {
		Identity.Digest.as_str()
	} else {
		Identity.Version.as_str()
	};

	vec![Instance::With_Policy(
		format!("UpstreamIdentity@{Anchor}"),
		Identity.clone(),
		Policy::Struct::default(),
		Provenance_Of("Rest.Fact.Upstream.Identity", &Identity.Version, &Identity.Digest),
	)]
}

/// The old-version compatibility overlay schema (`Compatibility::OverlayRow` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompatibilitySchema;

impl Kind for CompatibilitySchema {
	type Row = super::Compatibility::OverlayRow;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for CompatibilitySchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "UpstreamCompatibility";

	fn Columns() -> &'static [&'static str] {
		&["Category", "Key", "Change", "OldKey", "NewKey", "Decision"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Change.Key.trim().is_empty() {
			Err(String::from("upstream compatibility row needs a member key"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every compatibility overlay row as an `Instance<CompatibilitySchema>`.
pub fn Compatibility_Instances(
	Overlay:&super::Compatibility::Overlay,
) -> Vec<Instance<CompatibilitySchema>> {
	Overlay
		.Rows
		.iter()
		.map(|Row| {
			Instance::With_Policy(
				super::Compatibility::Change_ID(&Row.Change),
				Row.clone(),
				Policy::Struct::default(),
				Provenance_Of(
					"Rest.Fact.Upstream.Compatibility",
					&Overlay.NewVersion,
					&Overlay.NewDigest,
				),
			)
		})
		.collect()
}

/// The reflected effect-claim schema (`Store::Upstream::EffectClaim::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EffectClaimSchema;

impl Kind for EffectClaimSchema {
	type Row = Store::Upstream::EffectClaim::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Effect;
}

impl SurfaceSchema for EffectClaimSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "EffectClaim";

	fn Columns() -> &'static [&'static str] {
		&["Domain", "Method", "Kind", "Known"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Domain.trim().is_empty() || Row.Method.trim().is_empty() {
			return Err(String::from("effect claim row needs a domain and method"));
		}

		if !["Exact", "Prefix", "Suffix", "Gate"].contains(&Row.Kind.as_str()) {
			return Err(format!("effect claim kind `{}` is not one of Exact/Prefix/Suffix/Gate", Row.Kind));
		}

		Ok(())
	}
}

/// Wrap reflected effect-claim rows as `Instance<EffectClaimSchema>`.
pub fn EffectClaim_Instances(
	Rows:&[Store::Upstream::EffectClaim::Type],
) -> Vec<Instance<EffectClaimSchema>> {
	Rows.iter()
		.map(|Row| {
			Instance::New(
				format!("EffectClaim/{}:{}", Row.Domain, Row.Method),
				Row.clone(),
			)
		})
		.collect()
}

/// The VS Code protocol-method schema (`Store::Upstream::VSCodeProtocolMethod::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeProtocolSchema;

impl Kind for VSCodeProtocolSchema {
	type Row = Store::Upstream::VSCodeProtocolMethod::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Operation;
}

impl SurfaceSchema for VSCodeProtocolSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "VSCodeProtocolMethod";

	fn Columns() -> &'static [&'static str] {
		&[
			"Owner", "OwnerKind", "Method", "Channel", "Params", "ParamTypes",
			"Return", "Event", "Register",
		]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Method.trim().is_empty() {
			Err(String::from("protocol method row needs a method name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap VS Code protocol-method rows as `Instance<VSCodeProtocolSchema>`.
pub fn VSCodeProtocol_Instances(
	Rows:&[Store::Upstream::VSCodeProtocolMethod::Type],
) -> Vec<Instance<VSCodeProtocolSchema>> {
	Rows.iter()
		.map(|Row| {
			Instance::New(
				format!("VSCodeProtocolMethod/{}:{}", Row.Owner, Row.Method),
				Row.clone(),
			)
		})
		.collect()
}

/// The VS Code schema-type schema (`Store::Upstream::VSCodeSchemaType::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeSchemaSchema;

impl Kind for VSCodeSchemaSchema {
	type Row = Store::Upstream::VSCodeSchemaType::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Type;
}

impl SurfaceSchema for VSCodeSchemaSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "VSCodeSchemaType";

	fn Columns() -> &'static [&'static str] { &["Index", "Kind", "Name"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			Err(String::from("VS Code schema type row needs a name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap VS Code schema-type rows as `Instance<VSCodeSchemaSchema>`.
pub fn VSCodeSchema_Instances(
	Rows:&[Store::Upstream::VSCodeSchemaType::Type],
) -> Vec<Instance<VSCodeSchemaSchema>> {
	Rows.iter()
		.map(|Row| {
			Instance::New(format!("VSCodeSchemaType/{}", Row.Name), Row.clone())
		})
		.collect()
}

/// The declared VS Code API schema (`Store::Upstream::VSCodeAPI::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeAPISchema;

impl Kind for VSCodeAPISchema {
	type Row = Store::Upstream::VSCodeAPI::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Type;
}

impl SurfaceSchema for VSCodeAPISchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "VSCodeAPI";

	fn Columns() -> &'static [&'static str] {
		&[
			"ID", "Plane", "Mechanism", "Key", "Method", "Signature", "Owner",
			"Provider", "Source", "Status", "Derivation",
		]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.ID.trim().is_empty() {
			Err(String::from("VS Code API row needs an ID"))
		} else {
			Ok(())
		}
	}
}

/// Wrap declared VS Code API rows as `Instance<VSCodeAPISchema>`.
pub fn VSCodeAPI_Instances(
	Rows:&[Store::Upstream::VSCodeAPI::Type],
) -> Vec<Instance<VSCodeAPISchema>> {
	Rows.iter()
		.map(|Row| Instance::New(format!("VSCodeAPI/{}", Row.ID), Row.clone()))
		.collect()
}

/// The VS Code declaration-inventory schema (`Store::Upstream::VSCodeDTS::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeDTSSchema;

impl Kind for VSCodeDTSSchema {
	type Row = Store::Upstream::VSCodeDTS::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Type;
}

impl SurfaceSchema for VSCodeDTSSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "VSCodeDTS";

	fn Columns() -> &'static [&'static str] {
		&["Key", "Namespaces", "Declarations", "Members"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Key.trim().is_empty() {
			Err(String::from("VS Code DTS row needs a key"))
		} else {
			Ok(())
		}
	}
}

/// Wrap VS Code DTS inventory rows as `Instance<VSCodeDTSSchema>`.
pub fn VSCodeDTS_Instances(
	Rows:&[Store::Upstream::VSCodeDTS::Type],
) -> Vec<Instance<VSCodeDTSSchema>> {
	Rows.iter()
		.map(|Row| Instance::New(format!("VSCodeDTS/{}", Row.Key), Row.clone()))
		.collect()
}

/// The mirrored upstream constant schema (`Store::Upstream::Constant::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConstantSchema;

impl Kind for ConstantSchema {
	type Row = Store::Upstream::Constant::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Value;
}

impl SurfaceSchema for ConstantSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "UpstreamConstant";

	fn Columns() -> &'static [&'static str] { &["Name", "Value", "Family", "Origin"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			Err(String::from("upstream constant row needs a name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap mirrored upstream constant rows as `Instance<ConstantSchema>`.
pub fn Constant_Instances(
	Rows:&[Store::Upstream::Constant::Type],
) -> Vec<Instance<ConstantSchema>> {
	Rows.iter()
		.map(|Row| Instance::New(format!("UpstreamConstant/{}", Row.Name), Row.clone()))
		.collect()
}

/// The lifecycle-phase schema (`Store::Upstream::LifecyclePhase::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LifecyclePhaseSchema;

impl Kind for LifecyclePhaseSchema {
	type Row = Store::Upstream::LifecyclePhase::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::State;
}

impl SurfaceSchema for LifecyclePhaseSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "LifecyclePhase";

	fn Columns() -> &'static [&'static str] { &["Name", "Value", "Origin"] }

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			Err(String::from("lifecycle phase row needs a name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap lifecycle-phase rows as `Instance<LifecyclePhaseSchema>`.
pub fn LifecyclePhase_Instances(
	Rows:&[Store::Upstream::LifecyclePhase::Type],
) -> Vec<Instance<LifecyclePhaseSchema>> {
	Rows.iter()
		.map(|Row| Instance::New(format!("LifecyclePhase/{}", Row.Name), Row.clone()))
		.collect()
}

/// The fact-snapshot schema (`Store::Upstream::FactSnapshot::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FactSnapshotSchema;

impl Kind for FactSnapshotSchema {
	type Row = Store::Upstream::FactSnapshot::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Provenance;
}

impl SurfaceSchema for FactSnapshotSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "FactSnapshot";

	fn Columns() -> &'static [&'static str] {
		&[
			"Key", "Schema", "Generator", "Version", "UpstreamRoot",
			"UpstreamVersion", "UpstreamCommit", "UpstreamDigest", "Scanned",
			"Skipped",
		]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Key.trim().is_empty() {
			Err(String::from("fact snapshot row needs a key"))
		} else {
			Ok(())
		}
	}
}

/// Wrap fact-snapshot rows as `Instance<FactSnapshotSchema>`.
pub fn FactSnapshot_Instances(
	Rows:&[Store::Upstream::FactSnapshot::Type],
) -> Vec<Instance<FactSnapshotSchema>> {
	Rows.iter()
		.map(|Row| Instance::New(format!("FactSnapshot/{}", Row.Key), Row.clone()))
		.collect()
}
