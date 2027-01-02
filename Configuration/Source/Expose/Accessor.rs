//! # Expose::Accessor: the CELExposeAccessor file pass
//!
//! ## Contract
//!
//! - `Files(Root, Skip) -> Report`: writes the compiled accessor module through
//!   `Hosted::File::Writes::WriteChanged`; a failed write is recorded in
//!   `Report.Refused` instead of being swallowed.

/// The tree-relative location the accessor module is written to.
pub mod Path;

/// What the accessor file pass wrote.
pub mod Report;

/// Write the compiled `CELExposeAccessor` module into the workbench tree.
pub mod Files;
