//! # Fact::Mine: unclaimed AST motifs, counted in the same single pass
//!
//! ## Contract
//!
//! - `Hit`: one motif occurrence in one module: `Motif` (callee name) and
//!   `Line`.
//! - `From(<Text>, &Program) -> Vec<Hit>`: every call expression whose callee
//!   is an identifier or member property, whose name is not noise and whose
//!   first argument is a string literal or object expression, with its line.
//! - `MUST` drop noise names (shorter than 5 chars, `_`/`$`-prefixed or listed
//!   in `Noise`) and calls that do not declare a string or object argument
//!   (mechanism: `Is_Noise`/`Declares`).
//! - Refuses a call whose callee is not an identifier or a member property with
//!   no motif (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - A motif is only a callee name and line; no argument or receiver text is
//!   recorded.
//! - Aggregation into `Mined` rows and promotion/ignore decisions belong to the
//!   scan and the store, not this module.
//!
//! Because: a motif no `FactKind` claims is a candidate fact kind, so the scan
//! counts them in the same single pass.

use oxc_ast::ast::{CallExpression, Expression};

use oxc_ast_visit::{Visit, walk};

use oxc_span::GetSpan;

/// One motif occurrence in one module.
pub struct Hit {

	/// The callee name of the call.
	pub Motif:String,

	/// The 1-based line of the call.
	pub Line:u32,
}

/// Common JavaScript/TypeScript member names and keywords: every file calls
/// them, so they say nothing about a feature's declaration surface.
const Noise:&[&str] = &[
	"add",

	"all",

	"and",

	"any",

	"apply",

	"bind",

	"call",

	"catch",

	"charAt",

	"concat",

	"delete",

	"endsWith",

	"entries",

	"every",

	"exec",

	"fill",

	"filter",

	"find",

	"findIndex",

	"flat",

	"flatMap",

	"forEach",

	"get",

	"has",

	"includes",

	"indexOf",

	"join",

	"keys",

	"lastIndexOf",

	"map",

	"match",

	"not",

	"or",

	"pop",

	"push",

	"reduce",

	"reduceRight",

	"replace",

	"replaceAll",

	"resolve",

	"reverse",

	"reject",

	"shift",

	"slice",

	"some",

	"sort",

	"splice",

	"split",

	"startsWith",

	"substr",

	"substring",

	"then",

	"test",

	"toFixed",

	"toJSON",

	"toLowerCase",

	"toString",

	"toUpperCase",

	"trim",

	"trimEnd",

	"trimStart",

	"unshift",

	"valueOf",

	"values",

	"String",

	"Number",

	"Boolean",

	"Array",

	"Object",

	"Promise",

	"Symbol",

	"Error",

	"Set",

	"Map",

	"JSON",

	"Math",

	"Date",

	"RegExp",

	"parseInt",

	"parseFloat",

	"isNaN",

	"isFinite",

	"require",

	"define",

	"console",

	"window",

	"document",

	"addEventListener",

	"removeEventListener",

	"dispatchEvent",

	"appendChild",

	"removeChild",

	"insertBefore",

	"replaceChild",

	"querySelector",

	"querySelectorAll",

	"getElementById",

	"getElementsByClassName",

	"setAttribute",

	"getAttribute",

	"removeAttribute",

	"createElement",

	"append",

	"prepend",

	"before",

	"after",

	"replaceWith",

	"focus",

	"blur",

	"click",

	"setTimeout",

	"clearTimeout",

	"setInterval",

	"clearInterval",

	"requestAnimationFrame",

	"cancelAnimationFrame",

	"affectsConfiguration",

	"getValue",

	"setValue",

	"updateValue",

	"hasValue",

	"fire",

	"emit",

	"listen",

	"once",

	"off",

	"dispose",

	"add",

	"delete",

	"clear",

	"has",

	"set",

	"get",

	"forEach",

	"entries",

	"keys",

	"values",

	"size",

	"localize",

	"localize2",

	"toggle",

	"register",

	"error",

	"trace",

	"warn",

	"info",

	"debug",

	"publicLog",

	"publicLog2",

	"publicLog3",

	"remove",

	"equals",

	"toAction",

	"action",

	"matches",

	"compare",

	"update",

	"reset",

	"close",

	"open",

	"start",

	"stop",

	"cancel",

	"finish",

	"run",

	"invoke",

	"execute",

	"emit",

	"fire",

	"report",

	"measure",

	"mark",

	"flush",

	"load",

	"save",

	"read",

	"write",

	"parse",

	"format",

	"render",

	"draw",

	"paint",

	"layout",

	"resize",

	"focus",

	"select",

	"contains",

	"openEditor",

	"stringify",

	"object",

	"executeCommand",

	"closest",

	"request",

	"setProperty",

	"getProperty",

	"query",

	"insert",

	"insertBefore",

	"dispose",

	"onDidChange",

	"onDidDispose",

	"create",

	"createHash",

	"createQuickPick",

	"createTerminal",

	"createKey",

	"createModel",

	"createById",

	"createSession",

	"createCommandUri",

	"createFileSystemProviderError",

	"createElement",

	"createTextNode",

	"createDocumentFragment",

	"createEvent",

	"createRange",

	"createComment",

	"createTreeWalker",

	"createNodeIterator",

	"createTouch",

	"createTouchList",

	"createExpression",

	"createNSResolver",
];

/// Whether a callee name is noise (too short, a builtin, a common member or a
/// private helper).
fn Is_Noise(Name:&str) -> bool {

	Name.len() < 5
		|| Name.starts_with('_')

		|| Name.starts_with('$')

		|| Noise.contains(&Name)
}

/// Collect the callee motifs of one parsed program.
pub fn From<'a>(Text:&'a str, Program:&oxc_ast::ast::Program<'a>) -> Vec<Hit> {

	let mut Collector = Collector { Out:Vec::new(), Text };

	Collector.visit_program(Program);

	Collector.Out
}

/// Collects call motifs from one program.
struct Collector<'a> {

	/// The full source text.
	Text:&'a str,

	/// The motifs collected so far.
	Out:Vec<Hit>,
}

impl<'a> Visit<'a> for Collector<'a> {

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		let Motif = match &It.callee {
			Expression::Identifier(One) => Some(One.name.to_string()),

			Expression::StaticMemberExpression(One) => {
				Some(One.property.name.to_string())
			},

			_ => None,
		};

		let Declares = matches!(
			It.arguments.first(),

			Some(oxc_ast::ast::Argument::StringLiteral(_))
				| Some(oxc_ast::ast::Argument::ObjectExpression(_))
		);

		match Motif.filter(|Name| !Is_Noise(Name) && Declares) {
			Some(Motif) => {
				let Start = (It.span.start as usize).min(self.Text.len());

				let Line = self.Text[..Start]
					.bytes()
					.filter(|Each| *Each == b'\n')
					.count() as u32
					+ 1;

				self.Out.push(Hit { Line, Motif });
			},

			None => {},
		}

		walk::walk_call_expression(self, It);
	}
}
