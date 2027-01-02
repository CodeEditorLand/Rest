//! # Test::Exclude::Path: exclusion path tests: entry names, subtree prefixes, telemetry paths and the shipped worker host

#[path = "Path/EntryNameIsOwned.rs"]
pub mod EntryNameIsOwned;

#[path = "Path/SubtreePrefixIsOwned.rs"]
pub mod SubtreePrefixIsOwned;

#[path = "Path/TelemetryPathIsOwned.rs"]
pub mod TelemetryPathIsOwned;

#[path = "Path/UnrelatedPathIsNotOwned.rs"]
pub mod UnrelatedPathIsNotOwned;

#[path = "Path/WorkerHostStaysShipped.rs"]
pub mod WorkerHostStaysShipped;
