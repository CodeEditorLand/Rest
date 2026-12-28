//! # NLS::Extract::Read::Messages: every default message in source order
//!
//! ## Contract
//!
//! - `Fn(Source:&str) -> Vec<String>`: parses `<Source>` as an unambiguous
//!   JavaScript module and returns every `localize`/`localize2` default message
//!   in source order, including repeated messages.
//!
//! ## Limits
//!
//! - Parse diagnostics are ignored.

/// Every default message one compiled module declares, in source order.
pub fn Fn(Source:&str) -> Vec<String> {

	Messages_With::Fn(Source, SourceType::unambiguous())
}

use Syntactic::TypeScript::Oxc::SourceType;

use super::super::Helper::Messages_With;
