//! # Facts::Events: the `onDid*` members of the upstream source
//!
//! ## What this is
//!
//! Every `onDid*` or `onWill*` property or method declared on an interface or
//! class in the pinned upstream source: the owning service (interface/class
//! name), the event name, its signature text, the module (repo-relative path)
//! and the line.
//!
//! ## Why it exists
//!
//! `onDid*` events are the state-change surface a machine transition listens
//! to. Deriving them from source lets `Every_State_Event_Is_Modelled` compare
//! the `Event` table against the source.
//!
//! ## What it refuses
//!
//! - A member that does not start with `onDid`: not an event.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.

use oxc_ast::ast::{
	Class,
	MethodDefinition,
	PropertyDefinition,
	PropertyKey,
	TSInterfaceDeclaration,
	TSMethodSignature,
	TSPropertySignature,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::Span;

/// Collect the `onDid*` events from one parsed program.
pub(crate) fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Event::Type> {
	let mut Collector =
		Collector { Text, Out:Vec::new(), Service:String::new() };

	Collector.visit_program(Program);

	Collector.Out
}

struct Collector<'a> {
	Text:&'a str,

	Out:Vec<Store::Event::Type>,

	Service:String,
}

impl<'a> Collector<'a> {
	fn Slice(&self, Start:u32, End:u32) -> &'a str {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len()).max(From);

		&self.Text[From..To]
	}

	fn Line(&self, Offset:u32) -> u32 {
		let At = (Offset as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}

	fn Push(&mut self, Name:&str, At:Span, Name_At:u32) {
		if !(Name.starts_with("onDid") || Name.starts_with("onWill"))
			|| self.Service.is_empty()
		{
			return;
		}

		self.Out.push(Store::Event::Type {
			Service:self.Service.clone(),

			Name:Name.to_string(),

			Signature:self.Slice(At.start, At.end).to_string(),

			Module:String::new(),

			// The member's own line: a decorator on the line above belongs
			// to the member's span, not to its declaration line.
			Line:self.Line(Name_At),
		});
	}

	fn Key_Name(Key:&PropertyKey) -> Option<(String, u32)> {
		match Key {
			PropertyKey::StaticIdentifier(One) => {
				Some((One.name.to_string(), One.span.start))
			},

			PropertyKey::StaticStringLiteral(One) => {
				One.value
					.as_str()
					.map(|Each| (Each.to_string(), One.span.start))
			},

			_ => None,
		}
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		let Prev = std::mem::replace(&mut self.Service, It.id.name.to_string());

		walk::walk_ts_interface_declaration(self, It);

		self.Service = Prev;
	}

	fn visit_class(&mut self, It:&Class<'a>) {
		let Name = R!(It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			|> Default);

		let Prev = std::mem::replace(&mut self.Service, Name);

		walk::walk_class(self, It);

		self.Service = Prev;
	}

	fn visit_ts_property_signature(&mut self, It:&TSPropertySignature<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		walk::walk_ts_property_signature(self, It);
	}

	fn visit_ts_method_signature(&mut self, It:&TSMethodSignature<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		walk::walk_ts_method_signature(self, It);
	}

	fn visit_property_definition(&mut self, It:&PropertyDefinition<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		walk::walk_property_definition(self, It);
	}

	fn visit_method_definition(&mut self, It:&MethodDefinition<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		walk::walk_method_definition(self, It);
	}
}
