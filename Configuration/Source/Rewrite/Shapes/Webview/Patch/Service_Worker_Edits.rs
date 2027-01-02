//! # Rewrite::Shapes::Webview::Patch::Service_Worker_Edits: the five anchored rewrites of the service-worker patch, in upstream order

/// The five anchored rewrites of the service-worker patch, in upstream order.
///
/// Each anchor and replacement is a fenced `ts` asset under
/// `Webview/ServiceWorker/`; `Hosted::Markdown::Block::FenceBody::Fn` strips
/// the fence before matching or splicing. The anchors record upstream Editor
/// 1.152.0 formatting; `Find_Anchor` normalises whitespace, quotes and
/// trailing commas so Prettier-wrapped equivalents match too.
pub(crate) const Const: &[(&str, &str, &str)] = &[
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
