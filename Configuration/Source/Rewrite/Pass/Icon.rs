//! # Rewrite::Pass::Icon: overlay the prepared Land product icon on the compiled tree
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: copies the prepared overlay
//!   `<Root>/../../../Icon/code-icon.svg`
//!   (`Element/Rest/Target/Icon/code-icon.svg`) over
//!   `<Root>/vs/workbench/browser/media/code-icon.svg` when the target's parent
//!   exists and the bytes differ.
//! - Idempotent: a second run with the same prepared bytes reports `Unchanged`.
//! - Refuses a skip, an absent prepared file or an absent target directory by
//!   returning `Report::default()`, leaving the upstream icon in place.
//!
//! ## Limits
//!
//! - Overlays one asset only; the upstream editor checkout is never edited.
//! - Does not render the SVG: Maintain's `Icon::Workbench::Publish` renders the
//!   resolved variant and writes the prepared copy from the same recipe as the
//!   Tauri icon set.

pub mod Files;

pub mod Report;

#[cfg(test)]
#[path = "Icon/Tests/Tests.rs"]
mod Tests;
