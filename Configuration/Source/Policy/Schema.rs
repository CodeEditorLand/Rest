//! # Policy::Schema: Rest-authored product, packaging and rewrite policy tables as Container rows
//!
//! ## Contract
//!
//! - Every Rest-authored policy table (built-in omission decisions, module
//!   prune patterns, prebuilt platform names, reach topics, lean deltas,
//!   telemetry host/subpath rewrites, webview service-worker edits, extension
//!   entry overrides, product identity replacements, server service tokens,
//!   server gate exclusions and the authored Test harness
//!   fixture/compile/suite/package tables) is a `Common::Notice::Kind` subject
//!   whose `Body` is the existing table row (no parallel row type or table).
//! - `*_Containers()` wrap the existing rows as typed
//!   `Common::Notice::Container<Subject>` rows with a typed `RuleFields` rule
//!   (`Guard = "Policy"`, `Scope = "Global"`) and `OriginFields` provenance
//!   naming the owning Rest module; rows validate through the Kind hook.
//! - Authored product/packaging policy owners stay authoritative: this module
//!   projects them, never duplicates or removes them. `Exclude::BuiltIn`,
//!   `Modules::Prune`, `Reach::Explore::Classify::Topics`,
//!   `Server::Gate::Lean`, `Rewrite::Pass::Telemetry::{Hosts,Subpaths}`,
//!   `Rewrite::Shapes::Webview::Patch::Service_Worker_Edits`,
//!   `Rewrite::Shapes::Product::Replacements`,
//!   `Extension::Browser::ENTRY_SOURCES`, `Modules::Platforms`,
//!   `Server::Product::Services` and `Server::Gate::Exclude` remain the one
//!   authored table each; disabled payloads (`Rewrite::PayloadDisabled::Kind::Struct`) and
//!   rewrite-owned module paths (`Rewrite::OwnedModule::Kind::Struct`) are projected here
//!   so `Payload_Table` and `Owned_Modules` read typed rows instead of raw hand
//!   const lists.
//! - `MUST NOT` read files, author rows or duplicate a Store family; consumers
//!   pass the rows they already read from the owning Rest modules.
//!
//! ## Limits
//!
//! - In-memory typed projection only; redb rows and generated projections stay
//!   with `Store::Derived`/`Maintain` codegen.
//! - Product identity replacement right-hand sides are derived from the
//!   generated `Common::Generated::ProductIdentity` projection, not authored
//!   here.
//!
//! ## Hierarchy
//!
//! - `Exclude`: `BuiltInOmission`, `Family`.
//! - `Packaging`: `ModulePrune`, `ModulePlatform`, `LeanDelta`.
//! - `Research`: `ReachTopic`.
//! - `Telemetry`: `Host`, `Subpath`.
//! - `Webview`: `ServiceWorkerEdit`.
//! - `Extension`: `EntrySource`.
//! - `Product`: `Replacement`.
//! - `Server`: `Service`, `Exclude`.
//! - `Rewrite`: `PayloadDisabled` (with `Names`), `OwnedModule` (with `Of`).
//! - `Test`: `HarnessFile`, `Fixture`, `Package` (with `Extension`),
//!   `Compile`, `Suite`, `Carry` and `Runner`; every Test table keeps its
//!   `#[cfg(feature = "TestStage")]` gate.
//! - `Tests`: behavior tests and `Define_Rest_Law_Test!` law leaves.
//!
//! Every family declares `Kind::Struct` (the Kind subject), `ImplKind` (the
//! Kind implementation and row validation), `Preset::Struct` (the Rest slot
//! preset when used) and `Containers::Fn` (the typed
//! `Vec<Common::Notice::Container<Struct>>` projection); `PayloadDisabled`
//! adds `Names`, `OwnedModule` adds `Of`, and `Test::Package` adds
//! `Extension`/`ExtensionPreset`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Exclude;

pub mod Packaging;

pub mod Research;

pub mod Telemetry;

pub mod Webview;

pub mod Extension;

pub mod Product;

pub mod Server;

pub mod Rewrite;

pub mod Test;

#[cfg(test)]
mod Tests;
