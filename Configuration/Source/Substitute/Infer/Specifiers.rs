//! # Substitute::Infer::Specifiers: record one specifier list, split by export kind

/// Record one specifier list, split by export kind.
pub(crate) fn Fn(
	Each: &[Syntactic::TypeScript::Oxc::Ast::ast::ExportSpecifier],

	Kind: ImportOrExportKind,

	Surface: &mut Surface,
) {
	for Specifier in Each {
		let Name = Name(&Specifier.exported);

		match Kind == ImportOrExportKind::Type
			|| Specifier.export_kind == ImportOrExportKind::Type
		{
			true => {
				Surface.Types.insert(Name);
			},

			false => {
				Surface.Names.insert(Name);
			},
		}
	}
}

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{Declaration, ImportOrExportKind, ModuleExportName, Statement},
};

use crate::Substitute::{
	Infer::{Name::Fn as Name, Surface::InferSurface as Surface},
	Type,
};
