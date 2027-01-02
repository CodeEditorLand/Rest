//! # Rewrite::Shapes::Webview::Apply::Patch_Sandbox_Element: gate the outer iframe's `element.sandbox.add(...)` call in `webviewElement.js` behind a Tauri-only runtime check, keeping the explanatory comment

/// Gate the outer iframe's `element.sandbox.add(...)` call in
/// `webviewElement.js` behind a Tauri-only runtime check, keeping the
/// explanatory comment.
///
/// WKWebView under Tauri refuses custom-protocol main-resource loads from
/// sandboxed iframes, so the sandbox tokens must stay off there. Browser unit
/// tests run without Tauri's globals and expect upstream's sandbox tokens, so
/// the call is wrapped in
/// `if (!(globalThis.__TAURI_INTERNALS__ || globalThis.__TAURI__)) { ... }`
/// instead of being deleted. The module is JavaScript, so the call is located
/// in the OXC AST (a call whose callee is `element.sandbox.add` and whose
/// arguments include `"allow-scripts"`) and the statement span is replaced
/// through `Patch`.
pub(crate) fn Fn(Text: &str) -> Step {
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

	let mut Finder = Finder { Found: None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

	let Some((Start, End)) = Finder.Found else {
		return Step::Refused(
			"webview sandbox strip (webviewElement.js): sandbox call anchor is absent"
				.to_string(),
		);
	};

	let Some(Expected) = Text.get(Start..End) else {
		return Step::Refused(
			"webview sandbox strip (webviewElement.js): sandbox call span is \
			 outside the module"
				.to_string(),
		);
	};

	let Replacement = format!(
		"{}\nif (!(globalThis.__TAURI_INTERNALS__ || globalThis.__TAURI__)) {{ {} }}",
		Sandbox_Comment(),
		Expected
	);

	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::PatchEdit {
			End,

			Expected: Expected.to_string(),

			Replacement,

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
	Found: Option<(usize, usize)>,
}

impl<'a> Visit<'a> for Finder {
	fn visit_expression_statement(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::ExpressionStatement<'a>,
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

fn Is_Sandbox_Add(Callee: &Expression) -> bool {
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

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, Expression},
			GetSpan,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Webview::{
	Contract::Marker_Sandbox::Const as Marker_Sandbox,
	Patch::Sandbox_Replacement::Comment as Sandbox_Comment,
	ServiceWorker::Step::ServiceWorkerStepEnum as Step,
};
