//! # Test::WatchMachine::ApplyingIsOnlyReachableAfterRealize: watch machine test: `Applying` is reachable only after `Realized`

#[test]
pub fn Fn() {
	for Row in Machine::Rows::Fn() {
		if Row.To == "Applying" {
			assert_eq!(
				(Row.From.as_str(), Row.Event.as_str()),
				("Realizing", "Realized"),
				"only Realizing --Realized--> may enter Applying"
			);
		}

		assert_ne!(
			(Row.From.as_str(), Row.To.as_str()),
			("Classified", "Applying"),
			"a classified change cannot skip compile and realize"
		);

		assert_ne!(
			(Row.From.as_str(), Row.To.as_str()),
			("Compiling", "Applying"),
			"a compiled change cannot skip realize"
		);
	}

	assert!(Machine::Advance::Fn("Classified", "Realize").is_err());

	assert!(Machine::Advance::Fn("Compiling", "Realize").is_err());
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::{Replay::Fn as Replay, Step::Fn as Step};
