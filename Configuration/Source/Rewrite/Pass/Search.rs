//! # Rewrite::Pass::Search: a Mountain-backed search provider in the desktop workbench
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned module
//!   `vs/workbench/services/search/electron-browser/searchService.js` under
//!   `Root` so `ISearchService` is registered as a `SearchService` subclass
//!   that registers `file` and `text` providers on `Schemas.file` calling
//!   Mountain's `search:findFiles` / `search:findInFiles` through
//!   `MountainIPCInvoke` (this route has no extension host, so nothing else
//!   registers a provider and Search returns nothing).
//! - `MUST` be marker-guarded (`/*! LAND_SEARCH_PROVIDER */`, the legal comment
//!   the compiled `Search/Service.ts` carries; the bare marker text also
//!   recognises the plain-comment marker an earlier build wrote) and
//!   idempotent: a module that already carries the marker is rewritten only
//!   when it differs from the compiled replacement, and a module that does not
//!   carry the compiled `Search/Registration.ts` anchor is reported
//!   `Unchanged`.
//! - `MUST` map Mountain's `FileMatch` rows (`resource`, `matches[].preview`,
//!   `lineNumber`, 0-based `columns`) to VS Code's `FileMatch` /
//!   `TextSearchMatch` (`rangeLocations` with 1-based columns), returning `{
//!   limitHit, results, messages }` from `textSearch` and `{ limitHit, results
//!   }` from `fileSearch`. `textSearch` reads the pattern from
//!   `ITextQuery.contentPattern` (`.pattern` plus its flags) and passes the
//!   query's `folderQueries` as `options.folders` so Mountain searches the
//!   workspace the renderer opened (`?folder=`) even when its own workspace
//!   folders were not synced.
//! - Every provider call carries a `wind-<salt>-<n>` correlation id; a
//!   cancelled provider token sends a `MountainIPCReceiveMessage` `Cancel`
//!   envelope for that id so Mountain aborts the search task and flips the
//!   ripgrep cancellation flag (`IPC::Cancellation::BindCurrent::Fn`).
//! - Refuses a missing module or a skip by returning `Report::default()`.
//!
//! ## Limits
//!
//! - Cancellation is cooperative: an aborted query rejects and Mountain stops
//!   at its next boundary; results already delivered through the progress
//!   callback stay delivered.
//! - Only the `file` scheme is served; other schemes have no provider.

pub mod Report;

pub mod Marker;

pub mod Original;

pub mod Replacement;

pub mod Files;

#[cfg(test)]
#[path = "Search/Tests/Tests.rs"]
mod Tests;
