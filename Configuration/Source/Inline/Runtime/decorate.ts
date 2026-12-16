/**
 * decorate - the classic TypeScript `__decorate`.
 *
 * The call convention is OXC's, read off its own output:
 *
 *   Service = _decorate([sealed, _decorateParam(0, Inject())], Service);
 *
 * Two arguments at class level; three or four when applied to a member. The
 * arity decides the mode, which is why `arguments.length` is read rather than a
 * parameter being tested.
 */

/** A decorator applied to a class, a member, or a member's descriptor. */
type Decorator =
	| ((target: unknown) => unknown)

	| ((target: unknown, key: string | symbol) => unknown)

	| ((
			target: unknown,

			key: string | symbol,

			descriptor: PropertyDescriptor,
	  ) => unknown);

export default function _decorate(
	decorators: ReadonlyArray<Decorator | undefined>,

	target: unknown,

	key?: string | symbol,

	desc?: PropertyDescriptor | null,
): unknown {

	const Count = arguments.length;

	let Result: unknown =
		Count < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(
						target,

						key as string,
					))

				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(
			decorators as Decorator[],

			target as object,

			key as string,

			desc as PropertyDescriptor,
		);
	} else {
		let Applied: unknown;

		for (let Index = decorators.length - 1; Index >= 0; Index--) {
			const Each = decorators[Index];

			if (Each) {
				Applied =
					(Count < 3
						? (Each as (target: unknown) => unknown)(Result)
						: Count > 3
							? (
									Each as (
										target: unknown,

										key: string | symbol,

										descriptor: unknown,
									) => unknown
								)(target, key as string, Result)
							: (
									Each as (
										target: unknown,

										key: string | symbol,
									) => unknown
								)(
									target,

									key as string,
								)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(
			target,

			key as string,

			Result as PropertyDescriptor,
		);
	}

	return Result;
}
