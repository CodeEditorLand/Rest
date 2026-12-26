/// A relative `url(...)` in an inlined stylesheet is rebased to the application
/// root.
#[test]
pub fn Fn() {

	let Outcome = Strip::CSSInline::Fn(
		"import './codicon/codicon.css';\n",

		"vs/base/browser/ui/codicons/codiconStyles.js",

		&(|_:&str| {
			Some("@font-face { src: url(\"./codicon.ttf\"); }".to_string())
		}),
	)
	.expect("the module parses")
	.expect("the import is present");

	assert!(Outcome.contains(
		"/Static/Application/vs/base/browser/ui/codicons/codicon/codicon.ttf"
	));
}

use LibraryRest::Strip;
