/// An offset past the end of the text converts to `None` in both directions.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::Utf16ToByte::Fn("abc", Coordinate::Utf16Offset::Struct(4)),
		None
	);

	assert_eq!(
		Coordinate::ByteToUtf16::Fn(
			"abc",
			Coordinate::SourceByteOffset::Struct(4)
		),
		None
	);
}

use LibraryRest::Coordinate;
