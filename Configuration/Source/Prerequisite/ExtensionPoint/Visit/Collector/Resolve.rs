//! # Prerequisite::ExtensionPoint::Visit::Collector::Resolve: resolve pending registrations
//!
//! ## Contract
//!
//! - `Resolve(&mut self)`: resolves the parameter-indirected registrations
//!   through their call sites; an unresolved one increments `Unresolved`.
//!
//! ## Limits
//!
//! - A call site with an empty argument contributes no name.

impl VisitCollectorRow {

	/// Resolve the parameter-indirected registrations through their call sites.
	pub(crate) fn Resolve(&mut self) {
		for (Function, Index) in std::mem::take(&mut self.Pending) {
			let mut Resolved = false;

			match self.Calls.get(&Function) {
				Some(Calls) => {
					for Args in Calls {
						match Args.get(Index) {
							Some(Value) => {
								match !Value.is_empty() {
									true => {
										self.Names.insert(Value.clone());

										Resolved = true;
									},

									false => {},
								}
							},

							None => {},
						}
					}
				},

				None => {},
			}

			if !Resolved {
				self.Unresolved += 1;
			}
		}
	}
}

use super::VisitCollectorRow;
