/// A dangling source-map comment is removed with its line.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::SourceMap::Fn("code();\n//# sourceMappingURL=main.js.map\n", false),
		Some("code();\n".to_string())
	);
}

use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;
use crate::Support::Missing::Fn as Missing;
