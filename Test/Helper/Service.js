function _decorateParam(paramIndex, decorator) {
	return function (target, key) {
		decorator(target, key, paramIndex);
	};
}

function _decorate(decorators, target, key, desc) {
	const Count = arguments.length;

	let Result =
		Count < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(
						target,

						key,
					))
				: desc;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {
		Result = Reflect.decorate(
			decorators,

			target,

			key,

			desc,
		);
	} else {
		let Applied;

		for (let Index = decorators.length - 1; Index >= 0; Index--) {
			const Each = decorators[Index];

			if (Each) {
				Applied =
					(Count < 3
						? Each(Result)
						: Count > 3
							? Each(target, key, Result)
							: Each(
									target,

									key,
								)) || Result;
			}
		}

		Result = Applied;
	}

	if (Count > 3 && Result) {
		Object.defineProperty(
			target,

			key,

			Result,
		);
	}

	return Result;
}

function sealed(target) {
	return target;
}

function Inject() {
	return function (target, key, index) {
		return target;
	};
}

let Service = class Service {
	constructor(value) {
		this.value = value;
	}

	get() {
		return this.value;
	}
};

Service = _decorate([sealed, _decorateParam(0, Inject())], Service);

export const Instance = new Service(1);
