//! # Fact::Menus: the menu items the source appends
//!
//! ## Contract
//!
//! - Declares the leaves: `Property` (one named static property's value),
//!   `Source` (an expression's trimmed source text), `Text` (a string literal
//!   or its source text) and `Command` (a command value resolved through the
//!   constant table).
//! - `Fn(<Text>, &Program, &BBTreeMap) -> Vec<Store::Menu::Type>`: walks every
//!   call whose callee's last name is `appendMenuItem` or `appendMenuItems` and
//!   records one row per appended item in source order, with `Command`,
//!   `Group`, `When` and the call's 1-based `Line`.
//! - `appendMenuItem(menuId, item)` reads the object at argument 1: `command`
//!   (string literal, or identifier/member through `Consts` when known, else
//!   the trimmed source text), `group` and `when` (string literal value, else
//!   trimmed source text).
//! - `appendMenuItems(items)` reads the array argument (argument 1 when the
//!   call passes a menu id first, otherwise argument 0) and for every object
//!   element reads its `item` object's `command`, `group` and `when`, one row
//!   per element at the call's line.
//! - `MUST` refuse an element whose `item` or `command` is missing or resolves
//!   to an empty string, by skipping it (mechanism: `let Some`/`continue`).
//! - `MUST` keep source order: `appendMenuItem` rows in visit order and array
//!   elements in array order (mechanism: ordered push).
//!
//! ## Limits
//!
//! - `Module` is left empty; `Fact::Scan::Collect` fills it from the file.
//! - Array arguments that are not array literals (a variable, a call such as
//!   `.map(...)`) yield no rows; submenu-only elements have no `command` and
//!   are skipped.
//! - Only static identifier object keys are read; computed keys and spreads are
//!   skipped.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Cohesive mechanism: `Fields`, `Fields_Of`, `Collector` and its visit are one
//! collector - the visit reads each call shape and `Fields_Of` decodes the
//! item object once.
//!
//! Because: the menu item array form passes an array at argument 0 rather than
//! an object at argument 1, so the generic `1.command` matcher cannot read it;
//! this collector owns both call shapes in one place.

pub mod Command;

pub mod Property;

pub mod Source;

pub mod Text;

use bbtree::unsync::BBTreeMap;
use oxc_ast::ast::{
	Argument,
	ArrayExpression,
	ArrayExpressionElement,
	CallExpression,
	Expression,
	ObjectExpression,
	ObjectPropertyKind,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the menu items from one parsed program.
pub fn Fn<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Consts:&BBTreeMap<String, String>,
) -> Vec<Store::Menu::Type> {
	let mut Collector = Collector {
		Consts,

		Lines:crate::Fact::Match::Extract::Index::Struct::New(Text),

		Out:Vec::new(),

		Text,
	};

	Collector.visit_program(Program);

	Collector.Out
}

/// One menu item's `command`, `group` and `when` read from an object that
/// carries them directly.
struct Fields {
	Command:String,

	Group:String,

	When:String,
}

/// Read `command`, `group` and `when` from an item object; `None` when the
/// command is missing or empty.
fn Fields_Of(
	Text:&str,

	Object:&ObjectExpression<'_>,

	Consts:&BBTreeMap<String, String>,
) -> Option<Fields> {
	let Command_Expr = Property::Fn(Object, "command")?;

	let Command = Command::Fn(Text, Command_Expr, Consts);

	if Command.is_empty() {
		return None;
	}

	let Group = Property::Fn(Object, "group")
		.map(|Each| Text::Fn(Text, Each))
		.unwrap_or_default();

	let When = Property::Fn(Object, "when")
		.map(|Each| Text::Fn(Text, Each))
		.unwrap_or_default();

	Some(Fields { Command, Group, When })
}

/// Collects menu item appends from anywhere in a module.
struct Collector<'a, 'c> {
	Text:&'a str,

	Lines:crate::Fact::Match::Extract::Index::Struct,

	Consts:&'c BBTreeMap<String, String>,

	Out:Vec<Store::Menu::Type>,
}

impl<'a, 'c> Collector<'a, 'c> {
	/// Record one item row at the call's 1-based line.
	fn Push(&mut self, Fields:Fields, Line:u32) {
		self.Out.push(Store::Menu::Type {
			Command:Fields.Command,

			Group:Fields.Group,

			Line:Some(Line),

			Module:String::new(),

			When:Fields.When,
		});
	}

	/// Read one `appendMenuItem(menuId, item)` call.
	fn Append_One(&mut self, Call:&CallExpression<'a>) {
		let Some(Argument::ObjectExpression(Object)) = Call.arguments.get(1)
		else {
			return;
		};

		let Some(Fields) = Fields_Of(self.Text, Object, self.Consts) else {
			return;
		};

		let Line = self.Lines.Line(Call.span.start);

		self.Push(Fields, Line);
	}

	/// Read one `appendMenuItems(items)` call: argument 1 when it is an array
	/// (a leading menu id), else argument 0.
	fn Append_Many(&mut self, Call:&CallExpression<'a>) {
		let Array = match Call.arguments.get(1) {
			Some(Argument::ArrayExpression(One)) => Some(One),

			_ => {
				match Call.arguments.get(0) {
					Some(Argument::ArrayExpression(One)) => Some(One),

					_ => None,
				}
			},
		};

		let Some(Array) = Array else {
			return;
		};

		let Line = self.Lines.Line(Call.span.start);

		self.Append_Array(Array, Line);
	}

	/// Read each `{ id, item }` element of one menu item array.
	fn Append_Array(&mut self, Array:&ArrayExpression<'a>, Line:u32) {
		for Element in &Array.elements {
			let ArrayExpressionElement::ObjectExpression(Entry) = Element
			else {
				continue;
			};

			let Some(Expression::ObjectExpression(Item)) =
				Property::Fn(Entry, "item")
			else {
				continue;
			};

			let Some(Fields) = Fields_Of(self.Text, Item, self.Consts) else {
				continue;
			};

			self.Push(Fields, Line);
		}
	}
}

impl<'a, 'c> Visit<'a> for Collector<'a, 'c> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Name) = crate::Fact::Match::Callee::Fn(&It.callee) {
			match Name.as_str() {
				"appendMenuItem" => {
					self.Append_One(It);
				},

				"appendMenuItems" => {
					self.Append_Many(It);
				},

				_ => {},
			}
		}

		walk::walk_call_expression(self, It);
	}
}
