//! # Fact::IPCRendererUse: `ipcRenderer.invoke/send/on` callers
//!
//! ## Contract
//!
//! - `From(<Text>, &Program, <Relative>, &BBTreeMap) ->
//!   Vec<Store::Surface::Type>`: every
//!   `ipcRenderer.invoke/send/sendSync/on(<Key>, ...)` call as surface rows:
//!   plane `RendererMain`, mechanism `ipcRenderer`, key `<Key>`, method the
//!   call name, source `<Relative>:<Line>`.
//! - `MUST` resolve `<Key>` through the literal, file-local constant or enum
//!   table forms (`Match::Extract::Key::Fn` with value form `Const`).
//! - Refuses a call whose receiver is not the identifier `ipcRenderer`, a
//!   method outside `invoke`/`send`/`sendSync`/`on`, and a first argument that
//!   is not a constant key (mechanism: `match`/`Option`).
//!
//! ## Limits
//!
//! - The row's owner and signature are left empty, and the provider is
//!   `Unknown`.
//! - Only a direct `ipcRenderer` identifier receiver is recognised.
//!
//! Because: the renderer's Electron IPC calls are the caller side of the
//! channel inventory; `registerChannel` records only the handler side.

use oxc_ast::ast::{CallExpression, Expression};
use oxc_ast_visit::{Visit, walk};

/// Collect the `ipcRenderer` callers from one parsed program.
pub fn From(
	Text:&str,

	Program:&oxc_ast::ast::Program<'_>,

	Relative:&str,

	Enums:&bbtree::unsync::BBTreeMap<String, String>,
) -> Vec<Store::Surface::Type> {
	let mut Collector = Collector {
		Enums,

		Lines:crate::Fact::Match::Extract::Index::Struct::New(Text),

		Out:Vec::new(),

		Relative,

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects `ipcRenderer` caller surfaces from one program.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The line index of `Text`.
	Lines:crate::Fact::Match::Extract::Index::Struct,

	/// The repo-relative module path recorded in each row's source.
	Relative:&'a str,

	/// The enum table used to resolve enum-member keys.
	Enums:&'a bbtree::unsync::BBTreeMap<String, String>,

	/// The surfaces collected so far.
	Out:Vec<Store::Surface::Type>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if (match &Member.object {
				Expression::Identifier(One) => Some(One.name.as_str()),

				_ => None,
			}) == Some("ipcRenderer")
			{
				let Method = Member.property.name.as_str();

				if matches!(Method, "invoke" | "send" | "sendSync" | "on") {
					if let Some((Key, Start)) =
						crate::Fact::Match::Extract::Key::Fn(
							self.Text, It, "0", "Const", self.Enums,
						) {
						if !Key.is_empty() {
							let Plane = String::from("RendererMain");

							let Mechanism = String::from("ipcRenderer");

							let Line = self.Lines.Line(Start);

							self.Out.push(Store::Surface::Type {
								Derivation:String::from("oxc:ipcRenderer"),

								ID:Store::Surface::Id_Of(
									&Plane, &Mechanism, &Key, Method,
								),

								Key,

								Mechanism,

								Method:String::from(Method),

								Owner:String::new(),

								Plane,

								Provider:String::from("Unknown"),

								Signature:String::new(),

								Source:format!("{}:{Line}", self.Relative),

								Status:String::from("Derived"),
							});
						}
					}
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}
