//! # Rewrite::Shapes::Webview::ServiceWorker::Patch_Service_Worker

/// Default `disableServiceWorker` and soften the handshake checks.
///
/// All-or-nothing: the first anchor that is absent refuses the whole patch, so
/// a partial rewrite is never returned.
pub(crate) fn Fn(Text:&str) -> Step {
	match Text.contains(Marker_Service_Worker) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let mut Current = Text.to_string();

	for &(Name, Anchor, Replacement) in Service_Worker_Edits {
		let Anchor = Hosted::Markdown::Block::FenceBody::Fn(Anchor);

		let Anchor = Anchor.trim_end();

		let Replacement = Hosted::Markdown::Block::FenceBody::Fn(Replacement);

		let Replacement = Replacement.trim_end();

		match Find_Anchor(&Current, Anchor) {
			Some((Start, End)) => {
				Current.replace_range(Start..End, Replacement);
			},

			None => {
				return Step::Refused(format!(
					"webview service-worker patch: anchor '{}' is absent",
					Name
				));
			},
		}
	}

	Step::Applied(Current)
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Service_Worker::Const as Marker_Service_Worker,
	Patch::Service_Worker_Edits::Const as Service_Worker_Edits,
	ServiceWorker::{Find_Anchor::Fn as Find_Anchor, Step::Enum as Step},
};
