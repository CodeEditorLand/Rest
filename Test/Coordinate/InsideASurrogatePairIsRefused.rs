//! # Test::Coordinate::InsideASurrogatePairIsRefused: a UTF-16 offset inside a surrogate pair converts to `None`

/// A UTF-16 offset inside a surrogate pair converts to `None`.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::UTF16ToByte::Fn(
			"😀x",
			Coordinate::UTF16Offset::CoordinateUTF16Offset(1)
		),
		None
	);
}

use LibraryRest::Coordinate;
