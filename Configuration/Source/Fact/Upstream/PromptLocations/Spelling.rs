//! # Fact::Upstream::PromptLocations::Spelling: the row's own keys and marker
//!
//! ## Contract
//!
//! - `Folder_Marker`: the marker a constant name carries when it names a
//!   folder.
//! - `Key_Path`, `Key_Source`, `Key_Storage`: the object keys of a
//!   `{ path, source, storage }` row.
//!
//! ## Limits
//!
//! - They are the exact spellings the upstream object uses; a renamed key
//!   stops resolving.

pub mod Folder_Marker;

pub mod Key_Path;

pub mod Key_Source;

pub mod Key_Storage;
