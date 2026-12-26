/// An offset past the end of the text converts to `None` in both directions.
#[test]
pub fn Fn() {

	assert_eq!(
		Coordinate::UTF16ToByte::Fn("abc", Coordinate::UTF16Offset::Struct(4)),

		None
	);

	assert_eq!(
		Coordinate::ByteToUTF16::Fn(
			"abc",

			Coordinate::SourceByteOffset::Struct(4)
		),

		None
	);
}

use LibraryRest::Coordinate;
