//! # NLS::Extract::Read::Modules: every module that declares a localization
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<Module>`: walks `<Root>` in sorted path order,
//!   reads every module source (never the generated `nls.messages.*` or a
//!   `.d.ts` declaration), and returns every module that declares at least one
//!   localization with its module id, keys and default messages in source
//!   order.
//!
//! ## Limits
//!
//! - Omits a module whose calls have no literal key and default message.

/// Every module under one tree that declares a localization, in sorted file
/// order.
pub fn Fn(Root:&Path) -> Vec<Module> {
	let mut Out:Vec<Module> = Vec::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Ok(Entry) = Each else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy();

		if Name == "nls.messages.js" || Name == "nls.messages.json" {
			continue;
		}

		if Name.ends_with(".d.ts") {
			continue;
		}

		let Kind = match Syntactic::TypeScript::SourceType::Fn::Fn(Entry.path()) {
			Some(Kind) => Kind,

			None => continue,
		};

		let Ok(Text) = std::fs::read_to_string(Entry.path()) else {
			continue;
		};

		let Collected = Module_Of::Fn(&Text, Kind);

		if Collected.Keys.is_empty() {
			continue;
		}

		Out.push(Module {
			Keys:Collected.Keys,

			Messages:Collected.Messages,

			ModuleID:Module_ID::Fn(Root, Entry.path()),
		});
	}

	Out
}

use std::path::Path;

use super::super::Contract::Module::Struct as Module;
use super::super::Helper::Module_ID;
use super::super::Helper::Module_Of;
