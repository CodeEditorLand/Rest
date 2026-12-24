use LibraryRest::Coordinate;

/// A UTF-16 offset inside a surrogate pair converts to `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::Utf16ToByte::Fn("😀x", Coordinate::Utf16Offset::Struct(1)),
		None
	);
}
