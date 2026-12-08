/**
 * decorate - the classic TypeScript `__decorate`.
 *
 * The call convention is OXC's, read off its own output:
 *
 *   Service = _decorate([sealed, _decorateParam(0, Inject())], Service);
 *
 * Two arguments at class level; three or four when applied to a member.
 */
export default function _decorate(decorators, target, key, desc) {
	var c = arguments.length,
		r =
			c < 3
				? target
				: desc === null
					? (desc = Object.getOwnPropertyDescriptor(target, key))
					: desc,
		d;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		r = Reflect.decorate(decorators, target, key, desc);
	} else {
		for (var i = decorators.length - 1; i >= 0; i--) {
			if ((d = decorators[i])) {
				r =
					(c < 3
						? d(r)
						: c > 3
							? d(target, key, r)
							: d(target, key)) || r;
			}
		}
	}

	return (c > 3 && r && Object.defineProperty(target, key, r), r);
}
