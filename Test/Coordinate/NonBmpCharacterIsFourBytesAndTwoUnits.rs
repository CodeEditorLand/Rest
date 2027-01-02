//! # Test::Coordinate::NonBmpCharacterIsFourBytesAndTwoUnits: a non-BMP character counts as four UTF-8 bytes and two UTF-16 units

/// A non-BMP character counts as four UTF-8 bytes and two UTF-16 units.
#[test]
pub fn Fn() {
	// "😀" is four UTF-8 bytes and two UTF-16 units.
	assert_eq!(
		Coordinate::UTF16ToByte::Fn(
			"😀x",
			Coordinate::UTF16Offset::CoordinateUTF16Offset(2)
		),
		Some(Coordinate::SourceByteOffset::CoordinateSourceByteOffset(4))
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"😀x",
			Coordinate::SourceByteOffset::CoordinateSourceByteOffset(4)
		),
		Some(Coordinate::UTF16Offset::CoordinateUTF16Offset(2))
	);
}

use LibraryRest::Coordinate;
