/// `Worker::Fn` prepends the module bootstrap and the worker-source marker.
#[test]
pub fn Fn() {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Source = Directory.path().join("thing.worker.ts");

	let Output = Directory.path().join("out/thing.js");

	std::fs::write(&Source, "self.onmessage = () => {};\n").expect("write");

	Worker::Fn(&Source, &Output, &Worker::Kind::Enum::Module).expect("wrap");

	let Text = std::fs::read_to_string(&Output).expect("output");

	assert!(Text.contains("Module worker bootstrap"));

	assert!(Text.contains("// Worker source"));

	let Expected = Source.to_string_lossy().replace('\\', "/");

	assert!(
		Text.contains(Expected.as_str()),
		"the bootstrap imports the source with `/` separators: {Text}"
	);
}

use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;
