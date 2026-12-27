//! # Rewrite::Shapes::Webview: the webview iframe shell transforms for WKWebView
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
//! - The HTML shell (`pre/index.html`) is matched token-for-token with
//!   formatting-tolerant regex anchors: whitespace runs match zero or more
//!   whitespace characters, single and double quotes are interchangeable, and a
//!   comma before a closing delimiter is optional. Any other textual change (a
//!   renamed identifier, a changed string, a removed statement) is refused, not
//!   guessed at. `webviewElement.js` is JavaScript and its sandbox call is
//!   located in the OXC AST instead.
//! - Replaces the first occurrence of each anchor only, as the old transforms
//!   did; a duplicated anchor is not reported as ambiguous.
//! - The service-worker patch requires all five upstream anchors and is
//!   all-or-nothing: the first absent anchor refuses the patch, so none of its
//!   edits are returned; the retired transform applied whichever anchors
//!   happened to be present.
//! - Does not verify the module exists or write it to disk.
//!
//! Because: WKWebView blocks service-worker registration on custom schemes,
//! enforces a script hash the emitted shell cannot satisfy, refuses
//! custom-protocol main-resource loads from sandboxed iframes, and blocks
//! cross-scheme asset loads from the inner frame.

pub mod Contract;

pub mod Patch;

pub mod ServiceWorker;

pub mod Apply;

#[cfg(test)]
#[path = "Webview/Tests/Tests.rs"]
mod Tests;
