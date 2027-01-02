//! # Rewrite::Shapes::Payload::Entry::WebView: the `WebViewPolyfills` payload entry

// The shell polyfill bundles are not embedded here: `Server::Polyfill`
// bundles `Rewrite/Polyfill/*.ts` into the tree's `rewrite/Polyfill/` at
// tree-build time (and `Rest Watch` into its dev payload dir), read through
// `RestPayloadDir` by `Entries()`. Keeping them out of the binary is what
// makes `cargo build -p Rest` independent of `Wind/Target`.

pub(crate) const Const: &str = Payload!("WebViewPolyfills");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
