//! # Compiler::Lifecycle::Watch::Delivery::Capacity: the bounded queue length
//!
//! ## Contract
//!
//! - `Const: usize`: the number of events the queue holds before overflow
//!   coalesces (`64`).
//!
//! ## Limits
//!
//! - It bounds what waits while the loop is busy without making the notify
//!   callback block.

/// The number of events the queue holds before overflow coalesces.
///
/// A rebuild is slow compared with a burst of writes (formatter, git
/// checkout); this bounds what waits while the loop is busy without making
/// the notify callback block.
pub(crate) const Const:usize = 64;
