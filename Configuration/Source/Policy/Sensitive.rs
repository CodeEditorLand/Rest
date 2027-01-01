//! # Policy::Sensitive: the operations that weaken a trust boundary

/// The operations that weaken a trust boundary.
pub fn Fn() -> Vec<&'static str> {

	vec![
		"StripWebviewIframeSandbox",

		"PatchWebviewIframeServiceWorker",

		"RewriteWebviewShellCSP",

		"InjectWebviewBlobURLRewrite",

		"ExposeWorkbenchAccessor",
	]
}
