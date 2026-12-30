//! # Fact::Upstream::Contribution: VS Code's contribution sources as one fact
//!
//! ## Contract
//!
//! - `Fn(<Editor>) -> Result<Value, String>`: reads the pinned Editor tree once
//!   and returns the `Land.VSCodeContributions/1` object: every built-in
//!   extension manifest's contribution declarations (commands, menus,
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
//! - Source configuration keys, views, view containers and context keys are
//!   extracted only when the identifier is a string literal or a same-file
//!   `const` string; unresolved computed identifiers are holes, never guessed.
//! - The workbench module graph covers static/dynamic relative imports of the
//!   three workbench entry modules, not package imports or runtime loaders.

pub mod ConfigurationModel;

pub mod Fn;

pub mod Manifests;

pub mod Projection;

pub mod Source;

pub mod Symbols;

pub mod Text;

pub mod Write;

/// Ordered parallel map for contribution side-pass work: native targets use the
/// shared Hosted Rayon pool, wasm keeps the sequential loop.
#[cfg(not(target_family = "wasm"))]
pub(super) fn Parallel_Map<Item, Out>(
	Items:&[Item],
	
	Work:impl std::ops::Fn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	Hosted::Execution::Rayon::Map(Items, Work)
}

/// Ordered parallel map for contribution side-pass work: wasm has no Rayon pool.
#[cfg(target_family = "wasm")]
pub(super) fn Parallel_Map<Item, Out>(
	Items:&[Item],
	
	Work:impl std::ops::Fn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	Items.iter().map(|Each| Work(Each)).collect()
}
