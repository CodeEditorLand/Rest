//! # Test::Exclude::Path: path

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
