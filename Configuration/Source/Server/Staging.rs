//! # Server::Staging: the swap lifecycle of the tree Rest hands on
//!
//! ## Contract
//!
//! - `Copy_Tree(&Path, &Path) -> anyhow::Result<()>`: copies one tree to
//!   another with `walkdir`, creating directories as it goes; used to seed the
//!   staging root for an additive (`Clean=false`) build.
//! - `Recover(<Final>, <Previous>) -> anyhow::Result<()>`: renames `Previous`
//!   back to `Final` when `Final` is absent and `Previous` exists, and is a
//!   no-op otherwise.
//! - `Swap(<Final>, <Staging>, <Previous>) -> anyhow::Result<()>`: moves
//!   `Final` aside, renames `Staging` into `Final`, and removes `Previous` only
//!   after the swap succeeds.
//! - `MUST` use rename as the only atomic step (mechanism: `std::fs::rename`).
//! - `MUST NOT` overwrite a non-empty directory in one call: the previous tree
//!   moves aside first (mechanism: the rename sequence in `Swap`).
//! - Refuses a failed copy, a failed removal of a stale `Previous`, or a failed
//!   rename as `Err`; after the swap succeeds, a `Previous` that cannot be
//!   removed is a printed warning, not an error (mechanism: `anyhow::Result`
//!   and the `Err` arm that prints).
//!
//! ## Limits
//!
//! - Does not verify that the staging tree is complete; a caller swaps only
//!   after its phases succeeded.
//! - A kill between the two renames in `Swap` leaves the tree under `Previous`
//!   until `Recover` runs at the start of the next build.
//! - `Copy_Tree` copies directories and regular files only; another entry type
//!   is skipped.
//!
//! Cohesive mechanism: `Copy_Tree`, `Recover` and `Swap` are the one swap
//! protocol - seeding, recovery and replacement share the same
//! `Final`/`Staging`/`Previous` names, and splitting them would let the three
//! disagree about the protocol.

#[path = "Staging/Copy_Tree.rs"]
pub mod Copy_Tree;

#[path = "Staging/Recover.rs"]
pub mod Recover;

#[path = "Staging/Swap.rs"]
pub mod Swap;
