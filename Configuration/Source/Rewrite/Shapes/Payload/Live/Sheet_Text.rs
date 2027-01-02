//! # Rewrite::Shapes::Payload::Live::Sheet_Text: the sheet text: live from `Live/Style/<Name>.css` when present, else the embedded sheet

/// The sheet text: live from `Live/Style/<Name>.css` when present, else the
/// embedded sheet.
pub(crate) fn Fn(Sheet: &Sheet, Live: Option<&Path>) -> String {
	if let Some(Dir) = Live {
		if let Ok(Text) = Hosted::Scan::File::Text(
			&Dir.join("Style").join(format!("{}.css", Sheet.Name)),
		) {
			return Text.to_string();
		}
	}

	Sheet.Text.to_string()
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Contract::Sheet::ContractSheet as Sheet,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
