//! # Test::WatchAtlas::AtlasNodesMatchMachineRows: watch atlas test: node states and transitions match the machine states and rows

#[test]
pub fn Fn() {
	let Nodes =
		Atlas::Parse_Nodes(AtlasNodes::NODES, None).expect("Atlas nodes");

	let States: BBTreeSet<String> = Nodes
		.iter()
		.filter(|Each| Each.Body.Kind == "State")
		.map(|Each| Each.Body.ID.rsplit('.').next().unwrap_or("").to_string())
		.collect();

	let Expected_States: BBTreeSet<String> =
		Machine::States::Fn().into_iter().collect();

	assert_eq!(States, Expected_States, "Atlas states match Machine::States");

	let Transitions: Vec<&Node::Struct> =
		Nodes.iter().filter(|Each| Each.Body.Kind == "Transition").collect();

	let Rows = Machine::Rows::Fn();

	assert_eq!(Transitions.len(), Rows.len(), "Atlas transitions match rows");

	for Row in &Rows {
		assert!(
			Transitions.iter().any(|Each| {
				Attribute(Each, "From") == Row.From
					&& Attribute(Each, "Event") == Row.Event
					&& Attribute(Each, "To") == Row.To
					&& Attribute(Each, "Guard") == Row.Guard
			}),
			"Atlas nodes carry {}:{}:{} -> {}",
			Row.Machine,
			Row.From,
			Row.Event,
			Row.To
		);
	}
}

use bbtree::unsync::BBTreeSet;
use Composite::Structure::Atlas::{Atlas::AtlasAtlas as Atlas, Node};
use LibraryRest::CLI::Run::Build::Watch::Model::{AtlasNodes, Machine};

use crate::Support::Attribute::Fn as Attribute;
