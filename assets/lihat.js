// Tells the worker of the extension of Internet Download Manager whether this page is seen; see `idm.js`.
(() => {
  if (window.__genniumSeen) return;
  window.__genniumSeen = true;
  const say = () => { try { chrome.runtime.sendMessage({ gennium: 'seen', on: !document.hidden }).catch(() => {}); } catch {} };
  document.addEventListener('visibilitychange', say);
  addEventListener('pageshow', e => { if (e.persisted) say(); });
  say();
})();
