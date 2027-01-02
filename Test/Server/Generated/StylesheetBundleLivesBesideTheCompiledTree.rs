//! # Test::Server::Generated::StylesheetBundleLivesBesideTheCompiledTree: the generated stylesheet bundle lives beside `out`, never inside it, and stays stable across repeated runs

use std::path::Path;

use crate::Support::Write::Fn as Write;

/// The generated workbench stylesheet bundle lives beside `out`, never inside
/// it, so the browser unit-test renderer's `**/*.css` preload sees only the
/// individual module stylesheets. A stale in-tree bundle is removed and the
/// bundle stays stable across repeated runs.
#[test]
pub fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Target:&'static str =
		Box::leak(Temp.path().to_string_lossy().into_owned().into_boxed_str());

	let Paths = LibraryRest::Layout::RestLayoutRow {
		Dependency:"",

		Extension:"",

		Out:"out",

		Source:"",

		Target,
	};

	let Out = Path::new(Target).join("out");

	let Legacy = Out.join("vs/code/browser/workbench/workbench.css");

	Write(&Out.join("vs/base/one.css"), ".one { color: red; }\n");

	Write(&Out.join("vs/base/two.css"), ".two { color: blue; }\n");

	Write(&Legacy, ".stale { color: black; }\n");


	assert_eq!(LibraryRest::Server::Stylesheet::Fn(&Paths).expect("stylesheet bundle"), 2, "only the two module stylesheets are bundled");

	assert!(
		!Legacy.exists(),
		"the legacy in-tree bundle is removed from out"
	);

	let Bundle = Path::new(Target).join("workbench.css");

	assert!(Bundle.is_file(), "the bundle lives beside out");

	let First = std::fs::read_to_string(&Bundle).expect("bundle text");

	assert!(First.contains(".one { color: red; }"), "{First}");

	assert!(First.contains(".two { color: blue; }"), "{First}");

	assert!(!First.contains(".stale"), "{First}");

	assert!(
		!Out.join("vs/code/browser/workbench/workbench.css").exists(),
		"no product stylesheet bundle is written under out"
	);


	assert_eq!(LibraryRest::Server::Stylesheet::Fn(&Paths).expect("stylesheet bundle again"), 2, "the bundle does not include itself on a rerun");

	assert_eq!(
		std::fs::read_to_string(&Bundle).expect("bundle text"),
		First,
		"the bundle bytes are stable across runs"
	);
}
