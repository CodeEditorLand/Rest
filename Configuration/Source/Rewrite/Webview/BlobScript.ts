// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Webview/BlobScript.ts: the blob-URL rewrite script for `Rewrite::Webview`.
 *
 * @module Webview/BlobScript
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Webview/BlobScript.js`; `Webview.rs` includes that
 *   output and wraps it in its marker comment and `<script>` tags.
 * - `Rewrite::Webview::Apply` injects the script before the closing `</body>`
 *   of the webview shell's `pre/index.html`.
 * - Fetches `vscode-file://` assets into stable `blob:` URLs and rewrites
 *   cached URLs synchronously; also rewrites `vscode-webview-resource://`
 *   URLs and upstream `https://file+.vscode-resource.vscode-cdn.net/...`
 *   URLs (the shape stock `asWebviewUri` returns for local `file:` resources)
 *   to a scheme the host can resolve (`vscode-file://vscode-app/` when the
 *   Tauri runtime is present, else the page origin).
 * - Carries the `__LAND_WEBVIEW_BLOB_URL_REWRITE_SCRIPT__` marker comment.
 *
 * ## Limits
 *
 * - Fragment, not a module: runs as a classic `<script>` in the shell's
 *   privileged context and depends on its DOM globals, hence
 *   `// @ts-nocheck`.
 * - The outer `<!-- __LAND_WEBVIEW_BLOB_URL_REWRITE__ -->` marker and the
 *   `<script>` tags are HTML and stay in `Webview.rs`; only the script body
 *   lives here.
 */

/*! __LAND_WEBVIEW_BLOB_URL_REWRITE_SCRIPT__ */
(function installLandBlobURLRewrite() {
	if (window.__LAND_BLOB_REWRITE_INSTALLED__) {
		return;
	}

	window.__LAND_BLOB_REWRITE_INSTALLED__ = true;

	/** @type {Map<string, string>} */
	var _cache = new Map();

	// The async blob-fetch path handles vscode-file:// only. Old-style
	// vscode-webview-resource:// URLs are rewritten synchronously to a scheme
	// the host can resolve (see rewriteWebviewResourceURLs below): the Tauri
	// scheme handler serves vscode-file://vscode-app/<path>, and a plain
	// browser route uses the page origin.
	var VSCodeSchemes = ["vscode-file://"];

	/**
	 * Returns true when the URL needs to be rewritten to a blob: URL.
	 * @param {string|null} url
	 * @returns {boolean}
	 */
	function needsRewrite(url) {
		if (!url) {
			return false;
		}

		for (var i = 0; i < VSCodeSchemes.length; i++) {
			if (url.indexOf(VSCodeSchemes[i]) === 0) {
				return true;
			}
		}

		return false;
	}

	/**
	 * Surface a blob-fetch failure. Mountain registers scheme handlers
	 * for every entry in VSCodeSchemes, so a failure here means the
	 * outer shell's origin could not reach the handler (e.g. a CORS
	 * rejection) - never swallow it silently.
	 * @param {string} url
	 * @param {Object} detail
	 */
	function warnFetchFailure(url, detail) {
		if (typeof DEBUG_WV === "function") {
			DEBUG_WV("BLOB_REWRITE_FETCH_FAIL", detail);
		} else if (typeof console !== "undefined" && console.warn) {
			console.warn(
				"[LandBlobURLRewrite] fetch failed, falling back to original URL",

				url,

				detail,
			);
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
	async function toBlobURL(url) {
		if (_cache.has(url)) {
			return _cache.get(url);
		}

		try {
			var resp = await fetch(url, { credentials: "include" });

			if (!resp.ok) {
				warnFetchFailure(url, { status: resp.status, url: url });

				return url;
			}

			var blobURL = URL.createObjectURL(await resp.blob());

			_cache.set(url, blobURL);

			if (typeof DEBUG_WV === "function") {
				DEBUG_WV("BLOB_REWRITE_OK", {
					blobURL: blobURL.slice(0, 60),
					url: url.slice(0, 120),
				});
			}

			return blobURL;
		} catch (err) {
			warnFetchFailure(url, { err: String(err), url: url.slice(0, 120) });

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
	function rewriteCachedURLs(html, pendingOut) {
		var seen = {};

		var urls = [];

		var match;

		while (
			(match = /(?:src|href)\s*=\s*("|')([^"']+)\1/g.exec(html)) !== null
		) {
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
	 * url to blobURL. <link> reloads on a live href swap;
	 * <script> must be replaced with a clone for the blob to execute
	 * (a src swap on an already-parsed script never re-runs it).
	 * @param {Document} doc
	 * @param {string} url
	 * @param {string} blobURL
	 */
	function applyBlobURL(doc, url, blobURL) {
		var links = doc.querySelectorAll("link[href]");

		for (var i = 0; i < links.length; i++) {
			if (links[i].getAttribute("href") === url) {
				links[i].setAttribute("href", blobURL);
			}
		}

		var scripts = doc.querySelectorAll("script[src]");

		for (var j = 0; j < scripts.length; j++) {
			var el = scripts[j];

			if (el.getAttribute("src") !== url) {
				continue;
			}

			var clone = doc.createElement("script");

			for (var a = 0; a < el.attributes.length; a++) {
				clone.setAttribute(
					el.attributes[a].name,

					el.attributes[a].value,
				);
			}

			clone.setAttribute("src", blobURL);

			if (el.parentNode) {
				el.parentNode.replaceChild(clone, el);
			}
		}
	}

	/**
	 * Post-write patch pass: fetch every pending URL and patch the
	 * written document in place once its blob: URL resolves. Runs
	 * after the synchronous write so the write itself is never
	 * deferred and multi-write callers keep a single document-open.
	 * @param {Document} doc
	 * @param {string[]} pendingURLs
	 */
	function patchWrittenDocument(doc, pendingURLs) {
		for (var i = 0; i < pendingURLs.length; i++) {
			(function (url) {
				toBlobURL(url).then(function (blobURL) {
					if (blobURL === url) {
						return;
					}

					applyBlobURL(doc, url, blobURL);

					if (typeof DEBUG_WV === "function") {
						DEBUG_WV("BLOB_REWRITE_PATCHED", {
							url: url.slice(0, 120),
						});
					}
				});
			})(pendingURLs[i]);
		}
	}

	/**
	 * Synchronously rewrite every vscode-webview-resource:// URL and every
	 * `https://file+.vscode-resource.vscode-cdn.net/...` URL in 'html' to a
	 * scheme the current host can resolve: `vscode-file://vscode-app/` under
	 * Tauri (Mountain's file handler serves absolute OS paths from disk),
	 * else the page origin for an HTTP(S) server route. The cdn shape is what
	 * stock `webview.asWebviewUri` emits for local `file:` resources; with the
	 * webview service worker disabled those requests would otherwise leave
	 * for a non-existent host. This pre-rewrite runs before 'document.write'
	 * is called so the inner iframe can load scripts/stylesheets from a
	 * resolvable origin.
	 * @param {string} html
	 * @returns {string}
	 */
	function rewriteWebviewResourceURLs(html) {
		var base = "";

		try {
			if (
				typeof window !== "undefined" &&
				(window.__TAURI_INTERNALS__ || window.__TAURI__)
			) {
				base = "vscode-file://vscode-app/";
			} else if (
				typeof window !== "undefined" &&
				window.location &&
				/^https?:$/.test(window.location.protocol)
			) {
				base = window.location.origin + "/";
			}
		} catch (error) {
			base = "";
		}

		if (!base) return html;

		return html
			.replace(
				/vscode-webview-resource:\/\/[^"'\s)]+/g,

				function (match) {
					var after = match.slice(
						"vscode-webview-resource://".length,
					);

					var slash = after.indexOf("/");

					return base + (slash >= 0 ? after.slice(slash + 1) : after);
				},
			)
			.replace(
				/https:\/\/file\+\.vscode-resource\.vscode-cdn\.net\/([^"'\s)]+)/g,

				function (_match, path) {
					return base + path;
				},
			);
	}

	/**
	 * Quick pre-check: returns true when 'html' contains any vscode-file://,
	 * vscode-webview-resource:// or file+ vscode-cdn.net substring (so we
	 * don't waste time on clean HTML strings).
	 * @param {string} html
	 * @returns {boolean}
	 */
	function needsRewriteHTML(html) {
		for (var i = 0; i < VSCodeSchemes.length; i++) {
			if (html.indexOf(VSCodeSchemes[i]) !== -1) {
				return true;
			}
		}

		return (
			html.indexOf("vscode-webview-resource://") !== -1 ||
			html.indexOf("file+.vscode-resource.vscode-cdn.net/") !== -1
		);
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

			if (typeof chunk === "string") {
				// 1. Sync rewrite vscode-webview-resource:// to the host's
				//    resolvable scheme. Must run FIRST - the async blob
				//    cache only knows vscode-file://.
				if (
					chunk.indexOf("vscode-webview-resource://") !== -1 ||
					chunk.indexOf("file+.vscode-resource.vscode-cdn.net/") !==
						-1
				) {
					chunk = rewriteWebviewResourceURLs(chunk);

					rewrote = true;
				}

				// 2. Sync substitute cached blob: URLs for
				//    vscode-file:// assets (the async fetch path).
				if (chunk.indexOf("vscode-file://") !== -1) {
					chunk = rewriteCachedURLs(chunk, pending);

					rewrote = true;
				}
			}

			args[i] = chunk;
		}

		var result = _origWrite.apply(this, args);

		if (rewrote && typeof DEBUG_WV === "function") {
			DEBUG_WV("INNER_WRITE_BLOB_SYNC", { pending: pending.length });
		}

		if (pending.length > 0) {
			patchWrittenDocument(this, pending);
		}

		return result;
	};

	if (typeof DEBUG_WV === "function") {
		DEBUG_WV("BLOB_REWRITE_INSTALLED", { schemes: VSCodeSchemes });
	}
})();
