//! # Rewrite::Shapes::Terminal::Tests::Body_Comes_From_The_Compiled_Program: the compiled program carries the method with its marker

/// The compiled program carries the method with its marker.
#[test]
fn Body_Comes_From_The_Compiled_Program() {
	let Body = Land_Body().expect("the compiled program carries the method");

	assert!(Body.starts_with(Signature));

	assert!(Body.contains(Marker));

	assert!(Body.contains("_localPtyService"));
}

use crate::Rewrite::Shapes::Terminal::{
	Land_Body::Fn as Land_Body,
	Marker::Const as Marker,
	Signature::Const as Signature,
};
