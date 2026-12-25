/// An offset equal to the end of the text converts to the text length.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::Utf16ToByte::Fn("😀", Coordinate::Utf16Offset::Struct(2)),
		Some(Coordinate::SourceByteOffset::Struct(4))
	);

	assert_eq!(
		Coordinate::ByteToUtf16::Fn(
			"😀",
			Coordinate::SourceByteOffset::Struct(4)
		),
		Some(Coordinate::Utf16Offset::Struct(2))
	);
}

use LibraryRest::Coordinate;
