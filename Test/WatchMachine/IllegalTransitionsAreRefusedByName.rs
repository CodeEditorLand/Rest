use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::Step::Fn as Step;
use crate::Support::Replay::Fn as Replay;

#[test]
pub fn Fn() {
	let Refused = [
		("Watching", "Apply"),
		("Watching", "Realize"),
		("Classified", "Realize"),
		("Classified", "Compiled"),
		("Compiling", "Applied"),
		("Idle", "Change"),
		("Backoff", "Change"),
		("Failed", "Resume"),
		("Applying", "Compile"),
	];

	for (From, Event) in Refused {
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
