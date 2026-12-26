//! # Bundler::Match_Pattern: match an external pattern against a module specifier

/// Match an external pattern against a module specifier: `*` matches any run
/// of characters anywhere in the pattern; a pattern without `*` matches the
/// specifier itself and its package subpaths (`vscode` matches `vscode/foo`).
pub(super) fn Fn(Pattern:&str, Specifier:&str) -> bool {

	if Pattern.contains('*') {
		let Pattern:Vec<char> = Pattern.chars().collect();

		let Specifier:Vec<char> = Specifier.chars().collect();

		let (mut P, mut S) = (0usize, 0usize);

		let (mut Star, mut Mark) = (None::<usize>, 0usize);

		while S < Specifier.len() {
			match P < Pattern.len()

				&& (Pattern[P] == '?' || Pattern[P] == Specifier[S])

			{
				true => {
					P += 1;

					S += 1;
				},

				false => {
					match P < Pattern.len() && Pattern[P] == '*' {
						true => {
							Star = Some(P);

							Mark = S;

							P += 1;
						},

						false => {
							match Star {
								Some(At) => {
									P = At + 1;

									Mark += 1;

									S = Mark;
								},

								None => return false,
							}
						},
					}
				},
			}
		}

		while P < Pattern.len() && Pattern[P] == '*' {
			P += 1;
		}

		P == Pattern.len()
	} else {
		Specifier == Pattern
			|| Specifier
				.strip_prefix(Pattern)
				.map(|Rest| Rest.starts_with('/'))
				.unwrap_or(false)
	}
}
