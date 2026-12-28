/// One attribute value by key.
pub fn Fn(Node:&Node, Key:&str) -> String {

	Node.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
}

use std::collections::BTreeSet;

use Composite::Structure::Atlas::{
	Atlas::Struct as Atlas,
	Node::Struct as Node,
};

use LibraryRest::CLI::Run::Build::Watch::Model::{AtlasNodes, Machine};
