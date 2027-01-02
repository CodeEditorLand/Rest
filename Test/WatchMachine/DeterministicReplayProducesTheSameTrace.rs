//! # Test::WatchMachine::DeterministicReplayProducesTheSameTrace: watch machine test: deterministic replay produces the expected state trace

#[test]
pub fn Fn() {
	let Script = [
		"Start", "Change", "Compile", "Compiled", "Realized", "Applied",
		"Change", "Compile", "Fail", "Retry", "Resume", "Change", "Ignore",
		"Stop",
	];

	let Expected = vec![
		"Idle",
		"Watching",
		"Classified",
		"Compiling",
		"Realizing",
		"Applying",
		"Watching",
		"Classified",
		"Compiling",
		"Failed",
		"Backoff",
		"Watching",
		"Classified",
		"Watching",
		"Idle",
	];

	let First = Replay(&Script);

	assert_eq!(First, Expected);

	assert_eq!(
		First,
		Replay(&Script),
		"the same events must yield the same trace"
	);

	assert_eq!(Machine::Rows::Fn(), Machine::Rows::Fn(), "Rows() is stable");
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::{Replay::Fn as Replay, Step::Fn as Step};
