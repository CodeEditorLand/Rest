use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;
use crate::Support::Missing::Fn as Missing;

/// A source-map comment whose map exists is kept.
#[test]
pub fn Fn() {
	assert_eq!(
		Strip::SourceMap::Fn("code();\n//# sourceMappingURL=main.js.map\n", true),
		None
	);
}
