//! # Test::WatchMachine::EveryRowIsGuardedAndStatesAreDerived: watch machine test: every row is guarded and names derived states

#[test]
pub fn Fn() {
	for Row in Machine::Rows::Fn() {
		assert!(!Row.Guard.is_empty(), "{} has no guard", Row.Key());

		assert!(
			Store::Lifecycle::Machine::Validate(Path::new(""), &Row).is_ok(),
			"{} fails validation",
			Row.Key()
		);

		assert_eq!(Row.Machine, Machine::Name::Const);

		assert!(
			Machine::States::Fn().contains(&Row.From)
				&& Machine::States::Fn().contains(&Row.To),
			"{} names a state outside States()",
			Row.Key()
		);
	}

	let Expected: Vec<String> = [
		"Applying",
		"Backoff",
		"Classified",
		"Compiling",
		"Failed",
		"Idle",
		"Realizing",
		"Watching",
	]
	.iter()
	.map(|Each| Each.to_string())
	.collect();

	assert_eq!(Machine::States::Fn(), Expected);
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::{Replay::Fn as Replay, Step::Fn as Step};
