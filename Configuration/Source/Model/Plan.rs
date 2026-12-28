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
//! - The readers (`Read::*`) read the typed rows from `Knowledge.redb`; there
//!   is no generated JSON table fallback. A missing store is an error from the
//!   reader.
//! - A missing or null field renders as `-` via the shared store model renderer
//!   rather than failing the render.
//!
//! Because: the projection mechanism is shared; the domain knowledge (which
//! columns, which fields) belongs to Rest and is declared here as a plan.

pub mod Projection;

pub mod Read;
