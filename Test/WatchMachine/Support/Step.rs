//! # Test::WatchMachine::Support::Step: advance once and expect the declared next state

/// Advance once and expect the declared next state.
pub fn Fn(From: &str, Event: &str, To: &str) {
	let Next = Machine::Advance::Fn(From, Event)
		.unwrap_or_else(|Fault| panic!("{From} --{Event}--> refused: {Fault}"));

	assert_eq!(Next, To, "{From} --{Event}--> must land on {To}, not {Next}");
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::Replay::Fn as Replay;
