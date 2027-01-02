//! # Fact::Upstream::Contribution: VS Code's contribution sources as one fact
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Value, String>`: reads the selected upstream
//!   Editor tree once (the pinned checkout or the active `LAND_VSCODE_SOURCE`
//!   override) and returns the `Land.VSCodeContributions/1` object: every
//!   built-in extension manifest's contribution declarations (commands, menus,
//!   keybindings, configuration keys, views, view containers, languages,
//!   grammars, themes, activation events, extension dependencies, enabled API
//!   proposals) plus the source-declared configuration keys, views, view
//!   containers, context keys, API proposals and workbench module import graph.
//! - `MUST` reuse `Fact::Scan::File::Fn::Fn` for the TypeScript file walk, so
//!   the contribution side pass reads the same product files as the fact scan.
//! - Refuses a missing Editor tree, missing API proposal registry or unreadable
//!   manifest root with `Err` naming the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Source configuration keys resolve literals, same-file and imported
//!   constants/enums/namespaces/object maps (including relative re-exports,
//!   `export *` and spread property maps) through `Contribution::Symbols`;
//!   views and view containers resolve literal or same-file `const` `id`s from
//!   exact `registerViews`/`registerViewContainer` calls, and context keys are
//!   literal `new RawContextKey(...)` arguments. Unresolved computed identifiers
//!   are holes, never guessed.
//! - The workbench module graph covers static/dynamic relative imports of the
//!   three workbench entry modules, not package imports or runtime loaders.

pub mod ConfigurationModel;

pub mod Fn;

pub mod Manifests;

pub mod Projection;

pub mod Source;

pub mod Symbols;

pub mod Write;

/// Ordered parallel map for contribution side-pass work: native targets use the
/// shared Hosted Rayon pool, wasm keeps the sequential loop.
#[cfg(not(target_family = "wasm"))]
pub(super) fn Parallel_Map<Item, Out>(
	Items: &[Item],

	Work: impl StdFn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	Hosted::Execution::Rayon::Map(Items, Work)
}

/// Ordered parallel map for contribution side-pass work: wasm has no Rayon
/// pool.
#[cfg(target_family = "wasm")]
pub(super) fn Parallel_Map<Item, Out>(
	Items: &[Item],

	Work: impl StdFn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	Items.iter().map(|Each| Work(Each)).collect()
}

use std::ops::Fn as StdFn;
