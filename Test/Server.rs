//! # Test::Server: what the build's swap must preserve
//!
//! ## Contract
//!
//! - Suite over `LibraryRest::Server::Staging::Swap::Fn(<Final>, <Staging>,
//!   <Previous>)`, `Staging::Recover(<Final>, <Previous>)` and
//!   `LibraryRest::Server::Map::Fn`: a successful swap replaces the tree and
//!   removes the previous one, a first swap into an absent tree succeeds, an
//!   interrupted swap keeps the previous tree and recovers, and a rewritten
//!   module loses its map and comment.
//! - `Server::Generated` writes the NLS message JSON and
//!   `globalThis._VSCODE_NLS_MESSAGES` script in sorted tree order;
//!   `Server::Product::Fn::Fn` resolves the declared contracts, disabled
//!   subjects and sequential selections, with a `Substitute` Freeze row
//!   selecting its contract and no Configure/Disable/Sequential rows leaving
//!   the declared witness selections in place; `Product::Configured` flips the
//!   real-shaped `editContext` registration to `false` and writes the marker
//!   with no Configure Freeze row at all.
//! - `MUST` make `Recover` a no-op when the final tree exists, so a live tree
//!   is never overwritten by an old one (mechanism: `Staging::Recover`).
//! - `MUST` leave no staging or previous directory after a swap (mechanism:
//!   `assert!` on `exists()`).
//!
//! ## Limits
//!
//! - Does not exercise the store record or `Build::Fn`; only the staging
//!   renames and the map removal.
//! - Uses a per-process directory from `TestSupport::Scratch::Dir` under the OS
//!   temporary directory, not `CARGO_TARGET_TMPDIR`.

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

#[path = "Server/Support.rs"]
pub mod Support;
#[path = "Server/Staging.rs"]
pub mod Staging;
#[path = "Server/Map.rs"]
pub mod Map;
#[path = "Server/Generated.rs"]
pub mod Generated;
#[path = "Server/Product.rs"]
pub mod Product;
