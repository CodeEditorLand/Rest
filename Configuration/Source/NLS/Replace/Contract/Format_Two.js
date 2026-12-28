(m, o, a) => {

	const f = (s) =>
		a.length === 0
			? s
			: s.replace(/\{(\d+)\}/g, (x, r) => {
					let v = a[+r];

					return typeof v == "string"
						? v
						: typeof v == "number" ||
							  typeof v == "boolean" ||
							  v == null
							? v + ""
							: x;
				});

	return { original: f(o), value: f(m) };
};
