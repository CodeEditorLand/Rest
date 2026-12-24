//! # Model::Plan: Rest's projection declarations and their renders
//!
//! ## Contract
//!
//! - `Store::Projection!` declarations for `Services`, `Schemas`, `Commands`,
//!   `Conditions`, `Proxies`, `Channels`, `Extensions` and `Workarounds`; each
//!   emits a plan (columns and `{Field}` templates) and a render function over
//!   the store's rows.
//! - `MUST` select only `Element == "Rest"` rows for `Workarounds` (mechanism:
//!   `Selection` closure).
//! - Refuses a hand-mapped row: every row goes through the macro's serializer
//!   (mechanism: `Store::Projection!`).
//!
//! ## Limits
//!
//! - R17: the readers (`Read::*`) read the store rows when `Knowledge.redb`
//!   exists and fall back to the generated `Generated/Fact/<table>.json` tree
//!   when the store is absent; a missing tree reads as an empty row set.
//! - A missing or null field renders as `-` via the shared store model renderer
//!   rather than failing the render.
//!
//! Because: the projection mechanism is shared; the domain knowledge (which
//! columns, which fields) belongs to Rest and is declared here as a plan.

pub mod Projection;

pub mod Read;
