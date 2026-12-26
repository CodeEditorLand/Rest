//! # Rewrite::Shapes::Webview::Patch::Service_Worker_Edits

/// The five literal rewrites of the service-worker patch, in upstream order.
///
/// Each anchor and replacement is a fenced `ts` asset under
/// `Webview/ServiceWorker/`; `Hosted::Markdown::Block::FenceBody::Fn` strips
/// the fence before matching or splicing.
pub(crate) const Const:&[(&str, &str, &str)] = &[
	(
		"disableServiceWorker default",

		include_str!("../../../Webview/ServiceWorker/DisableDefault.anchor.md"),

		include_str!(
			"../../../Webview/ServiceWorker/DisableDefault.replacement.md"
		),
	),

	(
		"parentOrigin hash throw",

		include_str!("../../../Webview/ServiceWorker/ParentOrigin.anchor.md"),

		include_str!(
			"../../../Webview/ServiceWorker/ParentOrigin.replacement.md"
		),
	),

	(
		"crypto.subtle check",

		include_str!("../../../Webview/ServiceWorker/CryptoSubtle.anchor.md"),

		include_str!(
			"../../../Webview/ServiceWorker/CryptoSubtle.replacement.md"
		),
	),

	(
		"DCL polling guard",

		include_str!("../../../Webview/ServiceWorker/DclPoll.anchor.md"),

		include_str!("../../../Webview/ServiceWorker/DclPoll.replacement.md"),
	),

	(
		"fake.html pathname gate",

		include_str!("../../../Webview/ServiceWorker/FakeHTMLGate.anchor.md"),

		include_str!(
			"../../../Webview/ServiceWorker/FakeHTMLGate.replacement.md"
		),
	),
];

use regex::Regex;
