//! # Rewrite::Webview: the webview iframe shell transforms for WKWebView
//!
//! ## Contract
//!
//! - `Apply(Module: &str, Text: &str) -> Option<Effect>`: when `Module` (with
//!   `\` normalised to `/`) ends in the webview shell's `pre/index.html`,
//!   applies the service-worker patch, the sandbox strip, the blob-URL rewrite
//!   and the CSP rewrite in that order; when it ends in `webviewElement.js`,
//!   strips the outer iframe's sandbox call; returns `None` for any other
//!   module.
//! - `Effect`: `Rewritten(Text)` when at least one patch changed the text,
//!   `Satisfied` when every patch's marker was already present, and
//!   `Refused(Reason)` when a patch's anchor is absent (the reason names the
//!   patch).
//! - `MUST` treat each patch's marker as evidence that it already ran
//!   (mechanism: `Text.contains(Marker)` before matching its anchors).
//! - Refuses an absent anchor rather than returning the input unchanged, so a
//!   renamed upstream shell is reported instead of silently shipping an
//!   unpatched iframe (mechanism: `Step::Refused` with the patch name).
//!
//! ## Limits
//!
//! - Matches the shell's exact emitted anchors (literal text, or the same
//!   narrow regular expressions the old transforms used); a reformatted
//!   upstream file is refused, not guessed at.
//! - Replaces the first occurrence of each anchor only, as the old transforms
//!   did; a duplicated anchor is not reported as ambiguous.
//! - The service-worker patch requires all five upstream anchors; the retired
//!   transform applied whichever anchors happened to be present.
//! - Does not verify the module exists or write it to disk.
//!
//! Because: WKWebView blocks service-worker registration on custom schemes,
//! enforces a script hash the emitted shell cannot satisfy, refuses
//! custom-protocol main-resource loads from sandboxed iframes, and blocks
//! cross-scheme asset loads from the inner frame.

use regex::Regex;

/// What one webview transform did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
	/// The module with at least one patch applied.
	Rewritten(String),

	/// Every patch's marker was already present.
	Satisfied,

	/// A patch could not apply because its anchor is absent.
	Refused(String),
}

/// The service-worker patch's marker, shared by all five of its rewrites.
pub const Marker_Service_Worker:&str = "__LAND_DISABLE_WEBVIEW_SW__";

/// The sandbox strip's marker, shared by both files it patches.
pub const Marker_Sandbox:&str = "/* Land: sandbox attribute stripped";

/// The blob-URL rewrite's marker.
pub const Marker_Blob:&str = "<!-- __LAND_WEBVIEW_BLOB_URL_REWRITE__ -->";

/// The CSP rewrite's marker.
pub const Marker_Csp:&str = "<!-- __LAND_WEBVIEW_SHELL_CSP__ -->";

/// The inner webview shell that hosts extension HTML.
const Pre_Index_Suffix:&str =
	"vs/workbench/contrib/webview/browser/pre/index.html";

/// The outer workbench module that creates the iframe element.
const Element_Suffix:&str =
	"vs/workbench/contrib/webview/browser/webviewElement.js";

/// One step of a patch pipeline.
enum Step {
	/// The marker was already present; nothing changed.
	Skipped,

	/// The patch applied and produced new text.
	Applied(String),

	/// The patch could not apply; the string names the patch and anchor.
	Refused(String),
}

/// Apply every webview transform owned by `Module`, or `None` when unowned.
pub fn Apply(Module:&str, Text:&str) -> Option<Effect> {
	let Normal = Module.replace('\\', "/");

	match Normal.ends_with(Pre_Index_Suffix) {
		true => Some(Apply_Pre_Index(Text)),

		false => {
			match Normal.ends_with(Element_Suffix) {
				true => Some(Apply_Element(Text)),

				false => None,
			}
		},
	}
}

/// Apply the four shell patches in order.
fn Apply_Pre_Index(Text:&str) -> Effect {
	// A fully marked shell needs no anchor matching; the markers are the
	// evidence that every patch already ran.
	if Text.contains(Marker_Service_Worker)
		&& Text.contains(Marker_Sandbox)
		&& Text.contains(Marker_Blob)
		&& Text.contains(Marker_Csp)
	{
		return Effect::Satisfied;
	}

	let mut Current = Text.to_string();

	let mut Changed = false;

	match Patch_Service_Worker(&Current) {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Patch_Sandbox(&Current, Sandbox_Pre_Index_Pattern, "pre/index.html") {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Patch_Blob(&Current) {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Patch_Csp(&Current) {
		Step::Skipped => {},

		Step::Applied(Next) => {
			Current = Next;

			Changed = true;
		},

		Step::Refused(Reason) => {
			return Effect::Refused(Reason);
		},
	}

	match Changed {
		true => Effect::Rewritten(Current),

		false => Effect::Satisfied,
	}
}

/// Strip the outer iframe's sandbox call in `webviewElement.js`.
fn Apply_Element(Text:&str) -> Effect {
	match Patch_Sandbox(Text, Sandbox_Element_Pattern, "webviewElement.js") {
		Step::Skipped => Effect::Satisfied,

		Step::Applied(Next) => Effect::Rewritten(Next),

		Step::Refused(Reason) => Effect::Refused(Reason),
	}
}

/// The five literal rewrites of the service-worker patch, in upstream order.
const Service_Worker_Edits:&[(&str, &str, &str)] = &[
	(
		"disableServiceWorker default",
		"const disableServiceWorker = searchParams.has('disableServiceWorker');",
		"/* __LAND_DISABLE_WEBVIEW_SW__ */ const disableServiceWorker = true; void searchParams;",
	),
	(
		"parentOrigin hash throw",
		"throw new Error(`Expected '${parentOriginHash}' as hostname or subdomain!`);",
		"/* __LAND_DISABLE_WEBVIEW_SW__ hash-soft */ console.warn(`[Land] Webview parentOrigin hash mismatch (${hostname} vs ${parentOriginHash}); proceeding anyway under Tauri`); return start(parentOrigin);",
	),
	(
		"crypto.subtle check",
		"throw new Error(`'crypto.subtle' is not available so webviews will not work. This is likely because the editor is not running in a secure context (https://developer.mozilla.org/en-US/docs/Web/Security/Secure_Contexts).`);",
		"/* __LAND_DISABLE_WEBVIEW_SW__ crypto-soft */ console.warn(`[Land] crypto.subtle unavailable; skipping parentOrigin hash check`); return start(parentOrigin);",
	),
	(
		"DCL polling guard",
		"if (!options.allowScripts && isSafari) {",
		"/* __LAND_DISABLE_WEBVIEW_SW__ dcl-poll */ if (isSafari) {",
	),
	(
		"fake.html pathname gate",
		"if (contentDocument.location.pathname.endsWith('/fake.html') && contentDocument.readyState !== 'loading') {",
		"if (contentDocument.readyState !== 'loading') {",
	),
];

/// Default `disableServiceWorker` and soften the handshake checks.
fn Patch_Service_Worker(Text:&str) -> Step {
	match Text.contains(Marker_Service_Worker) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let mut Current = Text.to_string();

	for &(Name, Anchor, Replacement) in Service_Worker_Edits {
		match Current.find(Anchor) {
			Some(At) => {
				Current.replace_range(At..At + Anchor.len(), Replacement);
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

/// The sandbox strip's pre/index.html anchor, as in the retired transform.
const Sandbox_Pre_Index_Pattern:&str = r##"newFrame\.setAttribute\(\s*['"]sandbox['"]\s*,\s*Array\.from\(sandboxRules\)\.join\(\s*['"] ['"]\s*\)\s*\);"##;

/// The sandbox strip's webviewElement.js anchor, as in the retired transform.
const Sandbox_Element_Pattern:&str =
	r##"element\.sandbox\.add\([^)]*['\"]allow-scripts['\"][^)]*\);"##;

/// The comment that replaces the sandbox call.
const Sandbox_Replacement:&str = "/* Land: sandbox attribute stripped - WKWebView blocks custom-protocol main-resource loads from sandboxed iframes. */";

/// Replace the sandbox call with the explanatory comment.
fn Patch_Sandbox(Text:&str, Pattern:&str, Label:&str) -> Step {
	match Text.contains(Marker_Sandbox) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Compiled = match Regex::new(Pattern) {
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
			let mut Next =
				String::with_capacity(Text.len() + Sandbox_Replacement.len());

			Next.push_str(&Text[..Found.start()]);

			Next.push_str(Sandbox_Replacement);

			Next.push_str(&Text[Found.end()..]);

			Step::Applied(Next)
		},

		None => {
			Step::Refused(format!(
				"webview sandbox strip ({}): sandbox call anchor is absent",
				Label
			))
		},
	}
}

/// Inject the blob-URL rewrite script before the closing `</body>`.
fn Patch_Blob(Text:&str) -> Step {
	match Text.contains(Marker_Blob) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let At = match Text.rfind("</body>") {
		Some(Each) => Each,

		None => {
			return Step::Refused(
				"webview blob URL rewrite: closing </body> anchor is absent"
					.to_string(),
			);
		},
	};

	let mut Next = String::with_capacity(Text.len() + Blob_Script.len() + 2);

	Next.push_str(&Text[..At]);

	Next.push('\n');

	Next.push_str(Blob_Script);

	Next.push('\n');

	Next.push_str(&Text[At..]);

	Step::Applied(Next)
}

/// The CSP `<meta>` anchor, as in the retired transform.
const Csp_Pattern:&str = r##"<meta\s+http-equiv="Content-Security-Policy"\s+content="[^"]*"\s*/?\s*>"##;

/// The loosened CSP meta tag, carrying the marker.
const Csp_Replacement:&str = r##"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval' 'self' vscode-file: vscode-webview-resource: blob:; frame-src 'self' vscode-webview:; style-src 'unsafe-inline' 'self' vscode-file: vscode-webview-resource: blob:; img-src 'self' data: blob: https:; font-src 'self' data: blob:; connect-src 'self' vscode-file: vscode-webview-resource: https: blob: data:;"><!-- __LAND_WEBVIEW_SHELL_CSP__ -->"##;

/// Loosen the shell CSP so the inline bootstrap and blob assets run.
fn Patch_Csp(Text:&str) -> Step {
	match Text.contains(Marker_Csp) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Compiled = match Regex::new(Csp_Pattern) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Step::Refused(format!(
				"webview CSP rewrite: pattern did not compile: {}",
				Cause
			));
		},
	};

	match Compiled.find(Text) {
		Some(Found) => {
			let mut Next =
				String::with_capacity(Text.len() + Csp_Replacement.len());

			Next.push_str(&Text[..Found.start()]);

			Next.push_str(Csp_Replacement);

			Next.push_str(&Text[Found.end()..]);

			Step::Applied(Next)
		},

		None => {
			Step::Refused(
				"webview CSP rewrite: CSP meta anchor is absent".to_string(),
			)
		},
	}
}

/// The blob-URL rewrite script, ported verbatim from the retired transform.
const Blob_Script:&str = r##"<!-- __LAND_WEBVIEW_BLOB_URL_REWRITE__ -->
<script>
/* __LAND_WEBVIEW_BLOB_URL_REWRITE_SCRIPT__ */
(function installLandBlobUrlRewrite() {
	if (window.__LAND_BLOB_REWRITE_INSTALLED__) { return; }
	window.__LAND_BLOB_REWRITE_INSTALLED__ = true;

	/** @type {Map<string, string>} */
	var _cache = new Map();

	// Mountain registers only 'vscode-file://' as a custom scheme handler.
	// 'vscode-webview-resource://' is NOT registered - fetches to it fail
	// silently, so do not include it in the async blob-fetch path.
	// vscode-webview-resource:// URLs are instead handled by the sync
	// regex rewriting pass (see rewriteToLocalhost below).
	var VSCODE_SCHEMES = ['vscode-file://'];

	/**
	 * Returns true when the URL needs to be rewritten to a blob: URL.
	 * @param {string|null} url
	 * @returns {boolean}
	 */
	function needsRewrite(url) {
		if (!url) { return false; }
		for (var i = 0; i < VSCODE_SCHEMES.length; i++) {
			if (url.indexOf(VSCODE_SCHEMES[i]) === 0) { return true; }
		}
		return false;
	}

	/**
	 * Surface a blob-fetch failure. Mountain registers scheme handlers
	 * for every entry in VSCODE_SCHEMES, so a failure here means the
	 * outer shell's origin could not reach the handler (e.g. a CORS
	 * rejection) - never swallow it silently.
	 * @param {string} url
	 * @param {Object} detail
	 */
	function warnFetchFailure(url, detail) {
		if (typeof DEBUG_WV === 'function') {
			DEBUG_WV('BLOB_REWRITE_FETCH_FAIL', detail);
		} else if (typeof console !== 'undefined' && console.warn) {
			console.warn('[LandBlobUrlRewrite] fetch failed, falling back to original URL', url, detail);
		}
	}

	/**
	 * Fetch url from the outer shell's privileged context and return
	 * a stable blob: URL for it. Resolves to the original URL on
	 * fetch failure so the inner frame can still attempt the load
	 * (useful for diagnosing which assets are missing vs. blocked).
	 * @param {string} url
	 * @returns {Promise<string>}
	 */
	async function toBlobUrl(url) {
		if (_cache.has(url)) { return _cache.get(url); }
		try {
			var resp = await fetch(url, { credentials: 'include' });
			if (!resp.ok) {
				warnFetchFailure(url, { url: url, status: resp.status });
				return url;
			}
			var blob = await resp.blob();
			var blobUrl = URL.createObjectURL(blob);
			_cache.set(url, blobUrl);
			if (typeof DEBUG_WV === 'function') {
				DEBUG_WV('BLOB_REWRITE_OK', { url: url.slice(0, 120), blobUrl: blobUrl.slice(0, 60) });
			}
			return blobUrl;
		} catch (err) {
			warnFetchFailure(url, { url: url.slice(0, 120), err: String(err) });
			return url;
		}
	}

	/**
	 * Synchronously substitute every vscode-file:// /
	 * vscode-webview-resource:// src/href URL that already has a
	 * cached blob: URL into html. URLs without a cached blob are
	 * appended to pendingOut for the post-write patch pass.
	 * @param {string} html
	 * @param {string[]} pendingOut
	 * @returns {string}
	 */
	function rewriteCachedUrls(html, pendingOut) {
		var pattern = /(?:src|href)\s*=\s*("|')([^"']+)\1/g;
		var seen = {};
		var urls = [];
		var match;
		while ((match = pattern.exec(html)) !== null) {
			var url = match[2];
			if (needsRewrite(url) && !seen[url]) {
				seen[url] = true;
				urls.push(url);
			}
		}
		var out = html;
		for (var i = 0; i < urls.length; i++) {
			var cached = _cache.get(urls[i]);
			if (cached) {
				out = out.split(urls[i]).join(cached);
			} else {
				pendingOut.push(urls[i]);
			}
		}
		return out;
	}

	/**
	 * Patch every element in doc whose src/href still points at
	 * url to blobUrl. <link> reloads on a live href swap;
	 * <script> must be replaced with a clone for the blob to execute
	 * (a src swap on an already-parsed script never re-runs it).
	 * @param {Document} doc
	 * @param {string} url
	 * @param {string} blobUrl
	 */
	function applyBlobUrl(doc, url, blobUrl) {
		var links = doc.querySelectorAll('link[href]');
		for (var i = 0; i < links.length; i++) {
			if (links[i].getAttribute('href') === url) {
				links[i].setAttribute('href', blobUrl);
			}
		}
		var scripts = doc.querySelectorAll('script[src]');
		for (var j = 0; j < scripts.length; j++) {
			var el = scripts[j];
			if (el.getAttribute('src') !== url) { continue; }
			var clone = doc.createElement('script');
			for (var a = 0; a < el.attributes.length; a++) {
				clone.setAttribute(el.attributes[a].name, el.attributes[a].value);
			}
			clone.setAttribute('src', blobUrl);
			if (el.parentNode) { el.parentNode.replaceChild(clone, el); }
		}
	}

	/**
	 * Post-write patch pass: fetch every pending URL and patch the
	 * written document in place once its blob: URL resolves. Runs
	 * after the synchronous write so the write itself is never
	 * deferred and multi-write callers keep a single document-open.
	 * @param {Document} doc
	 * @param {string[]} pendingUrls
	 */
	function patchWrittenDocument(doc, pendingUrls) {
		for (var i = 0; i < pendingUrls.length; i++) {
			(function(url) {
				toBlobUrl(url).then(function(blobUrl) {
					if (blobUrl === url) { return; }
					applyBlobUrl(doc, url, blobUrl);
					if (typeof DEBUG_WV === 'function') {
						DEBUG_WV('BLOB_REWRITE_PATCHED', { url: url.slice(0, 120) });
					}
				});
			})(pendingUrls[i]);
		}
	}

	/**
	 * Synchronously rewrite every vscode-webview-resource:// URL in 'html'
	 * to its 'http://localhost:18992/' equivalent. Mountain does not
	 * register the 'vscode-webview-resource://' scheme, but it serves
	 * the same assets under 'http://localhost:18992/'. This pre-rewrite
	 * runs before 'document.write' is called so the inner iframe can
	 * load scripts/stylesheets from a resolvable origin.
	 * @param {string} html
	 * @returns {string}
	 */
	function rewriteToLocalhost(html) {

		var pattern = /vscode-webview-resource:\/\/[^"'\s)]+/g;
		return html.replace(pattern, function(match) {
			var path = match.replace('vscode-webview-resource://', '');
			return 'http://localhost:18992/' + path;
		});
	}

	/**
	 * Quick pre-check: returns true when 'html' contains any vscode-file://
	 * or vscode-webview-resource:// substring (so we don't waste time on
	 * clean HTML strings).
	 * @param {string} html
	 * @returns {boolean}
	 */
	function needsRewriteHtml(html) {
		for (var i = 0; i < VSCODE_SCHEMES.length; i++) {
			if (html.indexOf(VSCODE_SCHEMES[i]) !== -1) { return true; }
		}
		return false;
	}

	// -----------------------------------------------------------------------
	// Intercept contentDocument.write on the inner iframe.
	//
	// The outer shell calls onFrameLoaded(contentDocument) after the inner
	// frame's fake.html has loaded. Inside onFrameLoaded, it calls
	// contentDocument.write(newDocument) to inject the extension HTML.
	// document.write is a synchronous API: the wrapper calls the original
	// write before returning, otherwise multi-write callers get an empty
	// first write followed by a second document-open. Cached blob: URLs
	// are substituted into the string synchronously; uncached URLs are
	// fetched afterwards and patched into the written document. The
	// caller's own write/close sequence is untouched, so no synthetic
	// close() is issued.
	//
	// The wrapper sits on the prototype so it applies to every Document
	// instance created in this window context, including the inner
	// iframe's contentDocument.
	// -----------------------------------------------------------------------
	var _origWrite = Document.prototype.write;

	Document.prototype.write = function landBlobRewriteWrite() {
		var pending = [];
		var args = new Array(arguments.length);
		var rewrote = false;
		for (var i = 0; i < arguments.length; i++) {
			var chunk = arguments[i];
			if (typeof chunk === 'string') {
				// 1. Sync rewrite vscode-webview-resource:// → localhost.
				//    Must run FIRST - this scheme is not registered by
				//    Mountain and will fail on fetch/cache lookup.
				if (chunk.indexOf('vscode-webview-resource://') !== -1) {
					chunk = rewriteToLocalhost(chunk);
					rewrote = true;
				}
				// 2. Sync substitute cached blob: URLs for
				//    vscode-file:// assets (the async fetch path).
				if (chunk.indexOf('vscode-file://') !== -1) {
					chunk = rewriteCachedUrls(chunk, pending);
					rewrote = true;
				}
			}
			args[i] = chunk;
		}
		var result = _origWrite.apply(this, args);
		if (rewrote && typeof DEBUG_WV === 'function') {
			DEBUG_WV('INNER_WRITE_BLOB_SYNC', { pending: pending.length });
		}
		if (pending.length > 0) {
			patchWrittenDocument(this, pending);
		}
		return result;
	};

	if (typeof DEBUG_WV === 'function') {
		DEBUG_WV('BLOB_REWRITE_INSTALLED', { schemes: VSCODE_SCHEMES });
	}
})();
</script>"##;

#[cfg(test)]
mod Test {
	use super::*;

	const Pre_Index_Module:&str = "Target/Microsoft/VSCode/vs/workbench/contrib/webview/browser/pre/index.html";

	const Element_Module:&str = "Target/Microsoft/VSCode/vs/workbench/contrib/webview/browser/webviewElement.js";

	const Pre_Index:&str = r##"<!DOCTYPE html>
<html><head>
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self';">
</head><body>
<script>
const disableServiceWorker = searchParams.has('disableServiceWorker');
function signalReady(parentOrigin) {
	if (hostname === parentOriginHash || hostname.startsWith(parentOriginHash + '.')) { return start(parentOrigin); }
	throw new Error(`Expected '${parentOriginHash}' as hostname or subdomain!`);
}
if (typeof crypto.subtle === 'undefined') {
	throw new Error(`'crypto.subtle' is not available so webviews will not work. This is likely because the editor is not running in a secure context (https://developer.mozilla.org/en-US/docs/Web/Security/Secure_Contexts).`);
}
if (!options.allowScripts && isSafari) {
	setInterval(function() {
		if (contentDocument.location.pathname.endsWith('/fake.html') && contentDocument.readyState !== 'loading') {}
	}, 50);
}
newFrame.setAttribute('sandbox', Array.from(sandboxRules).join(' '));
</script>
</body></html>"##;

	const Element:&str = r##"function _createElement(element) {
	element.sandbox.add('allow-scripts', 'allow-same-origin', 'allow-forms', 'allow-pointer-lock', 'allow-downloads');
	return element;
}"##;

	#[test]
	fn Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied() {
		let First = match Apply(Pre_Index_Module, Pre_Index) {
			Some(Effect::Rewritten(Text)) => Text,

			Other => panic!("expected rewrite, got {:?}", Other),
		};

		assert!(First.contains(Marker_Service_Worker));

		assert!(
			First.contains(
				"const disableServiceWorker = true; void searchParams;"
			)
		);

		assert!(First.contains("hash-soft"));

		assert!(First.contains("crypto-soft"));

		assert!(First.contains(
			"/* __LAND_DISABLE_WEBVIEW_SW__ dcl-poll */ if (isSafari) {"
		));

		assert!(
			First.contains("if (contentDocument.readyState !== 'loading') {")
		);

		assert!(!First.contains("if (!options.allowScripts && isSafari) {"));

		assert!(!First.contains("pathname.endsWith('/fake.html')"));

		assert!(First.contains(Marker_Sandbox));

		assert!(!First.contains("newFrame.setAttribute('sandbox'"));

		assert!(First.contains(Marker_Blob));

		assert!(First.contains("__LAND_WEBVIEW_BLOB_URL_REWRITE_SCRIPT__"));

		assert!(First.contains(
			"Document.prototype.write = function landBlobRewriteWrite()"
		));

		assert!(First.contains("vscode-webview-resource:\\/\\/[^\"'\\s)]+"));

		assert!(First.contains(Marker_Csp));

		assert!(
			First.contains("'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'")
		);

		assert!(
			!First
				.contains("content=\"default-src 'none'; script-src 'self';\"")
		);

		// The script lands immediately before the closing body tag.
		let BlobAt = match First.find(Marker_Blob) {
			Some(Each) => Each,

			None => panic!("blob marker missing"),
		};

		let BodyAt = match First.rfind("</body>") {
			Some(Each) => Each,

			None => panic!("closing body missing"),
		};

		assert!(BlobAt < BodyAt);

		assert_eq!(Apply(Pre_Index_Module, &First), Some(Effect::Satisfied));
	}

	#[test]
	fn Backslash_Module_Path_Is_Normalised() {
		let Module = r"Target\Microsoft\VSCode\vs\workbench\contrib\webview\browser\pre\index.html";

		assert!(matches!(Apply(Module, Pre_Index), Some(Effect::Rewritten(_))));
	}

	#[test]
	fn Element_Strips_Sandbox_And_Second_Run_Is_Satisfied() {
		let First = match Apply(Element_Module, Element) {
			Some(Effect::Rewritten(Text)) => Text,

			Other => panic!("expected rewrite, got {:?}", Other),
		};

		assert!(First.contains(Marker_Sandbox));

		assert!(!First.contains("element.sandbox.add"));

		assert_eq!(Apply(Element_Module, &First), Some(Effect::Satisfied));
	}

	#[test]
	fn Unowned_Module_Returns_None() {
		assert_eq!(
			Apply("vs/workbench/contrib/other/file.js", Pre_Index),
			None
		);

		assert_eq!(
			Apply(
				"vs/workbench/contrib/webview/browser/pre/index.html.bak",
				Pre_Index
			),
			None
		);
	}

	#[test]
	fn Absent_Service_Worker_Anchor_Is_Refused() {
		let Broken = Pre_Index.replace(
			"const disableServiceWorker = searchParams.has('disableServiceWorker');",
			"",
		);

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("service-worker"));

				assert!(Reason.contains("disableServiceWorker"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}

	#[test]
	fn Absent_Sandbox_Anchor_Is_Refused() {
		let Broken = Pre_Index.replace(
			"newFrame.setAttribute('sandbox', Array.from(sandboxRules).join(' '));",
			"",
		);

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("sandbox"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}

	#[test]
	fn Absent_Blob_Anchor_Is_Refused() {
		let Broken = Pre_Index.replace("</body>", "");

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("blob URL rewrite"));

				assert!(Reason.contains("</body>"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}

	#[test]
	fn Absent_Csp_Anchor_Is_Refused() {
		let Broken = Pre_Index.replace(
			"<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'self';\">",

			"",
		);

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("CSP"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}

	#[test]
	fn Absent_Element_Sandbox_Anchor_Is_Refused() {
		let Broken = Element.replace(
			"element.sandbox.add('allow-scripts', 'allow-same-origin', 'allow-forms', 'allow-pointer-lock', 'allow-downloads');",

			"",
		);

		match Apply(Element_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("sandbox"));

				assert!(Reason.contains("webviewElement.js"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}
}
