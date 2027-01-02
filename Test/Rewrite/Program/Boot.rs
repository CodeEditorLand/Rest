//! # Test::Rewrite::Program::Boot: boot program tests: absent anchors, anchor and host-invoke rendering, and marks/backfill insertion

#[path = "Boot/BootAnchorAbsentIsReported.rs"]
pub mod BootAnchorAbsentIsReported;

#[path = "Boot/BootMainRendersAnchorAndHostInvoke.rs"]
pub mod BootMainRendersAnchorAndHostInvoke;

#[path = "Boot/BootMarksAndBackfillAreInserted.rs"]
pub mod BootMarksAndBackfillAreInserted;
