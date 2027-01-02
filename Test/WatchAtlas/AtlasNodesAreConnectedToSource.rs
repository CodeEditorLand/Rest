//! # Test::WatchAtlas::AtlasNodesAreConnectedToSource: watch atlas test: node parents and attributes point at their source files

#[test]
pub fn Fn() {
	let Nodes =
		Atlas::Parse_Nodes(AtlasNodes::NODES, None).expect("Atlas nodes");

	let Root = Nodes
		.iter()
		.find(|Each| Each.Body.ID == "Rest.Watch")
		.expect("Atlas root");

	assert_eq!(
		Root.Body.Parent.as_deref(),
		Some(
			"Land/Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/Machine.rs"
		)
	);

	assert_eq!(
		Attribute(Root, "nodes"),
		"Land/Element/Rest/Configuration/Source/CLI/Run/Build/Watch/Model/AtlasNodes.rs"
	);
}

use Composite::Structure::Atlas::{Atlas::AtlasAtlas as Atlas, Node};
use LibraryRest::CLI::Run::Build::Watch::Model::{AtlasNodes, Machine};

use crate::Support::Attribute::Fn as Attribute;
