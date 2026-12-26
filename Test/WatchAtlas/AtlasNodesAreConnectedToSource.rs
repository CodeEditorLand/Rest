#[test]
pub fn Fn() {

	let Nodes =
		Atlas::Parse_Nodes(AtlasNodes::NODES, None).expect("Atlas nodes");

	let Root =
		Nodes.iter().find(|Each| Each.ID == "Rest.Watch").expect("Atlas root");

	assert_eq!(
		Root.Parent.as_deref(),

		Some(
			"Land/Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/Machine.rs"
		)
	);

	assert_eq!(
		Attribute(Root, "nodes"),

		"Land/Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/AtlasNodes.rs"
	);
}

use std::collections::BTreeSet;

use Composite::Structure::Atlas::{
	Atlas::Struct as Atlas,
	Node::Struct as Node,
};

use LibraryRest::CLI::Run::Build::Watch::Model::{AtlasNodes, Machine};

use crate::Support::Attribute::Fn as Attribute;
