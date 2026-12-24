//! # Schema::Operation::Generation: Generation category router
//!
//! ## Contract
//!
//! - Declares the `Generation` children of `Schema::Operation`: `VSCode_Dts`,
//!   `Parse_Features`, `Parse_ExtHost`, `Check_Diagnostics`, `Check_Source`;
//!   each is read from `Operation/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "VSCode_Dts.rs"]
pub mod VSCode_Dts;

#[path = "Parse_Features.rs"]
pub mod Parse_Features;

#[path = "Parse_ExtHost.rs"]
pub mod Parse_ExtHost;

#[path = "Check_Diagnostics.rs"]
pub mod Check_Diagnostics;

#[path = "Check_Source.rs"]
pub mod Check_Source;
