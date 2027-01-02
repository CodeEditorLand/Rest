//! # Strip::CSSInline::Prefix: the root-relative URL prefix for a stylesheet inlined into the document

/// The root-relative URL prefix for a stylesheet inlined into the document.
///
/// `CSSInline` splices the stylesheet into a `<style>` element, so a relative
/// `url(...)` resolves against the document rather than the sheet's original
/// directory. The prefix names the compiled tree directory the sheet came
/// from under the application placement, so a rewritten URL keeps naming the
/// file it named before.
///
/// Returns `None` when the module path does not name a compiled tree module
/// (`vs/...` under an `out/` root), so the caller leaves the text unchanged.
pub(crate) fn Fn(FilePath: &str, Source: &str) -> Option<String> {
	let Module = Spatial::Path::Slash::Fn(FilePath);

	let Parent = std::path::Path::new(&Module).parent()?;

	// Resolve `.` and `..` lexically: a specifier may carry either, and the
	// URL path must name the final directory, not the path walked to it.
	let mut Parts: Vec<String> = Vec::new();

	for Component in Parent.join(Source).components() {
		match Component {
			std::path::Component::CurDir => {},

			std::path::Component::ParentDir => {
				Parts.pop();
			},

			std::path::Component::Normal(Each) => {
				Parts.push(Each.to_string_lossy().into_owned());
			},

			_ => {},
		}
	}

	// The compiled tree root is `out`; its modules live under `out/vs`.
	// A watched module may already be relative to that root (`vs/...`).
	let Start = Parts
		.windows(2)
		.position(|Each| Each[0] == "out" && Each[1] == "vs")
		.map(|Each| Each + 1)
		.or_else(|| {
			match Parts.first().map(String::as_str) {
				Some("vs") => Some(0),

				_ => None,
			}
		})?;

	let Relative = &Parts[Start..];

	let Directory = Relative[..Relative.len().saturating_sub(1)].join("/");

	let Application = crate::Rewrite::Contract::Witness::Fn().Application;

	Some(match Directory.is_empty() {
		true => Application.to_string(),

		false => format!("{Application}{Directory}/"),
	})
}
