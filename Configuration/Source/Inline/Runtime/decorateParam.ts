/**
 * # Element/Rest/Configuration/Source/Inline/Runtime/decorateParam.ts: the classic TypeScript `__param` helper.
 *
 * ## Contract
 *
 * - `_decorateParam(<Index>, <Decorator>) -> (<Target>, <Key>?) => void`: returns the thunk `_decorate` applies, calling `<Decorator>(<Target>, <Key>, <Index>)`.
 *
 * ## Limits
 *
 * - The thunk returns `void`; whatever `<Decorator>` returns is discarded.
 *
 * Because: the parameter's index is carried in the closure, and the decorator receives it as the third argument.
 */

/** A decorator applied to one constructor or method parameter. */
type ParameterDecorator = (
	target: unknown,

	key: string | symbol | undefined,

	index: number,
) => void;

/** Return the thunk that passes `<Index>` as the third argument to `<Decorator>`. */
export default function _decorateParam(
	paramIndex: number,

	decorator: ParameterDecorator,
): (target: unknown, key?: string | symbol) => void {

	return function (target: unknown, key?: string | symbol): void {
		decorator(target, key, paramIndex);
	};
}
