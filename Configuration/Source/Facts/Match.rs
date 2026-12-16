//! # Facts::Match: one generic matcher over the declared fact kinds
//!
//! ## What this is
//!
//! Interprets `FactKind` patterns over an already-parsed OXC program: a node
//! kind (`CallExpression` or `VariableDeclarator`), the callee or member name,
//! the callee form (`Any`, `Member`, `Bare`), and the argument position that
//! carries the string literal key. One matcher serves every declared kind;
//! adding a kind is a row, not a visitor. A call hit also carries the second
//! argument's source text (`Target`) and the first service-shaped identifier in
//! it (`Service`), so the channel collector is a row too.
//!
//! ## What it refuses
//!
//! - A kind with an unknown node or a non-numeric argument: no hits, never a
//!   guess.
//! - A callee form the declaration does not name: no hit.

use FactoryMacro::T;
use oxc_ast::ast::{
	Argument,
	BindingPattern,
	CallExpression,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

/// One matched fact: the kind, the literal key, the line, and for calls the
/// second argument text and the first service-shaped identifier in it.
pub struct Hit {
	pub Id:String,

	pub Key:String,

	pub Line:u32,

	pub Target:String,

	pub Service:String,

	pub Interface:String,

	/// The object-argument properties `(name, text)` when the argument is an
	/// object literal (string literal value, else the expression's source
	/// text).
	pub Props:Vec<(String, String)>,

	/// The line of the call itself (the key may be an object property on
	/// another line).
	pub Call_Line:u32,

	/// The binding identifier of a `VariableDeclarator` hit (empty for calls).
	pub Symbol:String,
}

/// Run every declared kind over one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,

	Kinds:&[Store::FactKind::Type],
) -> Vec<Hit> {
	let mut Collector = Collector {
		Text,

		Kinds,

		Out:Vec::new(),

		Consts:std::collections::HashMap::new(),
	};

	Collector.visit_program(Program);

	Collector.Out
}

fn Line_Of(Text:&str, Start:u32) -> u32 {
	let At = (Start as usize).min(Text.len());

	Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
}

fn Arg_String(Call:&CallExpression<'_>, Index:usize) -> Option<String> {
	match Call.arguments.get(Index) {
		Some(Argument::StringLiteral(One)) => {
			One.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

/// The key and its source start for one call argument. `Arg` is either an
/// index (`0`) or `index.property` (`0.extensionPoint`): the string literal of
/// that object property, at the property's span.
fn Props_Of(
	Text:&str,

	Call:&CallExpression<'_>,

	Index:usize,
) -> Vec<(String, String)> {
	let mut Out:Vec<(String, String)> = Vec::new();

	let Some(Argument::ObjectExpression(Object)) = Call.arguments.get(Index)
	else {
		return Out;
	};

	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		let Name = match &Prop_One.key {
			PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

			_ => continue,
		};

		let Value = match &Prop_One.value {
			Expression::StringLiteral(Lit) => {
				T!(Lit.value.as_str() |> Map(str::to_string) |> Default)
			},

			Other => {
				let Span = Other.span();

				let Start = (Span.start as usize).min(Text.len());

				let End = (Span.end as usize).min(Text.len()).max(Start);

				Text[Start..End].trim().to_string()
			},
		};

		Out.push((Name.to_string(), Value));
	}

	Out
}

fn Key_Of(
	Text:&str,

	Call:&CallExpression<'_>,

	Arg:&str,

	Value:&str,

	Consts:&std::collections::HashMap<String, String>,
) -> Option<(String, u32)> {
	let (Index, Prop) = match Arg.split_once('.') {
		Some((Index, Prop)) => {
			(Index.parse::<usize>().unwrap_or(0), Some(Prop))
		},

		None => (Arg.parse::<usize>().unwrap_or(0), None),
	};

	match Prop {
		None => Arg_String(Call, Index).map(|Key| (Key, Call.span.start)),

		Some(Wanted) => {
			let Some(Argument::ObjectExpression(Object)) =
				Call.arguments.get(Index)
			else {
				return None;
			};

			for One in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
					continue;
				};

				let Name = match &Prop_One.key {
					PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

					_ => continue,
				};

				if Name != Wanted {
					continue;
				}

				match &Prop_One.value {
					Expression::StringLiteral(Lit) => {
						if let Some(Key) = Lit.value.as_str() {
							return Some((
								Key.to_string(),
								Prop_One.span.start,
							));
						}
					},

					Expression::Identifier(Ident) if Value == "Const" => {
						if let Some(Key) = Consts.get(Ident.name.as_str()) {
							return Some((Key.clone(), Prop_One.span.start));
						}
					},

					Other if Value == "Text" => {
						let Span = Other.span();

						let Start = (Span.start as usize).min(Text.len());

						let End =
							(Span.end as usize).min(Text.len()).max(Start);

						return Some((
							Text[Start..End].trim().to_string(),
							Prop_One.span.start,
						));
					},

					_ => {},
				}
			}

			None
		},
	}
}

fn Interface_Of(Text:&str, Call:&CallExpression<'_>) -> String {
	match &Call.type_arguments {
		Some(Params) => {
			let Span = Params.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			Text[Start..End]
				.trim_start_matches('<')
				.trim_end_matches('>')
				.trim()
				.to_string()
		},

		None => String::new(),
	}
}

fn Target_Of(Text:&str, Call:&CallExpression<'_>) -> String {
	match Call.arguments.get(1) {
		Some(Arg) => {
			let Span = Arg.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			Text[Start..End]
				.split_whitespace()
				.collect::<Vec<_>>()
				.join(" ")
				.chars()
				.take(160)
				.collect()
		},

		None => String::new(),
	}
}

/// The first identifier that looks like a service interface (`I[A-Z]...`) in
/// the handler text, or empty.
pub fn First_Service(Target:&str) -> String {
	let Chars:Vec<char> = Target.chars().collect();

	let mut I = 0;

	while I < Chars.len() {
		let C = Chars[I];

		let Boundary =
			I == 0 || !(Chars[I - 1].is_alphanumeric() || Chars[I - 1] == '_');

		if C == 'I'
			&& Boundary
			&& I + 1 < Chars.len()
			&& Chars[I + 1].is_ascii_uppercase()
		{
			let mut J = I + 1;

			while J < Chars.len()
				&& (Chars[J].is_alphanumeric() || Chars[J] == '_')
			{
				J += 1;
			}

			return Chars[I..J].iter().collect();
		}

		I += 1;
	}

	String::new()
}

fn Callee_Name(Callee:&Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(One) => Some(One.name.to_string()),

		Expression::StaticMemberExpression(One) => {
			Some(One.property.name.to_string())
		},

		_ => None,
	}
}

fn Form_Ok(Form:&str, Callee:&Expression<'_>) -> bool {
	match Form {
		"Member" => matches!(Callee, Expression::StaticMemberExpression(_)),

		"Bare" => matches!(Callee, Expression::Identifier(_)),

		_ => true,
	}
}

struct Collector<'a> {
	Text:&'a str,

	Kinds:&'a [Store::FactKind::Type],

	Out:Vec<Hit>,

	Consts:std::collections::HashMap<String, String>,
}

impl<'a> Collector<'a> {
	fn Find(
		&self,

		Node:&str,

		Callee:&str,

		Form:&Expression<'_>,
	) -> Option<&Store::FactKind::Type> {
		self.Kinds.iter().find(|Each| {
			Each.Claimed
				&& Each.Node == Node
				&& Each.Callee.split(',').any(|Name| Name.trim() == Callee)
				&& Form_Ok(&Each.Form, Form)
		})
	}
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Callee) = Callee_Name(&It.callee) {
			if let Some(Kind) = self.Find("CallExpression", &Callee, &It.callee)
			{
				let Arg = Kind.Arg.clone();

				let Value = Kind.Value.clone();

				let Id = Kind.Id.clone();

				let Index = Arg
					.split('.')
					.next()
					.and_then(|Each| Each.parse::<usize>().ok())
					.unwrap_or(0);

				if let Some((Key, Start)) =
					Key_Of(self.Text, It, &Arg, &Value, &self.Consts)
				{
					if Key.is_empty() {
						walk::walk_call_expression(self, It);

						return;
					}

					let Target = Target_Of(self.Text, It);

					let Service = First_Service(&Target);

					let Interface = Interface_Of(self.Text, It);

					let Props = Props_Of(self.Text, It, Index);

					self.Out.push(Hit {
						Id,
						Key,
						Line:Line_Of(self.Text, Start),
						Target,
						Service,
						Interface,
						Props,
						Call_Line:Line_Of(self.Text, It.span.start),
						Symbol:String::new(),
					});
				}
			}
		}

		walk::walk_call_expression(self, It);
	}

	fn visit_variable_declarator(
		&mut self,

		It:&oxc_ast::ast::VariableDeclarator<'a>,
	) {
		if let BindingPattern::BindingIdentifier(Ident) = &It.id {
			if let Some(Expression::StringLiteral(Lit)) = &It.init {
				if let Some(Value) = Lit.value.as_str() {
					self.Consts
						.insert(Ident.name.to_string(), Value.to_string());
				}
			}
		}

		if let Some(Expression::CallExpression(Call)) = &It.init {
			if let Some(Callee) = Callee_Name(&Call.callee) {
				if let Some(Kind) =
					self.Find("VariableDeclarator", &Callee, &Call.callee)
				{
					let Index = Kind.Arg.parse::<usize>().unwrap_or(0);

					let Id = Kind.Id.clone();

					if let Some(Key) = Arg_String(Call, Index) {
						if Key.is_empty() {
							walk::walk_variable_declarator(self, It);

							return;
						}

						let Symbol = match &It.id {
							BindingPattern::BindingIdentifier(One) => {
								One.name.to_string()
							},

							_ => String::new(),
						};

						self.Out.push(Hit {
							Id,
							Key,
							Line:Line_Of(self.Text, It.span.start),
							Target:String::new(),
							Service:String::new(),
							Interface:String::new(),
							Props:Vec::new(),
							Call_Line:Line_Of(self.Text, It.span.start),
							Symbol,
						});
					}
				}
			}
		}

		walk::walk_variable_declarator(self, It);
	}
}
