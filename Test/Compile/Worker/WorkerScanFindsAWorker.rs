//! # Test::Compile::Worker::WorkerScanFindsAWorker: `Worker::Detect::Fn` finds a `*.worker.ts` file and derives its name and default kind

/// `Worker::Detect::Fn` finds a `*.worker.ts` file and derives its name and
/// default kind.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	std::fs::write(
		Directory.path().join("thing.worker.ts"),
		"self.onmessage = () => {};\n",
	)
	.expect("write");

	let Config = Configuration::Stage::Worker::StageWorker::Fn();

	let Found = Worker::Detect::Fn(Directory.path(), &Config);

	assert_eq!(Found.len(), 1);

	assert_eq!(Found[0].Name, "thing");

	assert_eq!(Found[0].Kind, Worker::Kind::WorkerKindEnum::Module);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
