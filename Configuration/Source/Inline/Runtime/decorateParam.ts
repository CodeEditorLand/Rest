/**
 * decorateParam - the classic TypeScript `__param`.
 *
 * Returns the thunk `_decorate` applies: the parameter's index is carried in the
 * closure, and the decorator receives it as the third argument.
 */

/** A decorator applied to one constructor or method parameter. */
type ParameterDecorator = (
	target: unknown,

	key: string | symbol | undefined,

	index: number,
) => void;

export default function _decorateParam(
	paramIndex: number,

	decorator: ParameterDecorator,
): (target: unknown, key?: string | symbol) => void {

	return function (target: unknown, key?: string | symbol): void {
		decorator(target, key, paramIndex);
	};
}
