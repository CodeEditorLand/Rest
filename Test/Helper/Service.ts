/**
 * # Element/Rest/Test/Helper/Service.ts: the decorated fixture the helper test compiles.
 *
 * ## Contract
 *
 * - `sealed(<Target>) -> <Target>`: class decorator that returns the class unchanged.
 * - `Inject() -> (<Target>, <Key>, <Index>) => <Target>`: parameter decorator factory whose decorator returns the target unchanged.
 * - `Instance`: a `Service` constructed with `1`, exposing `get() -> 1`.
 *
 * ## Limits
 *
 * - A fixture only: neither decorator changes what it decorates.
 * - Covers the two helpers Rest has to inline, a class decorator (`sealed`, needing `_decorate`) and a parameter decorator (`Inject`, needing `_decorateParam`).
 */

/** Class decorator that returns its target unchanged. */
function sealed(target: any): any {

	return target;
}

/** Parameter decorator factory whose decorator returns its target unchanged. */
function Inject(): any {

	return function (target: any, key: any, index: number): any {
		return target;
	};
}

/** The fixture class that carries both decorators. */
@sealed
class Service {

	/** Wrap one number. */
	constructor(@Inject() private readonly value: number) {}

	/** Return the wrapped number. */
	get(): number {
		return this.value;
	}
}

/** A `Service` constructed with `1`. */
export const Instance = new Service(1);
