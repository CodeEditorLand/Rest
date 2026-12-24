//! # Bundle::Workbench::Input: request inputs and the compiled tree
//!
//! ## Contract
//!
//! - Declares `Normalise_Base` (the public base URL), `Find_Tree` (the
//!   compiled tree), `Tree_Digest` (a deterministic tree digest),
//!   `Cache_Key_Of` (the request cache key) and `Define_Value` (one define as
//!   replacement text).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one input.

pub mod Cache_Key_Of;

pub mod Define_Value;

pub mod Find_Tree;

pub mod Normalise_Base;

pub mod Tree_Digest;
