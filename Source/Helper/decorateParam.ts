/**
 * decorateParam - the classic TypeScript `__param`.
 *
 * Returns the thunk `_decorate` applies: the parameter's index is carried in the
 * closure, and the decorator receives it as the third argument.
 */
export default function _decorateParam(paramIndex, decorator) {
	return function (target, key) {
		decorator(target, key, paramIndex);
	};
}
