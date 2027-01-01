//! # Fact::Surface::Schema: Rest Surface collector row mapping to the canonical Surface inventory owner
//!
//! ## Contract
//!
//! - `Convert(Rows)` maps `Store::Inventory::Surface::Type` collector rows onto
//!   the one canonical `Common::Surface::Inventory::Row`; the projections
//!   (`Rows`, `Descriptors`, `Facet_Rows`, `Facet_Links`, `Graph`) are owned by
//!   `Common::Surface::Inventory` (no parallel projection, table or registry
//!   here).
//! - `Store::Inventory::Surface::Type` stays the Rest collector body; this
//!   module is only the Store-row-to-canonical-row boundary adapter.
//! - `MUST NOT` declare a second collector row, descriptor table, schema
//!   registry or parallel validation vocabulary.
//!
//! ## Limits
//!
//! - In-memory mapping only; Store::Upstream persistence and Maintain codegen
//!   remain with their owners.

/// Maps Rest Surface collector rows onto the canonical Surface inventory row.
pub fn Convert(
	Rows: &[Store::Inventory::Surface::Type],
) -> Vec<Common::Surface::Inventory::Row> {
	Rows.iter()
		.map(|Row| {
			Common::Surface::Inventory::Row {
				ID: Row.ID.clone(),
				Plane: Row.Plane.clone(),
				Mechanism: Row.Mechanism.clone(),
				Key: Row.Key.clone(),
				Method: Row.Method.clone(),
				Signature: Row.Signature.clone(),
				Owner: Row.Owner.clone(),
				Provider: Row.Provider.clone(),
				Source: Row.Source.clone(),
				Status: Row.Status.clone(),
				Derivation: Row.Derivation.clone(),
			}
		})
		.collect()
}

#[cfg(test)]
mod Test {
	use Common::{
		Notice::{
			ChannelKind,
			Container,
			ContainerRow,
			NoticeFacet,
			NoticeStatus,
			SurfaceKind,
		},
		Surface::Inventory::{self, InventoryKind},
	};

	use super::Convert;

	fn Row(ID: &str) -> Store::Inventory::Surface::Type {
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
	fn Surface_Collector_Rows_Project_To_Valid_Containers_And_Descriptors() {
		let Rows = Convert(&[Row(
			"RendererMain/registerChannel/localPty:createProcess/createProcess",
		)]);

		let (Containers, Fused_Descriptors) =
			Inventory::Rows_And_Descriptors(&Rows);

		assert_eq!(Containers.len(), 1);

		assert_eq!(Fused_Descriptors.len(), 1);

		assert!(!InventoryKind::Row_Is_Empty(&Containers));

		assert_eq!(InventoryKind::Row_Count(&Containers).As_U64(), 1);

		assert!(InventoryKind::Row_Is_Empty(&Inventory::Rows(&[])));

		assert!(Containers[0].Validate().is_ok());

		assert_eq!(Containers[0].Status, NoticeStatus::Enum::Described);

		assert_eq!(
			Containers[0].Channel.ChannelKind,
			ChannelKind::Enum::RequestResponse
		);

		assert!(
			Containers[0]
				.Facets
				.Get(NoticeFacet::Enum::Compatibility)
				.is_some()
		);

		assert!(Containers[0].Facets.Validate().is_ok());

		let Descriptors = Inventory::Descriptors(&Rows);

		assert_eq!(Descriptors.len(), 1);

		assert!(Descriptors[0].Validate().is_ok());

		assert_eq!(Descriptors[0].Status, NoticeStatus::Enum::Described);

		assert_eq!(Descriptors[0].Rule.Capability, "SurfaceInventory");

		assert_eq!(Descriptors[0].Channel.Direction, "ClientToHost");

		assert_eq!(Descriptors[0].Origin.Source, Rows[0].Source);

		let Facets = Inventory::Facet_Rows(&Rows);

		assert!(!Facets.is_empty());

		for Facet in &Facets {
			assert!(Facet.Validate().is_ok());

			assert_eq!(Facet.Body.Facet, NoticeFacet::Enum::Compatibility);
		}

		let Links = Inventory::Facet_Links(&Rows);

		assert!(!Links.is_empty());

		for Link in &Links {
			assert_eq!(
				Link.Body.Relation,
				Common::Notice::RelationKind::Enum::Contains
			);

			assert!(Link.Body.From.starts_with("HostBoundaryIPC:"));

			assert_eq!(
				Link.Body.To,
				format!("{}/Compatibility", Link.Body.From)
			);
		}

		let Graph = Inventory::Graph(&Rows);

		assert!(Graph.Validate().is_ok());

		assert!(Graph.Is_Acyclic());

		assert!(!Graph.Links.is_empty());

		assert!(Graph.Containers.len() > Graph.Links.len());
	}

	#[test]
	fn NegativeControl_Empty_Surface_Row_Id_Is_Refused() {
		let Rows = Convert(&[Row("")]);

		assert!(
			Rows[0].Validate().is_err(),
			"empty collector id must fail canonical row validation"
		);

		assert!(
			Inventory::Rows(&Rows)[0].Validate().is_err(),
			"empty collector id must fail container validation"
		);

		assert!(
			Inventory::Descriptors(&Rows)[0].Body.Key.is_empty(),
			"descriptor carries the collector identity in its Key slot"
		);
	}

	#[test]
	fn Surface_Descriptor_Container_Identity_Is_The_Canonical_Address() {
		let Rows = Convert(&[Row(
			"RendererMain/registerChannel/localPty:createProcess/createProcess",
		)]);

		let Descriptors = Inventory::Descriptors(&Rows);

		let Container = Container::<SurfaceKind>::From_Body(
			Descriptors[0].NoticeID.clone(),
			Descriptors[0].Body.clone(),
		);

		assert_eq!(Container.NoticeID, Descriptors[0].NoticeID);

		assert_eq!(
			Container.NoticeID,
			Common::Surface::Validate::Key(
				Common::Surface::Kind::Enum::HostBoundaryIPC,
				"registerChannel",
				"localPty:createProcess.createProcess"
			)
		);
	}
}
