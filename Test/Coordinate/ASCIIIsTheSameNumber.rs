/// ASCII offsets convert to the same number in both directions.
#[test]
pub fn Fn() {

	assert_eq!(
		Coordinate::UTF16ToByte::Fn("abc", Coordinate::UTF16Offset::Struct(2)),

		Some(Coordinate::SourceByteOffset::Struct(2))
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"abc",

			Coordinate::SourceByteOffset::Struct(2)
		),

		Some(Coordinate::UTF16Offset::Struct(2))
	);
}

use LibraryRest::Coordinate;
