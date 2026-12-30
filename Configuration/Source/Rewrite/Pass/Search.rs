//! # Rewrite::Pass::Search: one Mountain-backed search provider for every workbench flavour
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites both owned modules under `Root`
//!   from the same compiled `Search/Service.ts` shim:
//!   `vs/workbench/services/search/electron-browser/searchService.js` (the
//!   desktop/Electron registration) and
//!   `vs/workbench/services/search/browser/searchService.js` (the web workbench
//!   registration, used by Static, Server, IPC, Tauri and embedded flavours).
//!   Both register `ISearchService` as a `SearchService` subclass that
//!   always registers `LandSearchProvider` for `file` and `text` search on
//!   `Schemas.file` calling Mountain's `search:findFiles` /
//!   `search:findInFiles` through `MountainIPCInvoke`. Mountain's Rust search
//!   host boundary is the single owner of `file`-scheme file/text search in
//!   every workbench flavour and build variant; the subclass `OwnerGate`
//!   ignores any other provider registered for `file` file/text (the stock
//!   ext-host `NativeExtHostSearch` provider registered through
//!   `MainThreadSearch` is a parallel owner and is refused), while extension
//!   providers for other schemes and AI text search (type 2) stay stock-owned.
//!   `textSearch` passes `clientID` and subscribes to `sky://search/progress`
//!   through `__LAND_HOST__.Listen`; `fileSearch` fans out per folder root and
//!   include glob with `{ base, pattern }` RelativePatterns.
//! - `MUST` be marker-guarded (`/*! LAND_SEARCH_PROVIDER */`, the legal comment
//!   the compiled `Search/Service.ts` carries; the bare marker text also
//!   recognises the plain-comment marker an earlier build wrote) and
//!   idempotent: a module that already carries the marker is rewritten only
//!   when it differs from the compiled replacement. An upstream module is
//!   recognised by its `registerSingleton(ISearchService, SearchService, ...)`
//!   or `registerSingleton(ISearchService, RemoteSearchService, ...)` call; a
//!   present module that carries neither is reported `Unchanged`, and an absent
//!   module (for example the browser module in an Electron-only tree) is
//!   skipped.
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
//! - Refuses a missing module or a skip by returning `Report::default()`; a
//!   failed write is recorded in `Report.Refused` instead of being swallowed.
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
