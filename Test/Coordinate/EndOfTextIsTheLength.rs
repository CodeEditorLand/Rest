//! # Test::Coordinate::EndOfTextIsTheLength: an offset equal to the end of the text converts to the text length

/// An offset equal to the end of the text converts to the text length.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::UTF16ToByte::Fn(
			"😀",
			Coordinate::UTF16Offset::CoordinateUTF16Offset(2)
		),
		Some(Coordinate::SourceByteOffset::CoordinateSourceByteOffset(4))
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"😀",
			Coordinate::SourceByteOffset::CoordinateSourceByteOffset(4)
		),
		Some(Coordinate::UTF16Offset::CoordinateUTF16Offset(2))
	);
}

use LibraryRest::Coordinate;
