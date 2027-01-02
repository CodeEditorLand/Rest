//! # Test::Patch::Fn::UnrelatedBytesArePreserved: CRLF line endings and neighbouring lines survive an edit

/// CRLF line endings and neighbouring lines survive an edit.
#[test]
pub fn Fn() {
	assert_eq!(
		Patch::Fn::Fn(
			&"// keep\r\nconst A = 1;\r\nconst B = 2;\r\n",
			&[Replace(33, 34, "2", "3")],
		),
		Ok("// keep\r\nconst A = 1;\r\nconst B = 3;\r\n".to_string())
	);
}

use Syntactic::Text::Patch;

use crate::Support::Replace::Fn as Replace;
