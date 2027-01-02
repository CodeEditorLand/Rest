//! # Test::Coordinate::ASCIIIsTheSameNumber: ASCII offsets convert to the same number in both directions

/// ASCII offsets convert to the same number in both directions.
#[test]
pub fn Fn() {
	assert_eq!(
		Coordinate::UTF16ToByte::Fn(
			"abc",
			Coordinate::UTF16Offset::CoordinateUTF16Offset(2)
		),
		Some(Coordinate::SourceByteOffset::CoordinateSourceByteOffset(2))
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"abc",
			Coordinate::SourceByteOffset::CoordinateSourceByteOffset(2)
		),
		Some(Coordinate::UTF16Offset::CoordinateUTF16Offset(2))
	);
}

use LibraryRest::Coordinate;
