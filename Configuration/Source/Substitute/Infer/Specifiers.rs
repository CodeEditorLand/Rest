//! # Substitute::Infer::Specifiers


/// Record one specifier list, split by export kind.
pub(crate) fn Fn(
	Each:&[oxc_ast::ast::ExportSpecifier],

	Kind:ImportOrExportKind,

	Surface:&mut Surface,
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
use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;
use crate::Substitute::Infer::Surface::Struct as Surface;
use crate::Substitute::Infer::Name::Fn as Name;
