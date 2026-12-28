/// A non-BMP character counts as four UTF-8 bytes and two UTF-16 units.
#[test]
pub fn Fn() {

	// "😀" is four UTF-8 bytes and two UTF-16 units.
	assert_eq!(
		Coordinate::UTF16ToByte::Fn("😀x", Coordinate::UTF16Offset::Struct(2)),

		Some(Coordinate::SourceByteOffset::Struct(4))
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"😀x",

			Coordinate::SourceByteOffset::Struct(4)
		),

		Some(Coordinate::UTF16Offset::Struct(2))
	);
}

use LibraryRest::Coordinate;
