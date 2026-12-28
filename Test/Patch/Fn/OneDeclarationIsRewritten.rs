/// One declaration is replaced at its byte span.
#[test]
pub fn Fn() {

	assert_eq!(
		Patch::Fn::Fn(
			&"registerSingleton(Service, Old, Delayed);\n",

			&[Replace(27, 30, "Old", "New")],
		),

		Ok("registerSingleton(Service, New, Delayed);\n".to_string())
	);
}

use Syntactic::Text::Patch as Patch;

use crate::Support::Replace::Fn as Replace;
