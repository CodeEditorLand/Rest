//! # Rewrite::Shapes::Webview::ServiceWorker::Patch_Service_Worker: default `disableServiceWorker` and soften the handshake checks

/// Default `disableServiceWorker` and soften the handshake checks.
///
/// All-or-nothing: the first anchor that is absent refuses the whole patch, so
/// a partial rewrite is never returned. Each anchored splice is applied through
/// the shared validated `Syntactic::Text::Patch` engine.
pub(crate) fn Fn(Text: &str) -> Step {
	match Text.contains(Marker_Service_Worker) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let mut Current = Text.to_string();

	for Each in Prepared.iter() {
		let Name = Each.Name;

		let Anchor = Each.Anchor.as_str();

		let Replacement = Each.Replacement.as_str();

		match Find_Anchor(&Current, Anchor) {
			Some((Start, End)) => {
				let Edit = match Syntactic::Text::Patch::Edit::PatchEdit::New(
					&Current,
					Start,
					End,
					Replacement,
				) {
					Ok(Each) => Each,

					Err(Cause) => {
						return Step::Refused(format!(
							"webview service-worker patch: anchor '{}' \
							 refused: {Cause:?}",
							Name
						));
					},
				};

				match Syntactic::Text::Patch::Fn::Fn(&Current, &[Edit]) {
					Ok(Next) => {
						Current = Next;
					},

					Err(Cause) => {
						return Step::Refused(format!(
							"webview service-worker patch: anchor '{}' \
							 refused: {Cause:?}",
							Name
						));
					},
				}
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

/// One service-worker edit with its markdown fence already stripped.
struct Edit_Text {
	Name: &'static str,

	Anchor: String,

	Replacement: String,
}

/// Strip every anchor and replacement fence once per process instead of on
/// every webview rewrite.
static Prepared: LazyLock<Vec<Edit_Text>> = LazyLock::new(|| {
	Service_Worker_Edits
		.iter()
		.map(|&(Name, Anchor, Replacement)| {
			let Anchor = Hosted::Markdown::Block::FenceBody::Fn(Anchor);

			let Replacement =
				Hosted::Markdown::Block::FenceBody::Fn(Replacement);

			Edit_Text {
				Name,

				Anchor: Anchor.trim_end().to_string(),

				Replacement: Replacement.trim_end().to_string(),
			}
		})
		.collect()
});

use std::sync::LazyLock;

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Service_Worker::Const as Marker_Service_Worker,
	Patch::Service_Worker_Edits::Const as Service_Worker_Edits,
	ServiceWorker::{
		Find_Anchor::Fn as Find_Anchor,
		Step::ServiceWorkerStepEnum as Step,
	},
};
