/// A BMP character counts as two UTF-8 bytes and one UTF-16 unit.
#[test]
pub fn Fn() {
	// "é" is two UTF-8 bytes and one UTF-16 unit.
	assert_eq!(
		Coordinate::Utf16ToByte::Fn("éx", Coordinate::Utf16Offset::Struct(1)),
		Some(Coordinate::SourceByteOffset::Struct(2))
	);

	assert_eq!(
		Coordinate::ByteToUtf16::Fn(
			"éx",
			Coordinate::SourceByteOffset::Struct(2)
		),
		Some(Coordinate::Utf16Offset::Struct(1))
	);
}

use LibraryRest::Coordinate;
