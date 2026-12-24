//! # NLS::Extract::Read: the public extraction entry points
//!
//! ## Contract
//!
//! - `Fn(Source) -> BBTreeMap<String, String>`: every localization key and its
//!   default value.
//! - `Messages(Source) -> Vec<String>`: every default message in source order.
//! - `Tree(Root) -> Vec<String>`: every default message under one compiled
//!   tree.
//! - `Modules(Root) -> Vec<Module>`: every module under one tree that declares
//!   a localization.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Fn;

pub mod Messages;

pub mod Modules;

pub mod Tree;
