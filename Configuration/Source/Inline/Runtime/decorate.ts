/**
 * # Element/Rest/Configuration/Source/Inline/Runtime/decorate.ts: the classic TypeScript `__decorate` helper.
 *
 * ## Contract
 *
 * - `_decorate(<Decorators>, <Target>, <Key>?, <Descriptor>?) -> <Result>`: applies `<Decorators>` last to first and returns the decorated value.
 * - MUST choose the mode from `arguments.length`: fewer than three arguments decorates a class, three decorates a member, four decorates a member with a descriptor.
 * - MUST use `Reflect.decorate` when it is a function, and the manual loop otherwise.
 * - MUST apply a member descriptor back to `<Target>` with `Object.defineProperty` when four arguments were passed and the result is truthy.
 *
 * ## Limits
 *
 * - Expects OXC's call convention: `Service = _decorate([sealed, _decorateParam(0, Inject())], Service);`.
 * - A `null` descriptor is read from `<Target>` by `<Key>`; a missing one is not synthesized.
 *
 * Because: the arity decides the mode, which is why `arguments.length` is read rather than a parameter being tested.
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

/** Apply `<Decorators>` to `<Target>` and return the decorated value. */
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
