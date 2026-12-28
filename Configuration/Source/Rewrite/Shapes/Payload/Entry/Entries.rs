//! # Rewrite::Shapes::Payload::Entry::Entries: Entries category router
//!
//! ## Contract
//!
//! - Declares the `Entries` children of `Rewrite::Shapes::Payload::Entry`:
//!   `Workbench_Entries`, `WebView`, `Mac_Titlebar`, `Part_Z`, `Polling`,
//!   `Titlebar_Icon`; each is read from `Entry/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Workbench_Entries.rs"]
pub mod Workbench_Entries;

#[path = "WebView.rs"]
pub mod WebView;

#[path = "Mac_Titlebar.rs"]
pub mod Mac_Titlebar;

#[path = "Part_Z.rs"]
pub mod Part_Z;

#[path = "Polling.rs"]
pub mod Polling;

#[path = "TitlebarIcon.rs"]
pub mod Titlebar_Icon;
