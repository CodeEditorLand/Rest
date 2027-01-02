//! # Test::Coordinate::BmpCharacterIsTwoBytesAndOneUnit: a BMP character counts as two UTF-8 bytes and one UTF-16 unit

/// A BMP character counts as two UTF-8 bytes and one UTF-16 unit.
#[test]
pub fn Fn() {
	// "é" is two UTF-8 bytes and one UTF-16 unit.
	assert_eq!(
		Coordinate::UTF16ToByte::Fn(
			"éx",
			Coordinate::UTF16Offset::CoordinateUTF16Offset(1)
		),
		Some(Coordinate::SourceByteOffset::CoordinateSourceByteOffset(2))
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"éx",
			Coordinate::SourceByteOffset::CoordinateSourceByteOffset(2)
		),
		Some(Coordinate::UTF16Offset::CoordinateUTF16Offset(1))
	);
}

use LibraryRest::Coordinate;
