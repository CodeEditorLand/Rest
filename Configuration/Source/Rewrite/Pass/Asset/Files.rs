//! # Rewrite::Pass::Asset::Files

/// Rewrite `network.js` under `Root` so extension assets load from the https
/// dev origin instead of `vscode-file://`.
///
/// The anchor is the OXC `IfStatement` whose test starts with
/// `uri.scheme === Schemas.file` inside an `&&`; the origin guard is inserted
/// immediately before that statement through `Patch`. No literal source-text
/// anchor or `str::replacen` is used.
pub fn Fn(Root:&Path, Skip:bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/base/common/network.js");

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		&Text,
		"vs/base/common/network.js",
	);

	if Parsed.diagnostics.has_errors() {
		println!(
			"warn\tasset: {} does not parse; extension assets were not \
			 rebound to the https origin",
			Path.display()
		);

		return Report { Written:Vec::new(), Unchanged:1 };
	}

	let mut Finder = Finder { Found:None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

	let Some(Start) = Finder.Found else {
		println!(
			"warn\tasset: {} does not carry the vscode-file conversion anchor; \
			 extension assets were not rebound to the https origin",
			Path.display()
		);

		return Report { Written:Vec::new(), Unchanged:1 };
	};

	// The guard is inserted at the `if` keyword. The existing indentation
	// before that keyword prefixes the first inserted line; every following
	// line carries its own tabs and the guard ends with the `if`'s tabs, so
	// the original statement keeps its indentation.
	let Guard = format!(
		r#"{Marker}
		// Extension fonts/icons/styles must use the page's HTTP(S) origin:
		// WebKit blocks `vscode-file://` as mixed content on HTTPS, while
		// Chromium/WebView2 blocks custom-scheme fonts as non-CORS requests.
		if ((uri.scheme === Schemas.file || uri.scheme === Schemas.vscodeFileResource) && typeof globalThis.location === "object" && globalThis.location && /^https?:$/.test(globalThis.location.protocol)) {{
			const __LandPath = uri.path.replace(/\\/g, "/");
			const __LandExtensionAt = __LandPath.indexOf("{Tree}");
			if (__LandExtensionAt >= 0) {{
				return URI.parse(globalThis.location.origin + "{Mount}" + __LandPath.slice(__LandExtensionAt + "{Tree}".length));
			}}
			const __LandStaticAt = __LandPath.indexOf("{Mount}");
			if (__LandStaticAt >= 0) {{
				return URI.parse(globalThis.location.origin + __LandPath.slice(__LandStaticAt));
			}}
			if (globalThis.location.protocol === "https:") {{
				const __LandUserAt = __LandPath.indexOf("{User}");
				if (__LandUserAt >= 0) {{
					return URI.parse(globalThis.location.origin + "{UserMount}" + __LandPath.slice(__LandUserAt + "{User}".length));
				}}
			}}
		}}
		"#,
		Marker = Marker,
		Tree = Tree,
		Mount = Mount,
		User = User,
		UserMount = UserMount,
	);

	let Ok(Next) = Patch::Fn::Fn(
		&Text,
		&[Patch::Edit::Struct {
			End:Start,

			Expected:String::new(),

			Replacement:Guard,

			Start,
		}],
	) else {
		return Report::default();
	};

	if std::fs::write(&Path, Next).is_ok() {
		Report { Written:vec![Path], Unchanged:0 }
	} else {
		Report::default()
	}
}

struct Finder {
	Found:Option<usize>,
}

impl<'a> Visit<'a> for Finder {
	fn visit_if_statement(&mut self, It:&Syntactic::TypeScript::Oxc::Ast::ast::IfStatement<'a>) {
		if self.Found.is_none() && Is_File_Scheme_Test(&It.test) {
			self.Found = Some(It.span.start as usize);
		}

		walk::walk_if_statement(self, It);
	}
}

fn Is_File_Scheme_Test(Expr:&Expression) -> bool {
	let Expression::LogicalExpression(Logical) = Expr else {
		return false;
	};

	if Logical.operator != LogicalOperator::And {
		return false;
	}

	let Expression::BinaryExpression(Binary) = &Logical.left else {
		return false;
	};

	if Binary.operator != BinaryOperator::StrictEquality {
		return false;
	}

	Member_Is(&Binary.left, "uri", "scheme")
		&& Member_Is(&Binary.right, "Schemas", "file")
}

fn Member_Is(Expr:&Expression, Object:&str, Property:&str) -> bool {
	let Expression::StaticMemberExpression(Member) = Expr else {
		return false;
	};

	let Expression::Identifier(Ident) = &Member.object else {
		return false;
	};

	Ident.name.as_str() == Object && Member.property.name.as_str() == Property
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, IfStatement};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;
use Syntactic::TypeScript::Oxc::Syntax::operator::{BinaryOperator, LogicalOperator};

use crate::{
	Patch,
	Rewrite::Pass::Asset::{
		Marker::Const as Marker,
		Mount::Const as Mount,
		Report::Struct as Report,
		Tree::Const as Tree,
		User::Const as User,
		UserMount::Const as UserMount,
	},
};
