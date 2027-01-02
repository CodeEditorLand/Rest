//! # Rewrite::Shapes::Webview::Patch::Service_Worker_Edits: the five anchored rewrites of the service-worker patch, in upstream order

/// The five anchored rewrites of the service-worker patch, in upstream order.
///
/// Each anchor and replacement is a fenced `ts` asset under
/// `Webview/ServiceWorker/`; `Hosted::Markdown::Block::FenceBody::Fn` strips
/// the fence before matching or splicing. The anchors record upstream Editor
/// 1.152.0 formatting; `Find_Anchor` normalises whitespace, quotes and
/// trailing commas so Prettier-wrapped equivalents match too.

macro_rules! define_service_worker_edits {
	($(($Label:literal, $Stem:literal)),* $(,)?) => {
		/// The ordered markdown asset inventory: (upstream label, asset stem).
		pub(crate) const ASSETS: &[(&'static str, &'static str)] = &[
			$(($Label, $Stem)),*
		];

		/// The five anchored rewrites: (label, anchor markdown, replacement markdown).
		pub(crate) const Const: &[(&'static str, &'static str, &'static str)] = &[
			$(
				(
					$Label,
					include_str!(concat!("../../../Webview/ServiceWorker/", $Stem, ".anchor.md")),
					include_str!(concat!("../../../Webview/ServiceWorker/", $Stem, ".replacement.md")),
				),
			)*
		];
	};
}

define_service_worker_edits! {
	("disableServiceWorker default", "DisableDefault"),
	("parentOrigin hash throw", "ParentOrigin"),
	("crypto.subtle check", "CryptoSubtle"),
	("DCL polling guard", "DclPoll"),
	("fake.html pathname gate", "FakeHTMLGate"),
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Asset_Inventory_And_Rows_Keep_Upstream_Order() {
		let Labels: Vec<&str> = super::ASSETS.iter().map(|Row| Row.0).collect();
		let Row_Labels: Vec<&str> = super::Const.iter().map(|Row| Row.0).collect();
		assert_eq!(Labels, Row_Labels, "asset inventory and anchored rows share the upstream order");
		assert!(!Labels.is_empty());
		let mut Seen = std::collections::BTreeSet::new();
		for (Label, Stem) in super::ASSETS {
			assert!(Seen.insert(*Stem), "asset stem {Stem} is listed once");
			assert!(!Label.is_empty() && !Stem.is_empty());
		}
		assert!(super::Const.iter().all(|Row| !Row.1.is_empty() && !Row.2.is_empty()));
	}
}

use regex::Regex;
