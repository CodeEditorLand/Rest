//! # Reach::Explore::Output: the exploration report and its writer

/// The provenance producer stamped on the exploration projection.
pub mod Producer;

/// Report the generative exploration of the pinned source tree.
pub mod Report;

/// Render the exploration report text without writing or printing.
pub mod Render;

/// Report the generative exploration: print the lines and write the projection.
pub mod Fn;
