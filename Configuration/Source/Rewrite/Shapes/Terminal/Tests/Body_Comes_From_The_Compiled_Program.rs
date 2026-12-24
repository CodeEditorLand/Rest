//! # Rewrite::Shapes::Terminal::Tests::Body_Comes_From_The_Compiled_Program

use crate::Rewrite::Shapes::Terminal::Marker::Const as Marker;
use crate::Rewrite::Shapes::Terminal::Signature::Const as Signature;
use crate::Rewrite::Shapes::Terminal::Land_Body::Fn as Land_Body;


	/// The compiled program carries the method with its marker.
	#[test]
	fn Body_Comes_From_The_Compiled_Program() {
		let Body =
			Land_Body().expect("the compiled program carries the method");

		assert!(Body.starts_with(Signature));

		assert!(Body.contains(Marker));

		assert!(Body.contains("_localPtyService"));
	}
