// The file for this computer, and what this page weighs. Nothing is sent and nothing is stored.
document.addEventListener('DOMContentLoaded', () => {
	const all = (what) => document.querySelectorAll(what);
	const agent = navigator.userAgent;
	const system = /Windows/.test(agent) ? 'windows' : /Linux|X11/.test(agent) && !/Android/.test(agent) ? 'linux' : 'mac';
	all('[data-for]').forEach((a) => { a.hidden = a.dataset.for !== system; });
	all('[data-not]').forEach((a) => { a.hidden = a.dataset.not === system; });

	all('[data-copy]').forEach((b) => b.addEventListener('click', async () => {
		const code = b.previousElementSibling;
		try {
			await navigator.clipboard.writeText(code.textContent);
			const before = b.textContent;
			b.textContent = b.dataset.done;
			setTimeout(() => { b.textContent = before; }, 2000);
		} catch {
			getSelection().selectAllChildren(code);
		}
	}));

	// The same estimate as in Gennium: 0.3 kWh for a gigabyte, at 494 g of CO2 for a kWh.
	const meter = document.querySelector('.meter');
	const weigh = () => {
		const bytes = [...performance.getEntriesByType('navigation'), ...performance.getEntriesByType('resource')].reduce((n, e) => n + (e.transferSize || 0), 0);
		if (!bytes) return;
		const say = (n, unit, digits) => new Intl.NumberFormat(document.documentElement.lang, { maximumSignificantDigits: digits }).format(n) + ' ' + unit;
		const values = [say(Math.round(bytes / 1000), 'KB', 6), say(bytes / 1e9 * 0.3 * 494, 'g', 1)];
		meter.lastElementChild.textContent = meter.dataset.text.replace(/\{\}/g, () => values.shift());
		meter.hidden = false;
	};
	addEventListener('load', () => setTimeout(weigh, 300));
	new PerformanceObserver(weigh).observe({ type: 'resource' });
});
