//! # Schema::Sources: fixtures and source-specific declaration inventories
//!
//! Router for the fixture, inventory, protocol, types and unified children;
//! each child owns its contract.

/// Procedural TypeScript fixture generator.
#[path = "Fixture.rs"]
pub mod Fixture;

/// Declaration and shape inventory parsing.
#[path = "Inventory.rs"]
pub mod Inventory;

/// `extHost.protocol.ts` channel and signature parsing.
#[path = "Protocol.rs"]
pub mod Protocol;

/// `vscode.d.ts` declaration inventory parsing.
#[path = "Types.rs"]
pub mod Types;

/// Unified parse of all VS Code schema sources.
#[path = "Unified.rs"]
pub mod Unified;
