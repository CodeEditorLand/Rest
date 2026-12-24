//! # Reach::Explore::Topology: the import graph, its resolver and reachability

/// One import graph over the pinned source.
pub mod Graph;

/// Collapse `..` and `.` in a slash path.
pub mod Normalise;

/// Resolve a TypeScript specifier against the graph index.
pub mod Resolve_Ts;

/// Build the import graph under `Base`, excluding test files.
pub mod Build;

/// Mark every node reachable from `Seeds` in `Edges`.
pub mod Reach;

/// Count the true entries in a reachability vector.
pub mod Count_Seen;
