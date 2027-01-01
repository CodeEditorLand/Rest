//! # Fact::Upstream::FeatureArea: the upstream feature and capability area taxonomy
//!
//! ## Contract
//!
//! - `Fn`: joins the contribution facts (built-in extension manifests and the
//!   workbench module graph), the pinned `product.json` feature keys and the
//!   `vscode.d.ts` namespace inventory into one typed
//!   `Store::Upstream::FeatureArea` row per upstream feature area.
//! - `Write`: publishes the prepared rows into `Target/Knowledge.redb` through
//!   `Store::Upstream::FeatureArea::Write` inside the active side-pass batch.
//! - Runs after the contribution and `vscodeSchema` side passes in the same
//!   batched transaction, so its reads see their rows.
//!
//! ## Limits
//!
//! - Upstream taxonomy only; ownership classes and coverage cells live in
//!   `Maintain.FeatureCoverage`.

pub mod Fn;

pub mod Write;
