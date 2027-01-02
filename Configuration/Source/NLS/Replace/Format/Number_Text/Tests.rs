//! # NLS::Replace::Format::Number_Text::Tests: JavaScript number formatting tests: exponents and special values

use super::Fn;

#[test]
fn exponent_magnitudes_render_like_javascript() {
	assert_eq!(Fn(1e21), Some("1e+21".to_string()));

	assert_eq!(Fn(1e-7), Some("1e-7".to_string()));

	assert_eq!(Fn(-1e21), Some("-1e+21".to_string()));

	assert_eq!(Fn(1.23e-7), Some("1.23e-7".to_string()));

	assert_eq!(Fn(2.5e22), Some("2.5e+22".to_string()));

	assert_eq!(Fn(1e-6), Some("0.000001".to_string()));

	assert_eq!(Fn(1e20), Some("100000000000000000000".to_string()));
}

#[test]
fn special_values_render_like_javascript() {
	assert_eq!(Fn(f64::NAN), Some("NaN".to_string()));

	assert_eq!(Fn(f64::INFINITY), Some("Infinity".to_string()));

	assert_eq!(Fn(f64::NEG_INFINITY), Some("-Infinity".to_string()));

	assert_eq!(Fn(0.0), Some("0".to_string()));

	assert_eq!(Fn(-0.0), Some("0".to_string()));

	assert_eq!(Fn(42.0), Some("42".to_string()));

	assert_eq!(Fn(1.5), Some("1.5".to_string()));
}
