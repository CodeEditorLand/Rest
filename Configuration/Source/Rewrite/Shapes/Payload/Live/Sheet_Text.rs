//! # Rewrite::Shapes::Payload::Live::Sheet_Text

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Sheet::Struct as Sheet;


/// The sheet text: live from `Live/Style/<Name>.css` when present, else the
/// embedded sheet.
pub(crate) fn Fn(Sheet:&Sheet, Live:Option<&Path>) -> String {
	if let Some(Dir) = Live {
		if let Ok(Text) = std::fs::read_to_string(
			Dir.join("Style").join(format!("{}.css", Sheet.Name)),
		) {
			return Text;
		}
	}

	Sheet.Text.to_string()
}
