//! # Test::Compile::Worker::WorkerWrapPrependsABootstrap: `Worker::Fn` prepends the module bootstrap and the worker-source marker

/// `Worker::Fn` prepends the module bootstrap and the worker-source marker.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("thing.worker.ts");

	let Output = Directory.path().join("out/thing.js");

	std::fs::write(&Source, "self.onmessage = () => {};\n").expect("write");

	Worker::Fn(&Source, &Output, &Worker::Kind::WorkerKindEnum::Module)
		.expect("wrap");

	let Text = std::fs::read_to_string(&Output).expect("output");

	assert!(Text.contains("Module worker bootstrap"));

	assert!(Text.contains("// Worker source"));

	assert!(
		Text.contains(Source.to_string_lossy().replace('\\', "/").as_str()),
		"the bootstrap imports the source with `/` separators: {Text}"
	);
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
