//! # Bundle::ResourceTable: one typed table of materialized resources
//!
//! ## Contract
//!
//! - `Model::Row`: one resource - `Host`, `Source`, `Variant`, `Destination`,
//!   `Mode`, `Kind`, bare `MIME`, `Route`, byte length and optional lowercase
//!   SHA-256.
//! - `Model::Table`: the `land.rest.resource-table.v1` document - schema,
//!   canonical metadata `Digest`, sorted `Rows`, `Count` and `TotalBytes`.
//! - `Classify::Fn(<Relative>) -> (Variant, Kind, MIME, Route)`: the single
//!   resource classification over `Bundle::AssetGraph::Classify` (document,
//!   script, style, font, image, wasm, json, worker, NLS, product, codicon,
//!   theme, webview and asset). `Runtime_Kind` is the one runtime-asset
//!   selector (`css`, `worker`, `wasm`, `nls`, `product`, `asset`) and `Hot` is
//!   the one embedded-manifest hash predicate.
//! - `Collect`: `From_Graph` consumes the existing asset graph, `From_Host` /
//!   `From_Hosts` consume the typed `Host_Entry` placement rows, and
//!   `From_Frontend` / `Frontend_Sources` own the fixed frontend copy policy
//!   that `Materialize_Static_Application_At` and `Embedded_Assets` share.
//! - `Materialize`: the one materializer - `Bytes` produces a row's bytes, `Fn`
//!   writes every `disk`/`embed` row under a destination root through the
//!   shared atomic writer (skip-if-unchanged), `Rust` writes the generated Rust
//!   table with `include_bytes!`/`include_str!`/constant rows, and `Runtime`
//!   writes the generated per-host runtime path constants.
//! - `Render`: deterministic Rust renderers for the table and runtime path
//!   constants; `Validate`, `Digest`, `Write` and `Read` own the document
//!   contract.
//!
//! ## Limits
//!
//! - Metadata only unless a caller materializes; the table never embeds bytes
//!   itself.
//! - The table consumes the asset graph and the host-entry facts; it does not
//!   re-scan upstream VS Code or duplicate `Hosted::MIME`.
//! - A generated runtime path constant is a host-root-relative destination
//!   (`Server/Target/Microsoft/VSCode/serve.js`); `Resource_Root` is the one
//!   executable-relative resource root (`../Resources`).

pub mod Classify;

pub mod Collect;

pub mod Constant;

pub mod Digest;

pub mod Materialize;

pub mod Model;

pub mod Read;

pub mod Render;

pub mod Validate;

pub mod Write;

#[cfg(test)]
mod Tests;
