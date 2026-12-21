//! # Test::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - `Fact::EffectClaims::Fn(<domains dir>, <Channel.rs>)` reflects every
//!   domain's `Matches` predicate into rows and resolves exact claims against
//!   the channel wire table.
//! - `MUST` carry `Clipboard.Read` and `Clipboard.Write` as exact claims of
//!   `Clipboard`, `grove:` as a prefix of `Grove`, and the shim as a gate.
//! - `MUST` cover all 28 domain modules in dispatch order names.
//!
//! ## Limits
//!
//! - Reads the pinned Mountain domain directory and `Common::IPC::Channel`
//!   only; does not execute the generated table.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use Rest::Fact::EffectClaims;

/// Reflect the real domain modules and assert the claim table shape.
#[test]
fn DomainClaimsAreReflected() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Domains = Root.join(
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
	);

	let Channel = Root.join("../Common/Configuration/Source/IPC/Channel.rs");

	let Rows = EffectClaims::Fn(&Domains, &Channel)
		.expect("the effect claim table is reflected");

	let Clipboard:Vec<&str> = Rows
		.iter()
		.filter(|Each| Each.Domain == "Clipboard" && Each.Kind == "Exact")
		.map(|Each| Each.Method.as_str())
		.collect();

	assert_eq!(
		Clipboard,
		vec!["Clipboard.Read", "Clipboard.Write"],
		"Clipboard claims its two exact methods"
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Domain == "Grove"
				&& Each.Method == "grove:"
				&& Each.Kind == "Prefix"
		}),
		"Grove claims its prefix: {Rows:?}"
	);

	assert!(
		Rows.iter().any(|Each| Each.Domain == "Shim" && Each.Kind == "Gate"),
		"the shim is a gate row: {Rows:?}"
	);

	let Domains:Vec<&str> = Rows
		.iter()
		.map(|Each| Each.Domain.as_str())
		.collect::<std::collections::BTreeSet<_>>()
		.into_iter()
		.collect();

	assert_eq!(
		Domains.len(),
		28,
		"all 28 domain modules are reflected: {Domains:?}"
	);
}
