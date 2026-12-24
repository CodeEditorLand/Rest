//! # Expose::Patch: hand the workbench's services to the shell

/// What happened to one module.
pub mod Outcome;

/// The text marker the injection adds (`CELExposeAccessor`).
pub mod Marker;

/// Whether `Path` is one of the three modules that create a workbench.
pub mod Owns;

/// Patch one module, if it is one of the three that create a workbench.
pub mod Fn;

/// Finds the three anchors in one module.
pub mod Anchors;

/// The property name of a member-call callee, when it has one.
pub mod Property;
