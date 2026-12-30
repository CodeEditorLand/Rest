//! # Rewrite::Pass::Static: the Node server serves the origin-root `/Static/*` layout
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: rewrites the one owned server module
//!   `vs/server/node/webClientServer.js` under `Root` so its `handle(req, res,
//!   parsedUrl, pathname)` method routes `/Static/*` requests through the
//!   compiled `Static/Alias.ts` resolver before the upstream `/static/*`
//!   checks. The resolver maps the origin-root layout the bundled Sky/Tauri
//!   shell serves (and Rest's `Rewrite::Resource::Worker` and
//!   `Rewrite::Pass::Builtin` URLs use) onto the Rest tree's `out/`,
//!   `extensions/`, `node_modules/` and root files. Upstream `/static/*` and
//!   the product-prefixed `/oss-dev/static/*` routes stay untouched.
//! - `MUST` be marker-guarded (`/* LAND_STATIC_ALIASES */`) and idempotent: a
//!   module that already carries its marker is reported `Unchanged`.
//! - Refuses a missing module, a skip, a module without the `handle(...)`
//!   method or its `try {` body, or an empty compiled resolver by returning
//!   `Report::default()` or `Unchanged` as appropriate; it never writes a
//!   partially rewritten module. A failed write is recorded in `Report.Refused`
//!   instead of being swallowed.
//!
//! ## Limits
//!
//! - Owns one server module. The upstream `/static/*` handler, its `APP_ROOT`
//!   containment check and its cache headers still serve every mapped path.
//! - The compiled module anchor is the method signature `handle(req, res,
//!   parsedUrl, pathname)` and the first `try {` after it; a minified or
//!   restructured server module without that anchor is left unchanged and
//!   warned about.
//!
//! Because: Rest rewrites worker/iframe URLs to `/Static/Application/vs/...`
//! and the builtin scanner fetches `/Static/extensions.manifest.json`, while
//! upstream's Node server only serves `/static/*` relative to the tree root.

pub mod Files;

pub mod Marker;

pub mod Report;

#[cfg(test)]
#[path = "Static/Tests/Tests.rs"]
mod Tests;
