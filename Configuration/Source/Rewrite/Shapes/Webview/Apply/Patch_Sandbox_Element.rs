//! # Rewrite::Shapes::Webview::Apply::Patch_Sandbox_Element

/// Strip the outer iframe's `element.sandbox.add(...)` call in
/// `webviewElement.js`, replacing the statement with the explanatory comment.
///
/// The module is JavaScript, so the call is located in the OXC AST (a call
/// whose callee is `element.sandbox.add` and whose arguments include
/// `"allow-scripts"`) and the statement span is replaced through `Patch`.
pub(crate) fn Fn(Text:&str) -> Step {
	if Text.contains(Marker_Sandbox) {
		return Step::Skipped;
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"webviewElement.js",
	);

	if Parsed.diagnostics.has_errors() {
		return Step::Refused(
			"webview sandbox strip (webviewElement.js): module does not parse"
				.to_string(),
		);
	}

	let mut Finder = Finder { Found:None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

	let Some((Start, End)) = Finder.Found else {
		return Step::Refused(
			"webview sandbox strip (webviewElement.js): sandbox call anchor is absent"
				.to_string(),
		);
	};

	let Comment = Sandbox_Comment().to_string();

	let Some(Expected) = Text.get(Start..End) else {
		return Step::Refused(
			"webview sandbox strip (webviewElement.js): sandbox call span is \
			 outside the module"
				.to_string(),
		);
	};

	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::Struct {
			End,

			Expected:Expected.to_string(),

			Replacement:Comment,

			Start,
		}],
	) {
		Ok(Next) => Step::Applied(Next),

		Err(Cause) => {
			Step::Refused(format!(
				"webview sandbox strip (webviewElement.js): patch was refused: \
			 {Cause:?}"
			))
		},
	}
}

struct Finder {
	Found:Option<(usize, usize)>,
}

impl<'a> Visit<'a> for Finder {
	fn visit_expression_statement(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::ExpressionStatement<'a>,
	) {
		if self.Found.is_none() {
			if let Expression::CallExpression(Call) = &It.expression {
				if Is_Sandbox_Add(&Call.callee)
					&& Call.arguments.iter().any(|Each| {
						matches!(
							Each,

							Argument::StringLiteral(Lit)
								if Lit.value.as_str() == Some("allow-scripts")
						)
					}) {
					self.Found =
						Some((It.span.start as usize, It.span.end as usize));
				}
			}
		}

		walk::walk_expression_statement(self, It);
	}
}

fn Is_Sandbox_Add(Callee:&Expression) -> bool {
	let Expression::StaticMemberExpression(Add) = Callee else {
		return false;
	};

	if Add.property.name.as_str() != "add" {
		return false;
	}

	let Expression::StaticMemberExpression(Sandbox) = &Add.object else {
		return false;
	};

	if Sandbox.property.name.as_str() != "sandbox" {
		return false;
	}

	matches!(
		&Sandbox.object,

		Expression::Identifier(Ident) if Ident.name.as_str() == "element"
	)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, Expression};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Patch,
	Rewrite::Shapes::Webview::{
		Contract::Marker_Sandbox::Const as Marker_Sandbox,
		Patch::Sandbox_Replacement::Comment as Sandbox_Comment,
		ServiceWorker::Step::Enum as Step,
	},
};
