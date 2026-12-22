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
//! - `Modules`: the tree-relative `webviewElement.js` module this rewrite owns,
//!   for a live watch to recompile from source before realising.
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

/// The tree-relative module this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Modules:&[&str] = &[Element_Suffix];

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
///
/// Each anchor and replacement is a fenced `ts` asset under
/// `Webview/ServiceWorker/`; `Hosted::Markdown::FenceBody::Fn` strips the
/// fence before matching or splicing.
const Service_Worker_Edits:&[(&str, &str, &str)] = &[
	(
		"disableServiceWorker default",
		include_str!("Webview/ServiceWorker/DisableDefault.anchor.md"),
		include_str!("Webview/ServiceWorker/DisableDefault.replacement.md"),
	),
	(
		"parentOrigin hash throw",
		include_str!("Webview/ServiceWorker/ParentOrigin.anchor.md"),
		include_str!("Webview/ServiceWorker/ParentOrigin.replacement.md"),
	),
	(
		"crypto.subtle check",
		include_str!("Webview/ServiceWorker/CryptoSubtle.anchor.md"),
		include_str!("Webview/ServiceWorker/CryptoSubtle.replacement.md"),
	),
	(
		"DCL polling guard",
		include_str!("Webview/ServiceWorker/DclPoll.anchor.md"),
		include_str!("Webview/ServiceWorker/DclPoll.replacement.md"),
	),
	(
		"fake.html pathname gate",
		include_str!("Webview/ServiceWorker/FakeHtmlGate.anchor.md"),
		include_str!("Webview/ServiceWorker/FakeHtmlGate.replacement.md"),
	),
];

/// Find one service-worker anchor in `Text`, tolerating the whitespace, quote
/// and trailing-comma differences Prettier introduces in the `.md` asset.
fn Find_Anchor(Text:&str, Anchor:&str) -> Option<(usize, usize)> {
	let Chars:Vec<char> = Anchor.chars().collect();

	let mut Pattern = String::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Char = Chars[Index];

		match Char {
			Char if Char.is_whitespace() => {
				while Index < Chars.len() && Chars[Index].is_whitespace() {
					Index += 1;
				}

				Pattern.push_str(r"\s+");
			},

			'\'' | '"' => {
				Pattern.push_str("['\"]");

				Index += 1;
			},

			',' => {
				let mut Next = Index + 1;

				while Next < Chars.len() && Chars[Next].is_whitespace() {
					Next += 1;
				}

				match Chars.get(Next) {
					Some(')') | Some(']') | Some('}') => {
						// Prettier may add or drop a trailing comma before a
						// closing delimiter; the closing branch emits the
						// optional comma.
						Index = Next;
					},

					_ => {
						Pattern.push_str(r",\s*");

						Index += 1;
					},
				}
			},

			')' | ']' | '}' => {
				Pattern.push_str(r"\s*,?\s*");

				Pattern.push_str(&regex::escape(&Char.to_string()));

				Pattern.push_str(r"\s*");

				Index += 1;
			},

			'(' | '[' | '{' | ';' | '=' | '+' | '-' | '*' | '/' | '&' | '|'
			| '!' | '?' | ':' => {
				Pattern.push_str(&regex::escape(&Char.to_string()));

				Pattern.push_str(r"\s*");

				Index += 1;
			},

			_ => {
				Pattern.push_str(&regex::escape(&Char.to_string()));

				Index += 1;
			},
		}
	}

	let Compiled = Regex::new(&Pattern).ok()?;

	let Found = Compiled.find(Text)?;

	Some((Found.start(), Found.end()))
}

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
		let Anchor = Hosted::Markdown::FenceBody::Fn(Anchor);

		let Anchor = Anchor.trim_end();

		let Replacement = Hosted::Markdown::FenceBody::Fn(Replacement);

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

/// The sandbox strip's pre/index.html anchor, as in the retired transform.
const Sandbox_Pre_Index_Pattern:&str = r##"newFrame\.setAttribute\(\s*['"]sandbox['"]\s*,\s*Array\.from\(sandboxRules\)\.join\(\s*['"] ['"]\s*\)\s*,?\s*\)\s*;"##;

/// The sandbox strip's webviewElement.js anchor, as in the retired transform.
const Sandbox_Element_Pattern:&str =
	r##"element\.sandbox\.add\([^)]*['\"]allow-scripts['\"][^)]*\);"##;

/// The comment that replaces the sandbox call.
const Sandbox_Replacement:&str = include_str!("Webview/SandboxComment.md");

/// Replace the sandbox call with the explanatory comment.
fn Patch_Sandbox(Text:&str, Pattern:&str, Label:&str) -> Step {
	match Text.contains(Marker_Sandbox) {
		true => {
			return Step::Skipped;
		},

		false => {},
	}

	let Replacement = Hosted::Markdown::FenceBody::Fn(Sandbox_Replacement);

	let Comment = Replacement.trim_end();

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
			let mut Next = String::with_capacity(Text.len() + Comment.len());

			Next.push_str(&Text[..Found.start()]);

			Next.push_str(Comment);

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

	let Blob = Blob_Script();

	let mut Next = String::with_capacity(Text.len() + Blob.len() + 2);

	Next.push_str(&Text[..At]);

	Next.push('\n');

	Next.push_str(&Blob);

	Next.push('\n');

	Next.push_str(&Text[At..]);

	Step::Applied(Next)
}

/// The CSP `<meta>` anchor, as in the retired transform.
const Csp_Pattern:&str =
	r##"<meta\b[^>]*http-equiv\s*=\s*["']Content-Security-Policy["'][^>]*>"##;

/// The loosened CSP meta tag, carrying the marker.
const Csp_Replacement:&str = include_str!("Webview/CSP.html");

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

/// The compiled `Webview/BlobScript.ts` program: the blob-URL rewrite body.
/// Live when the watch compiled it.
fn Blob_Program() -> String {
	crate::Rewrite::Live_Compiled(
		"Webview",
		"BlobScript",
		crate::Rewrite::Compiled!("Webview", "BlobScript"),
	)
}

/// The blob-URL rewrite script wrapped in its marker comment and `<script>`.
fn Blob_Script() -> String {
	format!("{}\n<script>\n{}</script>", Marker_Blob, Blob_Program())
}

#[cfg(test)]
mod Test {
	use super::*;

	const Pre_Index_Module:&str = "Target/Microsoft/VSCode/vs/workbench/contrib/webview/browser/pre/index.html";

	const Element_Module:&str = "Target/Microsoft/VSCode/vs/workbench/contrib/webview/browser/webviewElement.js";

	const Pre_Index:&str = include_str!("Webview/Test/PreIndex.html");

	const Element:&str = include_str!("Webview/Test/Element.js");

	#[test]
	fn Pre_Index_Rewrites_Every_Patch_And_Second_Run_Is_Satisfied() {
		let First = match Apply(Pre_Index_Module, Pre_Index) {
			Some(Effect::Rewritten(Text)) => Text,

			Other => panic!("expected rewrite, got {:?}", Other),
		};

		assert!(First.contains(Marker_Service_Worker));

		assert!(First.contains("const disableServiceWorker = true;"));

		assert!(First.contains("void searchParams;"));

		assert!(First.contains("hash-soft"));

		assert!(First.contains("crypto-soft"));

		assert!(First.contains(
			"/* __LAND_DISABLE_WEBVIEW_SW__ dcl-poll */ if (isSafari) {"
		));

		assert!(
			First.contains("if (contentDocument.readyState !== 'loading') {")
		);

		assert!(!First.contains("if (!options.allowScripts && isSafari) {"));

		assert!(!First.contains("/fake.html"));

		assert!(First.contains(Marker_Sandbox));

		assert!(!First.contains("newFrame.setAttribute"));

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

		assert!(
			BlobAt
				< (match First.rfind("</body>") {
					Some(Each) => Each,

					None => panic!("closing body missing"),
				})
		);

		assert_eq!(Apply(Pre_Index_Module, &First), Some(Effect::Satisfied));
	}

	#[test]
	fn Backslash_Module_Path_Is_Normalised() {
		assert!(matches!(
			Apply(
				r"Target\Microsoft\VSCode\vs\workbench\contrib\webview\browser\pre\index.html",
				Pre_Index
			),
			Some(Effect::Rewritten(_))
		));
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
		let Broken =
			Pre_Index.replace("searchParams.has(", "searchParams.missing(");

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
		let Broken = Pre_Index
			.replace("newFrame.setAttribute(", "newFrame.setAttributeX(");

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
		let Broken = Pre_Index
			.replace("Content-Security-Policy", "X-Content-Security-Policy");

		match Apply(Pre_Index_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("CSP"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}

	#[test]
	fn Absent_Element_Sandbox_Anchor_Is_Refused() {
		let Broken =
			Element.replace("element.sandbox.add(", "element.sandbox.missing(");

		match Apply(Element_Module, &Broken) {
			Some(Effect::Refused(Reason)) => {
				assert!(Reason.contains("sandbox"));

				assert!(Reason.contains("webviewElement.js"));
			},

			Other => panic!("expected refusal, got {:?}", Other),
		}
	}
}
