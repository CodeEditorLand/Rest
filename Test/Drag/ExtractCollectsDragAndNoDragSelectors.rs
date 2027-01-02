//! # Test::Drag::ExtractCollectsDragAndNoDragSelectors: `Extract` collects the drag and no-drag selectors from the CSS tree

/// `Extract` collects the drag and no-drag selectors from the CSS tree.
#[test]
pub fn Fn() {
	let Dir = tempfile::tempdir().expect("the temp directory is created");

	std::fs::write(Dir.path().join("Titlebar.css"), CSS)
		.expect("the fixture is written");

	std::fs::write(Dir.path().join("Plain.css"), ".plain { color: blue; }\n")
		.expect("the second fixture is written");

	let Selectors = Drag::Extract::Fn(Dir.path());

	assert_eq!(
		Selectors.Drag,
		vec![".titlebar-drag-region".to_string(), ".nested-drag".to_string()]
	);

	assert_eq!(Selectors.NoDrag, vec![".menubar-menu-button".to_string()]);
}

use LibraryRest::Rewrite::Shapes::Drag;

use crate::Support::CSS::Const as CSS;
