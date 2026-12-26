#[test]
pub fn Fn() {

	let Nodes =
		Atlas::Parse_Nodes(AtlasNodes::NODES, None).expect("Atlas nodes");

	let States:BTreeSet<String> = Nodes
		.iter()
		.filter(|Each| Each.Kind == "State")
		.map(|Each| Each.ID.rsplit('.').next().unwrap_or("").to_string())
		.collect();

	let Expected_States:BTreeSet<String> =
		Machine::States::Fn().into_iter().collect();

	assert_eq!(States, Expected_States, "Atlas states match Machine::States");

	let Transitions:Vec<&Node> =
		Nodes.iter().filter(|Each| Each.Kind == "Transition").collect();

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

use std::collections::BTreeSet;

use Composite::Structure::Atlas::{
	Atlas::Struct as Atlas,
	Node::Struct as Node,
};

use LibraryRest::CLI::Run::Build::Watch::Model::{AtlasNodes, Machine};

use crate::Support::Attribute::Fn as Attribute;
