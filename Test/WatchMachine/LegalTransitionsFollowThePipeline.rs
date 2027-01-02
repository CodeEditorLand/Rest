//! # Test::WatchMachine::LegalTransitionsFollowThePipeline: legal transitions follow the pipeline

#[test]
pub fn Fn() {
	Step("Idle", "Start", "Watching");

	Step("Watching", "Change", "Classified");

	Step("Classified", "Compile", "Compiling");

	Step("Compiling", "Compiled", "Realizing");

	Step("Realizing", "Realized", "Applying");

	Step("Applying", "Applied", "Watching");

	Step("Classified", "Ignore", "Watching");

	Step("Watching", "Stop", "Idle");
}

use std::path::Path;

use LibraryRest::CLI::Run::Build::Watch::Model::Machine;

use crate::Support::{Replay::Fn as Replay, Step::Fn as Step};
