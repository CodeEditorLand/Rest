//! # Prerequisite::ExtensionPoint::Index: the file walk and descriptor readers
//!
//! ## Contract
//!
//! - `Collect(<Directory>, <Files>)`: collects the TypeScript files below a
//!   directory.
//! - `Index(<Program>, <Constants>)`: records every constant whose object
//!   literal names an extension point.
//! - `Literal(<Object>) -> Option<String>`: the `extensionPoint` a descriptor
//!   object literal names.
//! - `Argument(<Value>) -> String`: the name an argument would supply, if it is
//!   a literal or a member name.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Argument;

pub mod Collect;

pub mod Index;

pub mod Literal;
