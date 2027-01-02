//! # Test::Server::Staging: server staging tests: first swap, replacement cleanup and interrupted-swap recovery

#[path = "Staging/AFirstSwapIntoAnAbsentTreeSucceeds.rs"]
pub mod AFirstSwapIntoAnAbsentTreeSucceeds;

#[path = "Staging/ASuccessfulSwapReplacesTheTreeAndRemovesThePreviousOne.rs"]
pub mod ASuccessfulSwapReplacesTheTreeAndRemovesThePreviousOne;

#[path = "Staging/AnInterruptedSwapKeepsThePreviousTreeAndRecovers.rs"]
pub mod AnInterruptedSwapKeepsThePreviousTreeAndRecovers;
