/**
 * The decorated fixture the helper test compiles.
 *
 * It exercises both helpers Rest has to inline: a class decorator (`sealed`,
 * which needs `_decorate`) and a parameter decorator (`Inject`, which needs
 * `_decorateParam`). Between them they cover the two imports OXC emits and the
 * two definitions that have to replace them.
 */

function sealed(target: any): any {

	return target;
}

function Inject(): any {

	return function (target: any, key: any, index: number): any {
		return target;
	};
}

@sealed
class Service {

	constructor(@Inject() private readonly value: number) {}

	get(): number {
		return this.value;
	}
}

export const Instance = new Service(1);
