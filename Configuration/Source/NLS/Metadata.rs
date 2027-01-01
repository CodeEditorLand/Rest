//! # NLS::Metadata: the metadata shapes a loader reads
//!
//! ## Contract
//!
//! - `Fn(Bundle: &Bundle::NLSBundleRow) -> serde_json::Value`: renders one language
//!   bundle as a single object mapping each entry's key to `{ "value": ...,
//!   "comment": ... }`.
//! - `Document(Modules: &[Extract::Module]) -> serde_json::Value`: renders VS
//!   Code's core `nls.metadata.json` document - `{ "keys": { moduleId: [key | {
//!   "key": ..., "comment": [...] }] }, "messages": { moduleId: [message] } }`.
//! - `Keys(Modules: &[Extract::Module]) -> serde_json::Value`: renders VS
//!   Code's `nls.keys.json` document - `[[moduleId, [key, ...]], ...]`.
//! - `MUST` omit `comment` when the entry's `Comment` is `None` (mechanism:
//!   `match` on `Comment`).
//! - Refuses an entry without a value: `Entry::NLSEntryRow::Value` is a `String`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Key order follows `serde_json::Map` (sorted unless the `preserve_order`
//!   feature is enabled); insertion order is not guaranteed.
//! - Does not include the bundle's `Language` or `Hash`.
//! - Does not validate keys or values.
//! - `Document` and `Keys` take the modules in the order given; `Document`'s
//!   `keys` and `messages` objects follow `serde_json::Map` key order, while
//!   `Keys` keeps the module order as an array.
//! - An info-object key in `Document` follows `serde_json::Map` field order
//!   (`comment` sorts before `key`); JSON object order is not significant.
//!
//! Because: the loader's formats are external contracts, so the wire shapes are
//! projections of the bundle or the extracted modules rather than a second set
//! of fields.

pub mod Document;

pub mod Fn;

pub mod Keys;
