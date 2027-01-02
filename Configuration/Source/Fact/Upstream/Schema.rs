//! # Fact::Upstream::Schema: Rest upstream fact families as Container rows
//!
//! ## Contract
//!
//! - Every Rest-owned upstream fact family is a `Common::Notice::Kind` subject
//!   whose `Body` is the existing `Store::Upstream` row type (or
//!   `Identity::Upstream` / `Compatibility::OverlayRow`); no parallel row type
//!   or table is declared here.
//! - `*_Containers(...)` wrap existing typed rows as
//!   `Common::Notice::Container<Subject>` rows with typed `RuleFields` /
//!   `OriginFields` slots through `Common::NoticeSupport`; callers validate
//!   each Container through its Kind hook.
//! - `Columns`/`Name`/`Validate` on each Kind describe the existing rows; no
//!   hand-maintained ALL table lives here.
//! - `MUST NOT` read files, author rows or duplicate a Store family; consumers
//!   pass the rows they already read from `Store::Upstream`/Rest owners.
//!
//! ## Limits
//!
//! - In-memory typed projection only; redb rows and generated projections stay
//!   with `Store::Upstream`/`Maintain` codegen.

/// The upstream identity schema (`Identity::Upstream` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpstreamIdentityKind;

impl Kind for UpstreamIdentityKind {
	type Body = super::Identity::Upstream;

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

	const Name: &'static str = "UpstreamIdentity";

	fn Columns() -> &'static [&'static str] {
		&["Root", "Version", "Commit", "Digest"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Root.trim().is_empty() {
			Err(String::from("upstream identity row needs a root"))
		} else {
			Ok(())
		}
	}
}

/// Wrap one resolved upstream identity as an `Container<UpstreamIdentityKind>`.
pub fn Identity_Containers(
	Identity: &super::Identity::Upstream,
) -> Vec<Container<UpstreamIdentityKind>> {
	let Anchor = if Identity.Version.trim().is_empty() {
		Identity.Digest.as_str()
	} else {
		Identity.Version.as_str()
	};

	vec![Wrap(
		format!("UpstreamIdentity@{Anchor}"),
		Identity.clone(),
		RuleFields::default(),
		Origin_Of_Upstream(
			"Rest.Fact.Upstream.Identity",
			&Identity.Version,
			&Identity.Digest,
		),
	)]
}

/// The old-version compatibility overlay schema (`Compatibility::OverlayRow`
/// rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompatibilityKind;

impl Kind for CompatibilityKind {
	type Body = super::Compatibility::OverlayRow;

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

	const Name: &'static str = "UpstreamCompatibility";

	fn Columns() -> &'static [&'static str] {
		&["Category", "Key", "Change", "OldKey", "NewKey", "Decision"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Change.Key.trim().is_empty() {
			Err(String::from("upstream compatibility row needs a member key"))
		} else {
			Ok(())
		}
	}
}

/// Wrap every compatibility overlay row as an `Container<CompatibilityKind>`.
pub fn Compatibility_Containers(
	Overlay: &super::Compatibility::Overlay,
) -> Vec<Container<CompatibilityKind>> {
	Overlay
		.Rows
		.iter()
		.map(|Row| {
			Wrap(
				super::Compatibility::Change_ID(&Row.Change),
				Row.clone(),
				RuleFields::default(),
				Origin_Of_Upstream(
					"Rest.Fact.Upstream.Compatibility",
					&Overlay.NewVersion,
					&Overlay.NewDigest,
				),
			)
		})
		.collect()
}

/// The reflected effect-claim schema (`Store::Upstream::EffectClaim::Type`
/// rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EffectClaimKind;

impl Kind for EffectClaimKind {
	type Body = Store::Upstream::EffectClaim::Type;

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

	const Name: &'static str = "EffectClaim";

	fn Columns() -> &'static [&'static str] {
		&["Domain", "Method", "Kind", "Known"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Domain.trim().is_empty() || Row.Method.trim().is_empty() {
			return Err(String::from(
				"effect claim row needs a domain and method",
			));
		}

		if !["Exact", "Prefix", "Suffix", "Gate"].contains(&Row.Kind.as_str()) {
			return Err(format!(
				"effect claim kind `{}` is not one of Exact/Prefix/Suffix/Gate",
				Row.Kind
			));
		}

		Ok(())
	}
}

/// Wrap reflected effect-claim rows as `Container<EffectClaimKind>`.
pub fn EffectClaim_Containers(
	Rows: &[Store::Upstream::EffectClaim::Type],
) -> Vec<Container<EffectClaimKind>> {
	Rows.iter()
		.map(|Row| {
			Wrap_Default(
				format!("EffectClaim/{}:{}", Row.Domain, Row.Method),
				Row.clone(),
			)
		})
		.collect()
}

/// The VS Code protocol-method schema
/// (`Store::Upstream::VSCodeProtocolMethod::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeProtocolKind;

impl Kind for VSCodeProtocolKind {
	type Body = Store::Upstream::VSCodeProtocolMethod::Type;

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

	const Name: &'static str = "VSCodeProtocolMethod";

	fn Columns() -> &'static [&'static str] {
		&[
			"Owner",
			"OwnerKind",
			"Method",
			"Channel",
			"Params",
			"ParamTypes",
			"Return",
			"Event",
			"Register",
		]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Method.trim().is_empty() {
			Err(String::from("protocol method row needs a method name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap VS Code protocol-method rows as `Container<VSCodeProtocolKind>`.
pub fn VSCodeProtocol_Containers(
	Rows: &[Store::Upstream::VSCodeProtocolMethod::Type],
) -> Vec<Container<VSCodeProtocolKind>> {
	Rows.iter()
		.map(|Row| {
			Wrap_Default(
				format!("VSCodeProtocolMethod/{}:{}", Row.Owner, Row.Method),
				Row.clone(),
			)
		})
		.collect()
}

/// The VS Code schema-type schema (`Store::Upstream::VSCodeSchemaType::Type`
/// rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeSchemaKind;

impl Kind for VSCodeSchemaKind {
	type Body = Store::Upstream::VSCodeSchemaType::Type;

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

	const Name: &'static str = "VSCodeSchemaType";

	fn Columns() -> &'static [&'static str] { &["Index", "Kind", "Name"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			Err(String::from("VS Code schema type row needs a name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap VS Code schema-type rows as `Container<VSCodeSchemaKind>`.
pub fn VSCodeSchema_Containers(
	Rows: &[Store::Upstream::VSCodeSchemaType::Type],
) -> Vec<Container<VSCodeSchemaKind>> {
	Rows.iter()
		.map(|Row| {
			Wrap_Default(format!("VSCodeSchemaType/{}", Row.Name), Row.clone())
		})
		.collect()
}

/// The declared VS Code API schema (`Store::Upstream::VSCodeAPI::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeAPIKind;

impl Kind for VSCodeAPIKind {
	type Body = Store::Upstream::VSCodeAPI::Type;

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

	const Name: &'static str = "VSCodeAPI";

	fn Columns() -> &'static [&'static str] {
		&[
			"ID",
			"Plane",
			"Mechanism",
			"Key",
			"Method",
			"Signature",
			"Owner",
			"Provider",
			"Source",
			"Status",
			"Derivation",
		]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.ID.trim().is_empty() {
			Err(String::from("VS Code API row needs an ID"))
		} else {
			Ok(())
		}
	}
}

/// Wrap declared VS Code API rows as `Container<VSCodeAPIKind>`.
pub fn VSCodeAPI_Containers(
	Rows: &[Store::Upstream::VSCodeAPI::Type],
) -> Vec<Container<VSCodeAPIKind>> {
	Rows.iter()
		.map(|Row| Wrap_Default(format!("VSCodeAPI/{}", Row.ID), Row.clone()))
		.collect()
}

/// The VS Code declaration-inventory schema (`Store::Upstream::VSCodeDTS::Type`
/// rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VSCodeDTSKind;

impl Kind for VSCodeDTSKind {
	type Body = Store::Upstream::VSCodeDTS::Type;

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

	const Name: &'static str = "VSCodeDTS";

	fn Columns() -> &'static [&'static str] {
		&["Key", "Namespaces", "Declarations", "Members"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Key.trim().is_empty() {
			Err(String::from("VS Code DTS row needs a key"))
		} else {
			Ok(())
		}
	}
}

/// Wrap VS Code DTS inventory rows as `Container<VSCodeDTSKind>`.
pub fn VSCodeDTS_Containers(
	Rows: &[Store::Upstream::VSCodeDTS::Type],
) -> Vec<Container<VSCodeDTSKind>> {
	Rows.iter()
		.map(|Row| Wrap_Default(format!("VSCodeDTS/{}", Row.Key), Row.clone()))
		.collect()
}

/// The mirrored upstream constant schema (`Store::Upstream::Constant::Type`
/// rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConstantKind;

impl Kind for ConstantKind {
	type Body = Store::Upstream::Constant::Type;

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

	const Name: &'static str = "UpstreamConstant";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Value", "Family", "Origin"]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			Err(String::from("upstream constant row needs a name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap mirrored upstream constant rows as `Container<ConstantKind>`.
pub fn Constant_Containers(
	Rows: &[Store::Upstream::Constant::Type],
) -> Vec<Container<ConstantKind>> {
	Rows.iter()
		.map(|Row| {
			Wrap_Default(format!("UpstreamConstant/{}", Row.Name), Row.clone())
		})
		.collect()
}

/// The lifecycle-phase schema (`Store::Upstream::LifecyclePhase::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LifecyclePhaseKind;

impl Kind for LifecyclePhaseKind {
	type Body = Store::Upstream::LifecyclePhase::Type;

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

	const Name: &'static str = "LifecyclePhase";

	fn Columns() -> &'static [&'static str] { &["Name", "Value", "Origin"] }

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			Err(String::from("lifecycle phase row needs a name"))
		} else {
			Ok(())
		}
	}
}

/// Wrap lifecycle-phase rows as `Container<LifecyclePhaseKind>`.
pub fn LifecyclePhase_Containers(
	Rows: &[Store::Upstream::LifecyclePhase::Type],
) -> Vec<Container<LifecyclePhaseKind>> {
	Rows.iter()
		.map(|Row| {
			Wrap_Default(format!("LifecyclePhase/{}", Row.Name), Row.clone())
		})
		.collect()
}

/// The fact-snapshot schema (`Store::Upstream::FactSnapshot::Type` rows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FactSnapshotKind;

impl Kind for FactSnapshotKind {
	type Body = Store::Upstream::FactSnapshot::Type;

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

	const Name: &'static str = "FactSnapshot";

	fn Columns() -> &'static [&'static str] {
		&[
			"Key",
			"Schema",
			"Generator",
			"Version",
			"UpstreamRoot",
			"UpstreamVersion",
			"UpstreamCommit",
			"UpstreamDigest",
			"Scanned",
			"Skipped",
		]
	}

	fn Validate(Row: &Self::Body) -> Result<(), String> {
		if Row.Key.trim().is_empty() {
			Err(String::from("fact snapshot row needs a key"))
		} else {
			Ok(())
		}
	}
}

/// Wrap fact-snapshot rows as `Container<FactSnapshotKind>`.
pub fn FactSnapshot_Containers(
	Rows: &[Store::Upstream::FactSnapshot::Type],
) -> Vec<Container<FactSnapshotKind>> {
	Rows.iter()
		.map(|Row| {
			Wrap_Default(format!("FactSnapshot/{}", Row.Key), Row.clone())
		})
		.collect()
}

#[cfg(test)]
mod Test {
	fn Sample_Identity_Rows()
	-> Vec<Common::Notice::Container<super::UpstreamIdentityKind>> {
		super::Identity_Containers(&super::super::Identity::Upstream {
			Root: String::from("Upstream"),
			Version: String::from("1.0.0"),
			Commit: String::new(),
			Digest: String::from("digest"),
		})
	}

	fn Sample_Compatibility_Rows()
	-> Vec<Common::Notice::Container<super::CompatibilityKind>> {
		use crate::Fact::Upstream::Compatibility::{
			Category,
			Change,
			ChangeRow,
			Decision,
			Overlay,
			OverlayRow,
		};

		let Overlay = Overlay {
			OldVersion: String::new(),

			NewVersion: String::from("1.0.0"),

			OldDigest: String::new(),

			NewDigest: String::new(),

			Rows: vec![OverlayRow {
				Change: ChangeRow {
					Category: Category::Service,

					Key: String::from("service"),

					Change: Change::Added,

					OldKey: String::new(),

					NewKey: String::from("service"),
				},

				Decision: Decision::Supported,
			}],
		};

		super::Compatibility_Containers(&Overlay)
	}

	fn Sample_EffectClaim_Rows()
	-> Vec<Common::Notice::Container<super::EffectClaimKind>> {
		super::EffectClaim_Containers(&[Store::Upstream::EffectClaim::Type {
			Domain: String::from("Domain"),
			Method: String::from("method"),
			Kind: String::from("Exact"),
			Known: false,
		}])
	}

	fn Sample_VSCodeProtocol_Rows()
	-> Vec<Common::Notice::Container<super::VSCodeProtocolKind>> {
		super::VSCodeProtocol_Containers(&[
			Store::Upstream::VSCodeProtocolMethod::Type {
				Owner: String::from("Shape"),
				OwnerKind: String::from("Shape"),
				Method: String::from("method"),
				Channel: String::new(),
				Params: Vec::new(),
				ParamTypes: Vec::new(),
				Return: String::new(),
				ReturnNames: Vec::new(),
				ReturnOptionalThenable: false,
				ReturnVoid: false,
				TypeParams: Vec::new(),
				Event: false,
				Register: false,
			},
		])
	}

	fn Sample_VSCodeSchema_Rows()
	-> Vec<Common::Notice::Container<super::VSCodeSchemaKind>> {
		super::VSCodeSchema_Containers(&[
			Store::Upstream::VSCodeSchemaType::Type {
				Index: 0,
				Kind: String::from("interfaces"),
				Name: String::from("TextDocument"),
			},
		])
	}

	fn Sample_VSCodeAPI_Rows()
	-> Vec<Common::Notice::Container<super::VSCodeAPIKind>> {
		super::VSCodeAPI_Containers(&[Store::Upstream::VSCodeAPI::Type {
			ID: String::from("API/x"),
			Plane: String::new(),
			Mechanism: String::new(),
			Key: String::from("x"),
			Method: String::new(),
			Signature: String::new(),
			Owner: String::new(),
			Provider: String::new(),
			Source: String::new(),
			Status: String::new(),
			Derivation: String::new(),
		}])
	}

	fn Sample_VSCodeDTS_Rows()
	-> Vec<Common::Notice::Container<super::VSCodeDTSKind>> {
		super::VSCodeDTS_Containers(&[Store::Upstream::VSCodeDTS::Type {
			Key: String::from("vscode-dts"),
			Namespaces: 0,
			Declarations: 0,
			Members: 0,
		}])
	}

	fn Sample_Constant_Rows()
	-> Vec<Common::Notice::Container<super::ConstantKind>> {
		super::Constant_Containers(&[Store::Upstream::Constant::Type {
			Name: String::from("Name"),
			Value: String::new(),
			Family: String::new(),
			Origin: String::new(),
		}])
	}

	fn Sample_LifecyclePhase_Rows()
	-> Vec<Common::Notice::Container<super::LifecyclePhaseKind>> {
		super::LifecyclePhase_Containers(&[
			Store::Upstream::LifecyclePhase::Type {
				Name: String::from("Starting"),
				Value: 0,
				Origin: String::from(
					"vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.Starting",
				),
			},
		])
	}

	fn Sample_FactSnapshot_Rows()
	-> Vec<Common::Notice::Container<super::FactSnapshotKind>> {
		super::FactSnapshot_Containers(&[Store::Upstream::FactSnapshot::Type {
			Key: String::from("Rest.Fact"),
			Schema: String::new(),
			Generator: String::new(),
			Version: String::new(),
			UpstreamRoot: String::new(),
			UpstreamVersion: String::new(),
			UpstreamCommit: String::new(),
			UpstreamDigest: String::new(),
			Scanned: 0,
			Skipped: 0,
			Tables: Default::default(),
			Inputs: Default::default(),
		}])
	}

	crate::Define_Rest_Law_Test!(
		Law_Upstream_Identity,
		Sample_Identity_Rows,
		super::UpstreamIdentityKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_Compatibility,
		Sample_Compatibility_Rows,
		super::CompatibilityKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_EffectClaim,
		Sample_EffectClaim_Rows,
		super::EffectClaimKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_VSCodeProtocol,
		Sample_VSCodeProtocol_Rows,
		super::VSCodeProtocolKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_VSCodeSchema,
		Sample_VSCodeSchema_Rows,
		super::VSCodeSchemaKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_VSCodeAPI,
		Sample_VSCodeAPI_Rows,
		super::VSCodeAPIKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_VSCodeDTS,
		Sample_VSCodeDTS_Rows,
		super::VSCodeDTSKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_Constant,
		Sample_Constant_Rows,
		super::ConstantKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_LifecyclePhase,
		Sample_LifecyclePhase_Rows,
		super::LifecyclePhaseKind
	);

	crate::Define_Rest_Law_Test!(
		Law_Upstream_FactSnapshot,
		Sample_FactSnapshot_Rows,
		super::FactSnapshotKind
	);
}

use Common::{
	Notice::{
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
	},
	NoticeSupport::{Origin_Of_Upstream, Wrap, Wrap_Default},
};
