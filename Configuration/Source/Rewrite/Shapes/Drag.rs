//! # Rewrite::Shapes::Drag: extract `-webkit-app-region` selectors from the tree's CSS
//!
//! ## Contract
//!
//! - `Selectors`: the two selector lists a build extracts - `Drag` (rules
//!   declaring `-webkit-app-region: drag` or `app-region: drag`) and `NoDrag`
//!   (`no-drag`).
//! - `Extract(Root: &Path) -> Selectors`: walks `<Root>` for `.css` files,
//!   parses each with `lightningcss`, and collects the selector text of every
//!   style rule whose declarations carry `-webkit-app-region` or `app-region`
//!   with `drag` or `no-drag`, including rules nested in at-rules, deduplicated
//!   in walk order.
//! - `Values(&Selectors) -> [(&'static str, String); 2]`: the two placeholder
//!   names `Rewrite::Shapes::Program` renders the `Drag` payload with
//!   (`__LAND_DRAG_SELECTORS__`, `__LAND_NO_DRAG_SELECTORS__`) and their JSON
//!   arrays.
//! - `MUST NOT` invent selectors: every selector comes from a stylesheet in the
//!   tree.
//! - Refuses nothing as a whole: a stylesheet that does not parse is skipped,
//!   and an empty result is two empty lists.
//! - Declares the `Drag` categories `Tokens` (drag tokens, selectors, values
//!   and JSON), `Scanning` (extract, rule visitors, rule collection and region
//!   values); each category router declares its children from
//!   `Drag/<Child>.rs`.
//! - Public re-export contract: `pub use Tokens::*;`, `pub use Scanning::*;`
//!   preserve every old path `Drag::<Child>`.
//!
//! ## Limits
//!
//! - Selector text is lightningcss's serialization, not the source spelling.
//! - Both the prefixed `-webkit-app-region` and the unprefixed `app-region` are
//!   read; the first `drag`/`no-drag` declaration in a rule decides its bucket.
//! - The value must serialize to exactly `drag` or `no-drag`; a `var()` or
//!   other token list is ignored.
//!
//! Because: WKWebView drops `-webkit-app-region` at CSS parse time, so the
//! drag classification can only be captured while the CSS is still text and
//! baked into the runtime payload `Program/Drag/Titlebar.ts`.

pub mod Tokens;

pub mod Scanning;

pub use Tokens::*;

pub use Scanning::*;

#[cfg(test)]
mod Tests;
