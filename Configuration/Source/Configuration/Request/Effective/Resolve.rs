//! # Configuration::Request::Effective::Resolve: one setting with its origin
//!
//! ## Contract
//!
//! - `Resolve(Declared, Product, Fallback) -> Effective`: answers one setting
//!   with its origin - `Declared` when the product choice equals the declared
//!   value ignoring ASCII case, `Inherited` when only the declaration states
//!   it, `Override` otherwise.
//!
//! ## Limits
//!
//! - Case comparison is ASCII-only.

/// Resolve one setting against the declared value, a product choice and a
/// fallback when neither exists.
pub fn Fn(
	Declared: Option<String>,

	Product: Option<String>,

	Fallback: &str,
) -> Effective {
	match (Product, Declared) {
		(Some(Chosen), Some(Upstream)) => {
			match Chosen.eq_ignore_ascii_case(&Upstream) {
				true => {
					Effective {
						Declared: Some(Upstream),

						Origin: Origin::Declared,

						Value: Chosen,
					}
				},

				false => {
					Effective {
						Declared: Some(Upstream),

						Origin: Origin::Override,

						Value: Chosen,
					}
				},
			}
		},

		(Some(Chosen), None) => {
			Effective {
				Declared: None,

				Origin: Origin::Override,

				Value: Chosen,
			}
		},

		(None, Some(Upstream)) => {
			Effective {
				Declared: Some(Upstream.clone()),

				Origin: Origin::Inherited,

				Value: Upstream,
			}
		},

		(None, None) => {
			Effective {
				Declared: None,

				Origin: Origin::Override,

				Value: Fallback.to_string(),
			}
		},
	}
}

use super::Model::{
	Effective::ModelEffective as Effective,
	Origin::ModelOriginEnum as Origin,
};
