// Only for the extension of Internet Download Manager, after `ekstensi.js`. The program draws its button over the
// video itself. For that it needs the window of the browser, and looks for it among the windows of the web engine, by
// the place and size that the extension tells. In WebView2 every tab is a window of its own there, as large as the
// page, and the window that the user sees belongs to Gennium. Here all tabs are in that one window. Gennium writes which
// it is and where the page lies in it; see `tell_idm`.
(() => {
  const c = globalThis.chrome, T = c?.tabs, W = c?.windows;
  if (self.document || !c?.runtime?.__gennium || !T?.query || !W?.getCurrent || !c.scripting) return;
  const ONE = 1, FILE = c.runtime.getURL('gennium-jendela.json');
  const place = () => fetch(FILE, { cache: 'no-store' }).then(r => r.json()).catch(() => null);
  const query = T.query, get = T.get, current = W.getCurrent;
  // The tab that is seen. 0: none, as on the pages of Gennium itself.
  let now = 0;
  const tab = t => t && { ...t, windowId: ONE, active: t.id === now, highlighted: t.id === now, selected: t.id === now };
  const seen = async () => (await get(now).catch(() => null)) || (await query({ active: true }))[0];
  const win = async () => {
    const [a, w, p] = await Promise.all([seen(), current(), place()]), [l, t, r, b] = p?.edge || [0, 0, 0, 0];
    return {
      id: ONE, type: 'normal', state: p?.state || 'normal', focused: true, incognito: false, alwaysOnTop: false,
      left: Math.round(w.left - l), top: Math.round(w.top - t),
      // The engine takes a moment for the size of a new window, but the tab in it has the right one.
      width: Math.round((a?.width || w.width) + l + r), height: Math.round((a?.height || w.height) + t + b),
    };
  };
  // The extension has to know where the page lies before it says where the video is. It asks half a second after the page
  // has changed its size, so the answer is made ready shortly before. What was asked first is answered first.
  let ready;
  const look = () => (ready = { at: Date.now(), win: win() }).win;
  const quick = () => (ready && Date.now() - ready.at < 1000 ? ready.win : look());
  let last = Promise.resolve();
  const put = (o, n, f) => {
    if (!o?.[n]) return;
    o[n] = (...a) => {
      const cb = typeof a[a.length - 1] === 'function' ? a.pop() : null, p = f(...a), due = last.then(() => p);
      last = due.catch(() => {});
      if (!cb) return due;
      due.then(v => cb(v), () => cb());
    };
  };
  put(W, 'getAll', async () => [await quick()]);
  for (const n of ['get', 'getCurrent', 'getLastFocused']) put(W, n, quick);
  put(T, 'query', async ({ active, highlighted, ...q } = {}) =>
    (await query(q)).map(tab).filter(t => [active, highlighted].every(on => on === undefined || on === t.active)));
  put(T, 'get', async id => tab(await get(id)));

  const on = (e, f) => {
    if (!e) return;
    const add = e.addListener.bind(e);
    e.addListener = (g, ...r) => add((...a) => f(g, ...a), ...r);
  };
  // The one window is there from the start and stays.
  for (const e of [W.onCreated, W.onRemoved]) if (e) e.addListener = () => {};
  on(W.onBoundsChanged, g => look().then(g));
  // The engine says nothing when a page is hidden, and calls a tab that opens behind the others active. The pages know.
  const told = [];
  const turn = id => {
    if (id === now) return;
    now = id;
    for (const g of told) g({ tabId: id, windowId: ONE });
  };
  T.onActivated.addListener = g => told.push(g);
  c.runtime.onMessage.addListener((x, from) => {
    if (x?.gennium !== 'seen' || !from.tab) return;
    if (x.on) turn(from.tab.id);
    else if (from.tab.id === now) turn(0);
  });
  const LOOK = 'gennium-lihat.js', S = c.scripting;
  S.registerContentScripts([{ id: 'gennium-lihat', js: [LOOK], matches: ['*://*/*'], runAt: 'document_start' }]).catch(() => {});
  query({}).then(l => l.forEach(t => S.executeScript({ target: { tabId: t.id }, files: [LOOK] }).catch(() => {})));
  on(W.onFocusChanged, (g, id) => g(id > 0 ? ONE : id));
  on(T.onUpdated, (g, id, i, t) => g(id, i, tab(t)));
  on(c.runtime.onConnect, (g, p) => {
    if (p.sender?.tab) p.sender.tab.windowId = ONE;
    p.onMessage.addListener(m => { if (m?.[0] === 30) setTimeout(look, 400); }); // the page has changed its size
    g(p);
  });

  // "MSG#n#6#2#flags:window:0:…" asks the program for the window. The 0 stands where it would be, had it been found.
  const ASK = /^(MSG#\d+#6#2#\d+:\d+):0:/;
  const fill = async d => {
    const text = typeof d === 'string';
    if (!text && !(d instanceof Blob)) return d;
    if (!ASK.test(text ? d : await d.slice(0, 80).text())) return d;
    const p = await place();
    if (!p?.window) return d;
    const s = (text ? d : await d.text()).replace(ASK, `$1:${p.window}:`);
    return text ? s : new Blob([s]);
  };
  // One after the other, as they were said.
  const line = say => { let said = Promise.resolve(); return d => { said = said.then(() => fill(d)).then(say).catch(() => {}); }; };
  self.WebSocket = class extends self.WebSocket {
    #say = line(d => super.send(d));
    send(d) { this.#say(d); }
  };
  const connect = c.runtime.connectNative?.bind(c.runtime);
  if (connect) {
    c.runtime.connectNative = n => {
      const p = connect(n);
      p.postMessage = line(p.postMessage.bind(p));
      return p;
    };
  }
})();
