//! # Rewrite::Shapes::Payload::Live::Asset_Text

/// The asset text: live from `Live/Style/<Name>.css` when present, else the
/// embedded asset.
pub(crate) fn Fn(Asset:&Asset, Live:Option<&Path>) -> String {

	if let Some(Dir) = Live {
		if let Ok(Text) = std::fs::read_to_string(
			Dir.join("Style").join(format!("{}.css", Asset.Name)),
		) {
			return Text;
		}
	}

	Asset.Text.to_string()
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Contract::Asset::Struct as Asset,
	Program::Contract::Effect::Enum as Effect,
};
