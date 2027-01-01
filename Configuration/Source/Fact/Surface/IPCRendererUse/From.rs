//! # Fact::Surface::IPCRendererUse::From: collect the `ipcRenderer` callers
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, <Relative>, &BBTreeMap) ->
//!   Vec<Store::Inventory::Surface::Type>`: every
//!   `ipcRenderer.invoke/send/sendSync/on(<Key>, ...)` call as surface rows:
//!   plane `RendererMain`, mechanism `ipcRenderer`, key `<Key>`, method the
//!   call name, source `<Relative>:<Line>`.
//!
//! ## Limits
//!
//! - The row's owner and signature are left empty, and the provider is
//!   `Unknown`.

/// Collect the `ipcRenderer` callers from one parsed program.
pub fn Fn(
	Text: &str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,

	Relative: &str,

	Enums: &bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Inventory::Surface::Type> {
	let mut Collector = Collector {
		Enums,

		Lines:
			crate::Fact::Analysis::Match::Extract::Index::ExtractIndexRow::New(
				Text,
			),

		Out: Vec::new(),

		Relative,

		Text,
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	Collector.Out
}

use Syntactic::TypeScript::Traverse::Visit;

use super::Collector::IPCRendererUseCollectorRow as Collector;
