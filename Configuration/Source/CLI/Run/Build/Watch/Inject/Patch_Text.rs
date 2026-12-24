//! # CLI::Run::Build::Watch::Inject::Patch_Text: patch one HTML text
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Port:u16) -> String`: replaces the marked block or inserts
//!   one before `</body>` (appends when there is no body).
//!
//! ## Limits
//!
//! - A malformed or missing marker pair falls back to the insertion form.

/// Patch one HTML text: replace the marked block or insert one before
/// `</body>` (append when there is no body).
pub fn Fn(Text:&str, Port:u16) -> String {
	let Block = Block::Fn(Port);

	match (
		Text.find(Marker_Begin::Const),
		Text.find(Marker_End::Const),
	) {
		(Some(Begin), Some(End)) if End > Begin => {
			format!(
				"{}{}{}",
				&Text[..Begin],
				Block,
				&Text[End + Marker_End::Const.len()..]
			)
		},

		_ => {
			match Text.rfind("</body>") {
				Some(At) => format!("{}{}{}", &Text[..At], Block, &Text[At..]),

				None => format!("{Text}{Block}"),
			}
		},
	}
}

use super::Block;
use super::Contract::Marker_Begin;
use super::Contract::Marker_End;
