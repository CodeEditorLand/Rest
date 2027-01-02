//! # Rewrite::Shapes::Payload::Apply::Apply: prepend every matching payload to a workbench entry module

/// Prepend every matching payload to a workbench entry module.
pub fn Fn(
	Module: &str,

	Text: &str,

	Skip: bool,

	SkipUI: bool,
) -> Option<Effect> {
	if Skip {
		return None;
	}

	let Normalised = Spatial::Path::Slash::Fn(Module);

	let Table = Entries();

	let Matching: Vec<&Entry> = Table
		.iter()
		.filter(|Entry| Targets(Entry, &Normalised))
		.filter(|Entry| !(Entry.UI && SkipUI))
		.collect();

	if Matching.is_empty() {
		return None;
	}

	let mut Prefix = Hosted::Text::Builder::TextBuilderRow::New();

	for Entry in &Matching {
		if Text.contains(Entry.Marker) {
			continue;
		}

		Prefix.Line("");

		Prefix.Line(&format!("/* {} */", Entry.Marker));

		Prefix.Line(Entry.Program.as_ref());
	}

	let Prefix = Prefix.Finish();

	match Prefix.is_empty() {
		true => Some(Effect::Satisfied),

		false => Some(Effect::Rewritten(format!("{Prefix}{Text}"))),
	}
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Contract::Entry::ContractEntryRow as Entry,
		Live::{Entries::Fn as Entries, Targets::Fn as Targets},
	},
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
