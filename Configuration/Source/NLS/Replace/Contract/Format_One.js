(m, a) =>
	a.length === 0
		? m
		: m.replace(/\{(\d+)\}/g, (x, r) => {
				let v = a[+r];

				return typeof v == "string"
					? v
					: typeof v == "number" || typeof v == "boolean" || v == null
						? v + ""
						: x;
			});
