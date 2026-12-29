//! # Rewrite::Pass::Icon: overlay the prepared Land product icon on the compiled tree
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: copies the prepared overlays
//!   `<Root>/../../../Icon/<name>` (`Element/Rest/Target/Icon/<name>`) over
//!   `<Root>/vs/workbench/browser/media/<name>` for `code-icon.svg`,
//!   `titlebar-application-icon-dark.svg` and
//!   `titlebar-application-icon-light.svg` when the target's parent exists and
//!   the bytes differ, and writes the real theme-aware stylesheet
//!   `vs/workbench/browser/media/titlebar-application-icon.css` from
//!   `Rewrite/Program/Icon/TitlebarIcon.css` (the `TitlebarIcon` payload links
//!   it, and `Server::Stylesheet` also bundles it).
//! - Idempotent: a second run with the same prepared bytes reports `Unchanged`.
//! - Refuses a skip, an absent prepared file or an absent target directory by
//!   returning `Report::default()`, leaving the upstream icon in place; a
//!   failed write is recorded in `Report.Refused` instead of being swallowed.
//!
//! ## Limits
//!
//! - Overlays the three product-icon assets only; the upstream editor checkout
//!   is never edited.
//! - Does not render the SVG: Maintain's `Icon::Workbench::Publish` renders the
//!   resolved variant and writes the prepared copy from the same recipe as the
//!   Tauri icon set.

pub mod Files;

pub mod Report;

#[cfg(test)]
#[path = "Icon/Tests/Tests.rs"]
mod Tests;
