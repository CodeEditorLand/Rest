//! # Rewrite::Shapes::Webview::Apply::Patch_Sandbox

/// Replace the sandbox call with the explanatory comment.
pub(crate) fn Fn(Text:&str, Pattern:&str, Label:&str) -> Step {

	match Text.contains(Marker_Sandbox) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Comment = Sandbox_Comment();

	let Compiled = match Compiled_For(Pattern) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Step::Refused(format!(
				"webview sandbox strip ({}): pattern did not compile: {}",

				Label, Cause
			));
		},
	};

	match Compiled.find(Text) {
		Some(Found) => {
			let Edit = match Syntactic::Text::Patch::Edit::Struct::New(
				Text,

				Found.start(),

				Found.end(),

				Comment,
			) {
				Ok(Each) => Each,

				Err(Cause) => {
					return Step::Refused(format!(
						"webview sandbox strip ({}): patch refused: {Cause:?}",

						Label
					));
				},
			};

			match Syntactic::Text::Patch::Fn::Fn(Text, &[Edit]) {
				Ok(Next) => Step::Applied(Next),

				Err(Cause) => {
					Step::Refused(format!(
						"webview sandbox strip ({}): patch refused: {Cause:?}",

						Label
					))
				},
			}
		},

		None => {
			Step::Refused(format!(
				"webview sandbox strip ({}): sandbox call anchor is absent",

				Label
			))
		},
	}
}

/// Compile one sandbox pattern once per distinct pattern text.
fn Compiled_For(Pattern:&str) -> Result<Regex, String> {

	static CACHE:LazyLock<Mutex<HashMap<String, Result<Regex, String>>>> =
		LazyLock::new(|| Mutex::new(HashMap::new()));

	let mut Cache =
		CACHE.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some(Entry) = Cache.get(Pattern) {
		return Entry.clone();
	}

	let Entry = Regex::new(Pattern).map_err(|Cause| Cause.to_string());

	Cache.insert(Pattern.to_string(), Entry.clone());

	Entry
}

use std::{
	collections::HashMap,
	sync::{LazyLock, Mutex},
};

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Sandbox::Const as Marker_Sandbox,
	Patch::Sandbox_Replacement::Comment as Sandbox_Comment,
	ServiceWorker::Step::Enum as Step,
};
