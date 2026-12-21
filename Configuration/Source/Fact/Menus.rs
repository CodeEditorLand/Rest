//! # Fact::Menus: the menu items the source appends
//!
//! ## Contract
//!
//! - `From(<Text>, &Program, &BBTreeMap) -> Vec<Store::Menu::Type>`: walks
//!   every call whose callee's last name is `appendMenuItem` or
//!   `appendMenuItems` and records one row per appended item in source order,
//!   with `Command`, `Group`, `When` and the call's 1-based `Line`.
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
//! Because: the menu item array form passes an array at argument 0 rather than
//! an object at argument 1, so the generic `1.command` matcher cannot read it;
//! this collector owns both call shapes in one place.

use bbtree::unsync::BBTreeMap;
use oxc_ast::ast::{
	Argument,
	ArrayExpression,
	ArrayExpressionElement,
	CallExpression,
	Expression,
	ObjectExpression,
	ObjectPropertyKind,
	PropertyKey,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// Collect the menu items from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Consts:&BBTreeMap<String, String>,
) -> Vec<Store::Menu::Type> {
	let mut Collector = Collector { Consts, Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

/// The last name of a call callee: a bare identifier or a static member's
/// property.
fn Last_Name(Callee:&Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(One) => Some(One.name.to_string()),

		Expression::StaticMemberExpression(One) => {
			Some(One.property.name.to_string())
		},

		_ => None,
	}
}

/// The value expression of one static identifier property on an object.
fn Find_Property<'b, 'a>(
	Object:&'b ObjectExpression<'a>,

	Wanted:&str,
) -> Option<&'b Expression<'a>> {
	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		let Name = match &Prop_One.key {
			PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

			_ => continue,
		};

		if Name == Wanted {
			return Some(&Prop_One.value);
		}
	}

	None
}

/// The 1-based line of a byte offset in `Text`.
fn Line_Of(Text:&str, Start:u32) -> u32 {
	let At = (Start as usize).min(Text.len());

	Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
}

/// The trimmed source text of one expression.
fn Source_Text(Text:&str, Expr:&Expression<'_>) -> String {
	let Span = Expr.span();

	let Start = (Span.start as usize).min(Text.len());

	let End = (Span.end as usize).min(Text.len()).max(Start);

	Text[Start..End].trim().to_string()
}

/// A string literal's value, else the expression's trimmed source text.
fn Text_Value(Text:&str, Expr:&Expression<'_>) -> String {
	match Expr {
		Expression::StringLiteral(Lit) => {
			Lit.value
				.as_str()
				.map(str::to_string)
				.unwrap_or_else(|| Source_Text(Text, Expr))
		},

		_ => Source_Text(Text, Expr),
	}
}

/// A command value: a string literal's value, an identifier or static member
/// resolved through `Consts` when known, else the trimmed source text.
fn Command_Value(
	Text:&str,

	Expr:&Expression<'_>,

	Consts:&BBTreeMap<String, String>,
) -> String {
	match Expr {
		Expression::StringLiteral(Lit) => {
			Lit.value
				.as_str()
				.map(str::to_string)
				.unwrap_or_else(|| Source_Text(Text, Expr))
		},

		Expression::Identifier(Ident) => {
			Consts
				.get(Ident.name.as_str())
				.cloned()
				.unwrap_or_else(|| Source_Text(Text, Expr))
		},

		Expression::StaticMemberExpression(Member) => {
			let Span = Member.object.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			let Object = Text[Start..End].trim();

			Consts
				.get(&format!("{Object}.{}", Member.property.name.as_str()))
				.cloned()
				.unwrap_or_else(|| Source_Text(Text, Expr))
		},

		_ => Source_Text(Text, Expr),
	}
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
	let Command_Expr = Find_Property(Object, "command")?;

	let Command = Command_Value(Text, Command_Expr, Consts);

	if Command.is_empty() {
		return None;
	}

	let Group = Find_Property(Object, "group")
		.map(|Each| Text_Value(Text, Each))
		.unwrap_or_default();

	let When = Find_Property(Object, "when")
		.map(|Each| Text_Value(Text, Each))
		.unwrap_or_default();

	Some(Fields { Command, Group, When })
}

/// Collects menu item appends from anywhere in a module.
struct Collector<'a, 'c> {
	Text:&'a str,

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

		let Line = Line_Of(self.Text, Call.span.start);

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

		let Line = Line_Of(self.Text, Call.span.start);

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
				Find_Property(Entry, "item")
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
		if let Some(Name) = Last_Name(&It.callee) {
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
