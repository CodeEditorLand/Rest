//! # Test::WatchMachine::Support::Replay: replay a scripted event sequence from `Idle`, returning every state seen

/// Replay a scripted event sequence from `Idle`, returning every state seen.
pub fn Fn(Events: &[&str]) -> Vec<String> {
	let mut State = String::from("Idle");

	let mut Trace = vec![State.clone()];

	for Event in Events {
		State = Machine::Advance::Fn(&State, Event).unwrap_or_else(|Fault| {
			panic!("{State} --{Event}--> refused: {Fault}")
		});

		Trace.push(State.clone());
	}

	Trace
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::Step::Fn as Step;
