//! # Expose::Accessor: the CELExposeAccessor file pass

/// The tree-relative location the accessor module is written to.
pub mod Path;

/// What the accessor file pass wrote.
pub mod Report;

/// Write the compiled `CELExposeAccessor` module into the workbench tree.
pub mod Files;
