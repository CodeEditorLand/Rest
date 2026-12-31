//! # Test::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - `Fact::Upstream::EffectClaims::Fn(<domains dir>, <Channel.rs>)` reflects
//!   every domain's predicate into rows (a leaf directory's `Matches.rs` `Fn`
//!   or a legacy flat module's `Matches`) and resolves exact claims against the
//!   channel wire table.
//! - `MUST` reflect leaf `<Domain>/Matches.rs` + `<Domain>/CreateEffect.rs`
//!   domains by directory name, keep legacy flat `<Name>.rs` domains, skip
//!   helper directories without `Matches.rs`, and not recurse into
//!   `MainThread`'s subdomain directories.
//! - `MUST` avoid duplicate rows when a thin `<Name>.rs` router and a `<Name>/`
//!   leaf directory coexist.
//! - `MUST` carry `Clipboard.Read` and `Clipboard.Write` as exact claims of
//!   `Clipboard`, `grove:` as a prefix of `Grove`, and the shim as a gate.
//! - `MUST` cover all 26 domain modules in dispatch order names.
//! - `MUST` resolve a dotted alias against a channel wire after normalising
//!   dots/colons and case (`Configuration.Inspect` matches
//!   `configuration:inspect`).
//! - `MUST` recover a claim from `CreateEffect` match arms when the predicate
//!   carries no literal (the generated-`Claims` domain shape), for both leaf
//!   and legacy layouts.
//! - `MUST` resolve domain-prefix aliases (`authentication` vs `auth`,
//!   `command` vs `commands`, `filesystem` vs `file`, `task` vs `tasks`,
//!   `workspace` vs `workspaces`) from the channel wire vocabulary without a
//!   hand alias table; unrelated prefixes and suffix mismatches stay
//!   `Known == false`.
//! - `MUST` keep a delegated domain's claims (including `Grove`'s `Prefix`)
//!   from the generated `Rows` table, prune every `Exact` row whose method is
//!   absent from the current `CreateEffect` literal arms (including nested
//!   family constructors), and pin the switched exact domains.
//! - `MUST` append every current `CreateEffect` literal arm that is not
//!   already an `Exact` claim as `Exact` through `Prune::Append`, so a warm
//!   store (previous `Store::Upstream::EffectClaim` rows) gains newly added
//!   arms such as the Webview custom-editor backup/outline/navigation arms
//!   while retired exact claims are pruned and Prefix/Gate rows are kept.
//! - `MUST` reflect the generated 413 claim rows, with 409 `Exact` rows and 46
//!   `MainThread` rows (44 language-feature support arms plus
//!   `cancelExtensionTestRun` and `startAISettingsSearch`).
//!
//! ## Limits
//!
//! - Reads the pinned Mountain domain directory and
//!   `Common::Workbench::IPC::Channel` only; does not execute the generated
//!   table.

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

#[path = "EffectClaims/ArmsRecoverClaimsAndAliasesResolve.rs"]
pub mod ArmsRecoverClaimsAndAliasesResolve;

#[path = "EffectClaims/WarmStoreAppendsNewArmsAsExact.rs"]
pub mod WarmStoreAppendsNewArmsAsExact;

#[path = "EffectClaims/PrefixAliasesDeriveFromWires.rs"]
pub mod PrefixAliasesDeriveFromWires;
