//! # Rewrite::Contract::Live_Compiled: read one compiled rewrite program from the live payload directory when a watch session set `RestPayloadDir`, else the compile-time embedded copy

/// Read one compiled rewrite program from the live payload directory when a
/// watch session set `RestPayloadDir`, else the compile-time embedded copy.
///
/// The watch writes a changed `.ts` under `Rewrite/` to
/// `<RestPayloadDir>/Program/<Module>/<Path>.js` (`Program/` stripped, so
/// `Program` module sources land at `<RestPayloadDir>/Program/<Path>.js`).
pub fn Fn(Module: &str, Path: &str, Embedded: &'static str) -> String {
	if let Some(Dir) = Payload::Live::Live_Dir::Fn() {
		let At = Dir.join("Program").join(match Module {
			"Program" => format!("{Path}.js"),

			_ => format!("{Module}/{Path}.js"),
		});

		if let Ok(Text) = Hosted::Scan::File::Text(&At) {
			return Text.to_string();
		}
	}

	Embedded.to_string()
}

use crate::Rewrite::Shapes::Payload;
