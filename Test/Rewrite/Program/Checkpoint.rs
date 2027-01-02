//! # Test::Rewrite::Program::Checkpoint: checkpoint program tests: absent or ambiguous anchors and wrapping each anchor once

#[path = "Checkpoint/CheckpointAmbiguousAnchorIsReported.rs"]
pub mod CheckpointAmbiguousAnchorIsReported;

#[path = "Checkpoint/CheckpointAnchorAbsentIsReported.rs"]
pub mod CheckpointAnchorAbsentIsReported;

#[path = "Checkpoint/CheckpointMarksWrapEveryAnchorOnce.rs"]
pub mod CheckpointMarksWrapEveryAnchorOnce;
