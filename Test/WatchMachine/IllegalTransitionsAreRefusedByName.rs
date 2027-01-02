//! # Test::WatchMachine::IllegalTransitionsAreRefusedByName: watch machine test: undeclared transitions are refused by machine, state and event

#[test]
pub fn Fn() {
	for (From, Event) in [
		("Watching", "Apply"),
		("Watching", "Realize"),
		("Classified", "Realize"),
		("Classified", "Compiled"),
		("Compiling", "Applied"),
		("Idle", "Change"),
		("Backoff", "Change"),
		("Failed", "Resume"),
		("Applying", "Compile"),
	] {
		let Fault = Machine::Advance::Fn(From, Event)
			.expect_err("an undeclared transition is refused");

		assert!(
			Fault.contains(Machine::Name::Const)
				&& Fault.contains(From)
				&& Fault.contains(Event),
			"the refusal names machine, state and event: {Fault}"
		);
	}
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::{Replay::Fn as Replay, Step::Fn as Step};
