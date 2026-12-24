//! # Rewrite::Shapes::Program::Render::Scripts: Scripts category router
//!
//! ## Contract
//!
//! - Declares the `Scripts` children of `Rewrite::Shapes::Program::Render`:
//!   `Script_Lines`, `Fill_Scripts`, `Host_Invoke_Expression`, `Describe`,
//!   `Locate`; each is read from `Render/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Script_Lines.rs"]
pub mod Script_Lines;

#[path = "Fill_Scripts.rs"]
pub mod Fill_Scripts;

#[path = "Host_Invoke_Expression.rs"]
pub mod Host_Invoke_Expression;

#[path = "Describe.rs"]
pub mod Describe;

#[path = "Locate.rs"]
pub mod Locate;
