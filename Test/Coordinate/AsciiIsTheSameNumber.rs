/// ASCII offsets convert to the same number in both directions.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::Utf16ToByte::Fn("abc", Coordinate::Utf16Offset::Struct(2)),
		Some(Coordinate::SourceByteOffset::Struct(2))
	);

	assert_eq!(
		Coordinate::ByteToUtf16::Fn(
			"abc",
			Coordinate::SourceByteOffset::Struct(2)
		),
		Some(Coordinate::Utf16Offset::Struct(2))
	);
}

use LibraryRest::Coordinate;
