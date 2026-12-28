/// A replacement edit.
pub fn Fn(
	Start:usize,

	End:usize,

	Expected:&str,

	Replacement:&str,
) -> Patch::Edit::Struct {

	Patch::Edit::Struct {
		End,

		Expected:Expected.to_string(),

		Replacement:Replacement.to_string(),

		Start,
	}
}

use Syntactic::Text::Patch as Patch;
