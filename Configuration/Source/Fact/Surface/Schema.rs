//! # Fact::Surface::Schema: Rest Surface collector rows as Schema + Instance<S: Schema> and SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - `SurfaceInventorySchema: Common::Surface::Schema::Schema` has `Row =
//!   Store::Inventory::Surface::Type` (the existing Rest Surface collector row:
//!   VSCodeAPI, IPCRendererUse, ChannelCall, Contribution, TauriCommand); no
//!   parallel collector table or row type is declared here.
//! - `Surface_Instances(Rows)` wraps collector rows as
//!   `Common::Surface::Schema::Instance<SurfaceInventorySchema>` with policy and
//!   provenance derived from the row's Provider/Status/Source fields.
//! - `Surface_Descriptors(Rows)` projects the same rows directly to
//!   `Common::Surface::Descriptor::Struct` (SurfaceDescriptor) rows with owner,
//!   codec, policy, guard, scope, capability, tier, provenance, tests,
//!   implementation (Stock for Upstream, Native for Native, Bridge otherwise),
//!   state Described and verification Static derived from the row fields; the
//!   rows validate through `Common::Surface::Validate::Rows` and conform through
//!   `Common::Surface::Closure::Conform::Rows`.
//!
//! ## Limits
//!
//! - In-memory typed projection of rows the Rest Fact/Surface owners already
//!   collected; Store::Upstream persistence and Maintain codegen remain with
//!   their owners.

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

/// Schema for Rest Surface inventory rows (one row per collected surface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SurfaceInventorySchema;

impl Kind for SurfaceInventorySchema {
	type Row = Store::Inventory::Surface::Type;

	const Kind:NodeKind::Enum = NodeKind::Enum::Operation;
}

impl SurfaceSchema for SurfaceInventorySchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestSurfaceInventory";

	fn Columns() -> &'static [&'static str] {
		&["ID", "Plane", "Mechanism", "Key", "Method", "Signature", "Owner", "Provider", "Source", "Status", "Derivation"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.ID.trim().is_empty() {
			Err(String::from("surface inventory row needs an id"))
		} else {
			Ok(())
		}
	}
}

fn Policy_Of(Row:&Store::Inventory::Surface::Type) -> Policy::Struct {
	Policy::Struct {
		Reply:String::from("Reply"),
		Effect:String::from("None"),
		Guard:String::from("OwnerGate"),
		Scope:String::from("Session"),
		Capability:String::from("SurfaceInventory"),
		Tier:String::from("Mountain"),
	}
}

fn Provenance_Of(Row:&Store::Inventory::Surface::Type) -> Provenance::Struct {
	Provenance::Struct {
		Generator:format!("Rest.Fact.Surface@{}", Row.Derivation),
		Upstream_Version:String::new(),
		Upstream_Digest:String::new(),
		Certificate:String::from("Rest.Fact.Surface.Schema"),
	}
}

/// Wraps Rest Surface collector rows as `Instance<SurfaceInventorySchema>`.
pub fn Surface_Instances(
	Rows:&[Store::Inventory::Surface::Type],
) -> Vec<Instance<SurfaceInventorySchema>> {
	Rows.iter()
		.map(|Row| {
			Instance::With_Policy(
				Row.ID.clone(),
				Row.clone(),
				Policy_Of(Row),
				Provenance_Of(Row),
			)
		})
		.collect()
}

/// Projects Rest Surface collector rows directly to SurfaceDescriptor rows.
pub fn Surface_Descriptors(
	Rows:&[Store::Inventory::Surface::Type],
) -> Vec<Common::Surface::Descriptor::Struct> {
	let mut Out = Vec::new();

	for Row in Rows {
		let Member = match Row.Method.trim().is_empty() {
			true => Row.Key.clone(),
			false => format!("{}.{}", Row.Key, Row.Method),
		};

		let ID = Common::Surface::Validate::Key(
			Common::Surface::Kind::Enum::HostBoundaryIPC,
			&Row.Mechanism,
			&Member,
		);

		Out.push(Common::Surface::Descriptor::Struct {
			ID,
			Kind:Common::Surface::Kind::Enum::HostBoundaryIPC,
			Pattern:Common::Surface::Pattern::Enum::RequestResponse,
			Shape:Row.Mechanism.clone(),
			Member,
			TypeSignature:match Row.Signature.trim().is_empty() {
				true => format!("{}({})", Row.Key, Row.Plane),
				false => Row.Signature.clone(),
			},
			Direction:"ClientToHost".to_string(),
			Request:Row.Plane.clone(),
			Response:"Result".to_string(),
			Event:String::new(),
			Stream:String::new(),
			Handle:String::new(),
			Key:Row.ID.clone(),
			Codec:"Hosted::Boundary".to_string(),
			Owner:Row.Owner.clone(),
			ReplyPolicy:"Reply".to_string(),
			EffectPolicy:"None".to_string(),
			Guard:"OwnerGate".to_string(),
			SessionScope:"Session".to_string(),
			Capability:"SurfaceInventory".to_string(),
			Tier:"Mountain".to_string(),
			Provenance:format!("Rest.Fact.Surface@{}", Row.Derivation),
			Certificate:"Rest.Fact.Surface.Schema".to_string(),
			Tests:"Element/Rest/Test/Fact/Surface".to_string(),
			Family:"SurfaceInventory".to_string(),
			Source:Row.Source.clone(),
			State:Common::Surface::State::Lifecycle::Enum::Described,
			Implementation:match Row.Provider.as_str() {
				"Upstream" => Common::Surface::State::Implementation::Enum::Stock,
				"Native" => Common::Surface::State::Implementation::Enum::Native,
				_ => Common::Surface::State::Implementation::Enum::Bridge,
			},
			Verification:Common::Surface::State::Verification::Enum::Static,
			Weight:1,
		});
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{Surface_Descriptors, Surface_Instances};

	fn Row(ID:&str) -> Store::Inventory::Surface::Type {
		Store::Inventory::Surface::Type {
			ID:ID.to_string(),
			Plane:"RendererMain".to_string(),
			Mechanism:"registerChannel".to_string(),
			Key:"localPty:createProcess".to_string(),
			Method:"createProcess".to_string(),
			Signature:"localPty:createProcess(options) -> id".to_string(),
			Owner:"Mountain".to_string(),
			Provider:"Native".to_string(),
			Source:"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/LocalPTY/LocalPTYCreateProcess.rs".to_string(),
			Status:"Derived".to_string(),
			Derivation:"Fact.Surface.ChannelCall".to_string(),
		}
	}

	#[test]
	fn Surface_Collector_Rows_Project_To_Valid_Instances_And_Descriptors() {
		let Rows = vec![Row("RendererMain/registerChannel/localPty:createProcess/createProcess")];

		let Instances = Surface_Instances(&Rows);

		assert_eq!(Instances.len(), 1);

		assert!(Common::Surface::Schema::Contract::Validate(&Instances[0]).is_ok());

		let Descriptors = Surface_Descriptors(&Rows);

		assert_eq!(Descriptors.len(), 1);

		assert!(Common::Surface::Validate::Rows(&Descriptors).is_ok());

		assert!(Common::Surface::Closure::Conform::Rows(&Descriptors).is_ok());
	}

	#[test]
	fn NegativeControl_Empty_Surface_Row_Id_Is_Refused() {
		let Rows = vec![Row("")];

		let Instances = Surface_Instances(&Rows);

		assert!(Common::Surface::Schema::Contract::Validate(&Instances[0]).is_err());
	}
}