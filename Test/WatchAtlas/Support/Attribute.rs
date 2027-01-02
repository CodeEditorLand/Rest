//! # Test::WatchAtlas::Support::Attribute: one attribute value by key

/// One attribute value by key.
pub fn Fn(Node: &Node, Key: &str) -> String {
	Node.Body
		.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
}

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node::Struct as Node,
};
use LibraryRest::CLI::Run::Build::Watch::Model::{AtlasNodes, Machine};
