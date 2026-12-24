//! # CLI::Run::Build::Watch::Pipeline::Query: the runner's paths, compiler and digest
//!
//! ## Contract
//!
//! - `Compiler`: the compiler the tree is built with.
//! - `Compile`: compiles one pinned Editor module into the Rest tree.
//! - `Dependency`: the pinned Editor root.
//! - `Increment`: the raw build identity the turbo packages receive.
//! - `Out`: the Rest tree's compiled output root.
//! - `Realize_File`: realises one module in the Rest tree and writes it when
//!   changed.
//! - `Src`: the pinned Editor source root.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Compile;

pub mod Compiler;

pub mod Dependency;

pub mod Increment;

pub mod Out;

pub mod Realize_File;

pub mod Src;
