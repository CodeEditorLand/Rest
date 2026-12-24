//! # Substitute::Infer::Match


/// Record one name's resolution, when it is not present.
pub(crate) fn Fn(Surface:&Surface, Side:&'static str, Name:&str, Gaps:&mut Vec<Gap>) {
	match Surface.Names.contains(Name) {
		true => {},

		false => {
			Gaps.push(Gap {
				Name:Name.to_string(),

				Resolution:match Surface.Opaque {
					true => Resolution::Unresolved,

					false => Resolution::Absent,
				},

				Side,
			});
		},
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
use crate::Substitute::Infer::Resolution::Enum as Resolution;
use crate::Substitute::Infer::Gap::Struct as Gap;
use crate::Substitute::Infer::Name::Fn as Name;
