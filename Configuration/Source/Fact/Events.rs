//! # Fact::Events: the `onDid*` members of the upstream source
//!
//! ## Contract
//!
//! - `From(<Text>, &Program) -> Vec<Store::Event::Type>`: every `onDid*` or
//!   `onWill*` property or method declared directly on a named interface or
//!   class body (not a nested object type literal inside a parameter, return
//!   type or property annotation), with the owning `Service`, `Name`,
//!   `Signature` slice and `Line`.
//! - `MUST` record the member's line from its name position and its signature
//!   from the member's full span (mechanism: `Key_Name`/`Slice`).
//! - Refuses a member whose name starts with neither `onDid` nor `onWill`, and
//!   a member outside a named interface or class, by emitting no row
//!   (mechanism: `Push` guard).
//!
//! ## Limits
//!
//! - `Module` is left empty; only `Line`, `Name`, `Service` and `Signature` are
//!   filled.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: `onDid*` events are the state-change surface a machine transition
//! listens to, so deriving them from source lets the `Event` table be compared
//! against it.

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
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Event::Type> {
	let mut Collector =
		Collector { Out:Vec::new(), Service:String::new(), Text, Depth:0 };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects event members from one parsed program.
struct Collector<'a> {
	/// The full source text.
	Text:&'a str,

	/// The events collected so far.
	Out:Vec<Store::Event::Type>,

	/// The interface or class whose members are being visited.
	Service:String,

	/// Member nesting depth: `0` is a direct interface/class member; a type
	/// literal inside a parameter, return type or property annotation is
	/// deeper and is not attributed to the enclosing service.
	Depth:u32,
}

impl<'a> Collector<'a> {
	/// The source slice for a span, clamped to the text length.
	fn Slice(&self, Start:u32, End:u32) -> &'a str {
		let From = (Start as usize).min(self.Text.len());

		let To = (End as usize).min(self.Text.len()).max(From);

		&self.Text[From..To]
	}

	/// The 1-based line of a byte offset, clamped to the text length.
	fn Line(&self, Offset:u32) -> u32 {
		let At = (Offset as usize).min(self.Text.len());

		self.Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
	}

	/// Record one event row when the name is an event, a service is open and
	/// the member is a direct interface/class member (`Depth == 0`).
	fn Push(&mut self, Name:&str, At:Span, Name_At:u32) {
		if !(Name.starts_with("onDid") || Name.starts_with("onWill"))
			|| self.Service.is_empty()
			|| self.Depth > 0
		{
			return;
		}

		self.Out.push(Store::Event::Type {
			// The member's own line: a decorator on the line above belongs to
			// the member's span, not to its declaration line.
			Line:self.Line(Name_At),

			Module:String::new(),

			Name:Name.to_string(),

			Service:self.Service.clone(),

			Signature:self.Slice(At.start, At.end).to_string(),
		});
	}

	/// The member name and its start offset when the key is static.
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
		let Prev = std::mem::replace(
			&mut self.Service,
			R!(It
			.id
			.as_ref()
			.map(|Each| Each.name.to_string())
			|> Default),
		);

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

		self.Depth += 1;

		walk::walk_ts_property_signature(self, It);

		self.Depth -= 1;
	}

	fn visit_ts_method_signature(&mut self, It:&TSMethodSignature<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_ts_method_signature(self, It);

		self.Depth -= 1;
	}

	fn visit_property_definition(&mut self, It:&PropertyDefinition<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_property_definition(self, It);

		self.Depth -= 1;
	}

	fn visit_method_definition(&mut self, It:&MethodDefinition<'a>) {
		match Self::Key_Name(&It.key) {
			Some((Name, Name_At)) => {
				self.Push(&Name, It.span, Name_At);
			},

			None => {},
		}

		self.Depth += 1;

		walk::walk_method_definition(self, It);

		self.Depth -= 1;
	}
}
