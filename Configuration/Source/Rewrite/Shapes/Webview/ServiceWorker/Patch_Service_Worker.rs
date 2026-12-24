//! # Rewrite::Shapes::Webview::ServiceWorker::Patch_Service_Worker

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Contract::Marker_Service_Worker::Const as Marker_Service_Worker;
use crate::Rewrite::Shapes::Webview::Patch::Service_Worker_Edits::Const as Service_Worker_Edits;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Step::Enum as Step;
use crate::Rewrite::Shapes::Webview::ServiceWorker::Find_Anchor::Fn as Find_Anchor;


/// Default `disableServiceWorker` and soften the handshake checks.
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
