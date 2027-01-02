//! # Rewrite::Shapes::Payload::Live::Asset_Text: the asset text: live from `Live/Style/<Name>.css` when present, else the embedded asset

/// The asset text: live from `Live/Style/<Name>.css` when present, else the
/// embedded asset.
pub(crate) fn Fn(Asset: &Asset, Live: Option<&Path>) -> String {
	if let Some(Dir) = Live {
		if let Ok(Text) = Hosted::Scan::File::Text(
			&Dir.join("Style").join(format!("{}.css", Asset.Name)),
		) {
			return Text.to_string();
		}
	}

	Asset.Text.to_string()
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Contract::Asset::ContractAssetRow as Asset,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
