/// A module with no source-map comment is `None`.
#[test]
pub fn Fn() {
	assert_eq!(Strip::SourceMap::Fn("code();\n", false), None);
}

use LibraryRest::Strip;

use crate::Support::Found::Fn as Found;
use crate::Support::Missing::Fn as Missing;
