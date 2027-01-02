//! # Test::Compile::Build: build tests: one entry compiles and a non-file entry is ignored

#[path = "Build/BuildCompilesOneEntry.rs"]
pub mod BuildCompilesOneEntry;

#[path = "Build/BuildIgnoresANonFileEntry.rs"]
pub mod BuildIgnoresANonFileEntry;
