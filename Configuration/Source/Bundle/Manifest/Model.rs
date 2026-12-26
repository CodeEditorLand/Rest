//! # Bundle::Manifest::Model: the bundle protocol documents
//!
//! ## Contract
//!
//! - Declares the request (`Request`) and manifest (`Manifest`) documents and
//!   the manifest's nested rows (`Producer`, `File`, `Asset`, `Runtime`,
//!   `Inputs`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one shape.

pub mod Asset;

pub mod File;

pub mod Inputs;

pub mod Manifest;

pub mod Producer;

pub mod Request;

pub mod Runtime;
