//! # Rewrite::Pass::Asset::Files: rewrite `network.js` under `Root` so extension assets load from the https dev origin instead of `vscode-file://`

/// Rewrite `network.js` under `Root` so extension assets load from the https
/// dev origin instead of `vscode-file://`.
///
/// The anchor is the OXC `IfStatement` whose test starts with
/// `uri.scheme === Schemas.file` inside an `&&`; the origin guard is inserted
/// immediately before that statement through `Patch`. No literal source-text
/// anchor or `str::replacen` is used.
pub fn Fn(Root: &Path, Skip: bool) -> Report {
	if Skip {
		return Report::default();
	}

	let Path = Root.join("vs/base/common/network.js");

	let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
		return Report::default();
	};

	if Text.contains(Marker) {
		return Report { Unchanged: 1, ..Report::default() };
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

		return Report { Unchanged: 1, ..Report::default() };
	}

	let mut Finder = Finder { Found: None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Finder);

	let Some(Start) = Finder.Found else {
		println!(
			"warn\tasset: {} does not carry the vscode-file conversion anchor; \
			 extension assets were not rebound to the https origin",
			Path.display()
		);

		return Report { Unchanged: 1, ..Report::default() };
	};

	// The guard is inserted at the `if` keyword. The existing indentation
	// before that keyword prefixes the first inserted line; every following
	// line carries its own tabs and the guard ends with the `if`'s tabs, so
	// the original statement keeps its indentation. The JavaScript source is
	// the sibling `AssetOrigin.js`; only its build-time mount placeholders are
	// substituted here.
	let Guard = format!(
		"{}\n\t\t",
		include_str!("AssetOrigin.js")
			.replace("__LAND_ASSET_MARKER__", Marker)
			.replace("__LAND_ASSET_TREE__", Tree)
			.replace("__LAND_ASSET_MOUNT__", Mount)
			.replace("__LAND_ASSET_USER_MOUNT__", UserMount)
			.replace("__LAND_ASSET_USER__", User)
			.trim_end(),
	);

	let Ok(Next) = Patch::Fn::Fn(
		&Text,
		&[Patch::Edit::PatchEdit {
			End: Start,

			Expected: String::new(),

			Replacement: Guard,

			Start,
		}],
	) else {
		return Report::default();
	};

	match Hosted::File::Writes::WriteChanged::Fn(&Path, &Next) {
		Ok(true) => {
			let _ = Hosted::Scan::Cache::Invalidate_Any(&Path);

			Report { Written: vec![Path], Unchanged: 0, Refused: Vec::new() }
		},

		Ok(false) => Report { Unchanged: 1, ..Report::default() },

		Err(Cause) => {
			Report {
				Refused: vec![format!("{}: {Cause}", Path.display())],
				..Report::default()
			}
		},
	}
}

struct Finder {
	Found: Option<usize>,
}

impl<'a> Visit<'a> for Finder {
	fn visit_if_statement(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::IfStatement<'a>,
	) {
		if self.Found.is_none() && Is_File_Scheme_Test(&It.test) {
			self.Found = Some(It.span.start as usize);
		}

		walk::walk_if_statement(self, It);
	}
}

fn Is_File_Scheme_Test(Expr: &Expression) -> bool {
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

fn Member_Is(Expr: &Expression, Object: &str, Property: &str) -> bool {
	let Expression::StaticMemberExpression(Member) = Expr else {
		return false;
	};

	let Expression::Identifier(Ident) = &Member.object else {
		return false;
	};

	Ident.name.as_str() == Object && Member.property.name.as_str() == Property
}

use std::path::{Path, PathBuf};

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Expression, IfStatement},
			GetSpan,
			Syntax::operator::{BinaryOperator, LogicalOperator},
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Pass::Asset::{
	Marker::Const as Marker,
	Mount::Const as Mount,
	Report::AssetReportRow as Report,
	Tree::Const as Tree,
	User::Const as User,
	UserMount::Const as UserMount,
};
