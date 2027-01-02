//! # Test::WatchMachine::FailureEntersBackoffAndResumesWatching: watch machine test: failures enter backoff and resume watching

#[test]
pub fn Fn() {
	for From in ["Compiling", "Realizing", "Applying"] {
		Step(From, "Fail", "Failed");
	}

	Step("Failed", "Retry", "Backoff");

	Step("Backoff", "Resume", "Watching");
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::{Replay::Fn as Replay, Step::Fn as Step};
