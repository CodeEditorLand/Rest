//! # Test::EffectClaims: the Land effect-claim policy derivation, parity snapshot and negative controls
//!
//! ## Contract
//!
//! - `Fact::Upstream::EffectClaims::Fn(<domains dir>, <Channel.rs>)` delegates to
//!   the canonical `Fact::Upstream::EffectClaimPolicy::Derive::Fn`: it derives
//!   each domain's literal predicate forms and current `CreateEffect` literal
//!   arms (including nested family constructors) and resolves exact claims
//!   against the channel wire table. It never reads a previous
//!   `Store::Upstream::EffectClaim` row or the generated
//!   `Surface::Projection::EffectClaims` lookup.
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
//!   hand alias table; unrelated prefixes and suffix mismatches stay `Known ==
//!   false`.
//! - `MUST` reflect the current Land policy rows (statically 423 rows: 419
//!   `Exact` plus 4 pattern/Gate rows, with 46 `MainThread`-domain rows:
//!   44 language-feature support arms plus `cancelExtensionTestRun` and
//!   `startAISettingsSearch`); the parity target (for example 425 total,
//!   421 Exact, 46 MainThread) is caller-supplied to
//!   `Classify::Parity`/`Parity::Snapshot`, never hard-coded in the owner.
//! - `MUST` publish the parity/provenance summary through
//!   `Store::Upstream::EffectClaimSnapshot` with the committed upstream
//!   `Version`/`Digest`, policy `SourceDigest`, row digest, counts and
//!   classification findings; `Parity::Compare` reports missing, extra and
//!   changed member findings and `Classify::Findings` reports unknown exact
//!   claims.
//! - `MUST` keep warm-store reflection pure: previous
//!   `Store::Upstream::EffectClaim` rows are not read; new arms are reflected
//!   from source and pattern claims come only from literal Matches predicate
//!   forms.
//!
//! ## Limits
//!
//! - Reads the pinned Mountain domain directory and
//!   `Common::Workbench::IPC::Channel` only; does not execute the generated
//!   table. Counts above are static evidence pending the authorized Rest fact
//!   and test lanes.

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

#[path = "EffectClaims/PolicySnapshotPublishesAndCompares.rs"]
pub mod PolicySnapshotPublishesAndCompares;
