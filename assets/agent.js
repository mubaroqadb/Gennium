// What an AI agent sees and does on a page; see src/agent.rs. Runs apart from the scripts of the page, which cannot see or
// change it. Called as (this)(command, arguments); the value has to survive JSON.
(function (c, a) { const answer = (function () {
  const G = globalThis.genniumAgent || (globalThis.genniumAgent = { n: 0, el: new Map(), id: new WeakMap() });
  const ref = e => { let i = G.id.get(e); if (!i) { i = 'r' + ++G.n; G.id.set(e, i); G.el.set(i, new WeakRef(e)) } return i };
  const get = r => { const w = G.el.get(r), e = w && w.deref(); return e && e.isConnected ? e : null };
  const tidy = (s, n) => (s || '').replace(/\s+/g, ' ').trim().slice(0, n || 160);
  const tag = e => e.localName || '';
  const view = e => e.ownerDocument.defaultView || window;
  const seen = e => {
    if (e.checkVisibility && !e.checkVisibility({ visibilityProperty: true, opacityProperty: true })) return false;
    const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 || !!e.children.length;
  };
  // What only the user types.
  const secret = e => e.type === 'password' || /(^|\s)(cc-|one-time-code|current-password|new-password)/.test((e.getAttribute && e.getAttribute('autocomplete') || '').toLowerCase());
  const root = e => { const r = e.getRootNode(); return r.getElementById ? r : document };
  const name = e => {
    const by = (e.getAttribute('aria-labelledby') || '').split(/\s+/).map(i => i && root(e).getElementById(i)).filter(Boolean).map(x => x.textContent).join(' ');
    // The words of its label, without what is chosen or typed inside it.
    const words = l => [...l.childNodes].map(n => n === e || n.nodeType === 1 && /^(input|select|textarea|button)$/.test(tag(n)) ? '' : n.nodeType === 1 && n.contains(e) ? words(n) : n.textContent).join(' ');
    const label = e.labels && e.labels[0] && words(e.labels[0]);
    const own = /^(input|select|textarea)$/.test(tag(e)) ? (/^(submit|button|reset)$/.test(e.type) ? e.value : '') : e.innerText || e.textContent;
    const pic = e.querySelector && e.querySelector('img[alt],svg title');
    return tidy(e.getAttribute('aria-label') || by || label || e.getAttribute('alt') || own || e.title || e.placeholder || pic && (pic.alt || pic.textContent) || e.name);
  };
  const role = e => {
    const r = e.getAttribute('role'); if (r) return r;
    const t = tag(e);
    if (t === 'a') return e.href ? 'link' : '';
    if (t === 'input') return ({ checkbox: 'checkbox', radio: 'radio', submit: 'button', button: 'button', reset: 'button', image: 'button', range: 'slider', file: 'file', hidden: '' })[e.type] ?? 'field';
    return ({ button: 'button', textarea: 'field', select: 'list', summary: 'button', option: 'option', img: 'image', nav: 'navigation', main: 'main', header: 'header', footer: 'footer', form: 'form', table: 'table', dialog: 'dialog', video: 'video', audio: 'audio', iframe: 'frame' })[t] || (e.isContentEditable && !(e.parentElement && e.parentElement.isContentEditable) ? 'field' : '');
  };
  const usable = e => /^(link|button|checkbox|radio|field|list|slider|tab|menuitem|menuitemcheckbox|menuitemradio|switch|combobox|textbox|searchbox|option|treeitem)$/.test(role(e)) || e.onclick || e.getAttribute('onclick') || tag(e) === 'label' && e.control && !seen(e.control);
  const kids = e => e.shadowRoot ? [...e.shadowRoot.childNodes] : tag(e) === 'slot' ? (n => n.length ? n : [...e.childNodes])(e.assignedNodes()) : [...e.childNodes];
  const at = () => { let e = document.activeElement; while (e && e.shadowRoot && e.shadowRoot.activeElement) e = e.shadowRoot.activeElement; return e || document.body };

  const about = e => {
    const r = role(e), out = [];
    if (secret(e)) out.push('only the user fills this in');
    else if (/^(input|textarea)$/.test(tag(e)) && !/^(submit|button|reset|image|checkbox|radio|file)$/.test(e.type) && e.value) out.push('value: "' + tidy(e.value, 80) + '"');
    if (tag(e) === 'select') out.push('chosen: "' + tidy(e.selectedOptions[0] && e.selectedOptions[0].text, 60) + '", options: ' + [...e.options].slice(0, 30).map(o => '"' + tidy(o.text, 40) + '"').join(', '));
    if (e.checked || e.getAttribute('aria-checked') === 'true') out.push('checked');
    if (e.disabled || e.getAttribute('aria-disabled') === 'true') out.push('disabled');
    if (e.getAttribute('aria-expanded')) out.push(e.getAttribute('aria-expanded') === 'true' ? 'open' : 'closed');
    if (r === 'link') { try { const u = new URL(e.href); out.push(u.host === location.host ? u.pathname + u.search.slice(0, 60) : u.origin + u.pathname) } catch (_) {} }
    return out.length ? ' (' + out.join('; ') + ')' : '';
  };
  const outline = (top, only) => {
    const out = []; let long = 0, full = false;
    const put = (d, s) => { if (long > 60000) { full = true; return } const l = '  '.repeat(Math.min(d, 12)) + s; long += l.length + 1; out.push(l) };
    const walk = (n, d) => {
      if (full) return;
      if (n.nodeType === 3) { const t = tidy(n.data, 1200); if (t && !only) put(d, t); return }
      if (n.nodeType !== 1 || /^(script|style|noscript|template|head|svg|path)$/.test(tag(n)) || n.getAttribute('aria-hidden') === 'true' || !seen(n)) return;
      const r = role(n), h = /^h([1-6])$/.exec(tag(n));
      if (h) return only ? kids(n).forEach(k => walk(k, d)) : (put(d, '#'.repeat(+h[1]) + ' ' + name(n)), [...n.querySelectorAll('a[href],button')].forEach(k => walk(k, d + 1)));
      if (tag(n) === 'iframe') {
        let doc = null; try { doc = n.contentDocument } catch (_) {}
        if (doc && doc.body) { put(d, 'frame'); return walk(doc.body, d + 1) }
        return put(d, 'frame of another site: ' + tidy(n.src.split('?')[0], 100));
      }
      if (usable(n)) {
        put(d, (r || 'clickable') + ' "' + name(n) + '" [' + ref(n) + ']' + about(n));
        // Something usable inside a card that is usable as a whole.
        if (r !== 'list' && r !== 'field') [...n.querySelectorAll('a[href],button,input,select,textarea')].filter(k => k !== n).slice(0, 20).forEach(k => walk(k, d + 1));
        return;
      }
      if (r === 'image') { const t = name(n); if (t && !only) put(d, 'image "' + t + '"'); return }
      const block = /^(navigation|main|header|footer|form|table|dialog|alert|list|region|search)$/.test(r) && !only;
      // A paragraph is one line, unless there is something to use in it.
      if (!block && !only && /^(p|li|td|th|dt|dd|blockquote|pre|figcaption)$/.test(tag(n)) && !n.querySelector('a,button,input,select,textarea,p,li,table,iframe,h1,h2,h3,h4')) { const t = tidy(n.innerText, 1200); if (t) put(d, t); return }
      if (block) { put(d, r); d++ }
      // The words of a label are the name of its field already.
      kids(n).forEach(k => tag(n) === 'label' && n.control && k.nodeType === 3 || walk(k, d));
    };
    walk(top, 0);
    return out.join('\n') + (full ? '\nThe page is longer. Read a part of it with `ref`, or use `text`.' : '');
  };
  // A step that may send, buy, publish, or delete something.
  const heavy = e => {
    const f = e.form || e.closest('form'), l = name(e);
    const sends = f && (e.type === 'submit' || e.type === 'image' || tag(e) === 'button' && !e.getAttribute('type')) && ((f.getAttribute('method') || '').toLowerCase() === 'post' || f.querySelector('input[type=password],[autocomplete^=cc-]'));
    return !!sends || /(^|[^\p{L}])(pay|buy|purchase|order now|place order|checkout|transfer|send|publish|post|delete|remove|unsubscribe|subscribe|confirm|bayar|beli|pesan sekarang|kirim|terbitkan|hapus|setujui|konfirmasi|pagar|comprar|enviar|publicar|eliminar|borrar|payer|acheter|envoyer|publier|supprimer|kaufen|bezahlen|senden|veröffentlichen|löschen)([^\p{L}]|$)/iu.test(l) || /支付|付款|购买|購買|发送|發送|删除|刪除|発送|購入|送信|削除|결제|구매|보내기|삭제|دفع|شراء|إرسال|حذف|оплатить|купить|отправить|удалить/i.test(l);
  };
  const press = e => {
    e.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' });
    const r = e.getBoundingClientRect(), w = view(e), x = r.left + r.width / 2, y = r.top + r.height / 2;
    const o = { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, button: 0, view: w };
    e.dispatchEvent(new w.PointerEvent('pointerover', o)); e.dispatchEvent(new w.MouseEvent('mouseover', o));
    const go = e.dispatchEvent(new w.PointerEvent('pointerdown', { ...o, buttons: 1, isPrimary: true, pointerId: 1 })) && e.dispatchEvent(new w.MouseEvent('mousedown', { ...o, buttons: 1, detail: 1 }));
    if (go && e.focus) e.focus({ preventScroll: true });
    e.dispatchEvent(new w.PointerEvent('pointerup', { ...o, isPrimary: true, pointerId: 1 })); e.dispatchEvent(new w.MouseEvent('mouseup', { ...o, detail: 1 }));
    e.click();
  };
  const key = (e, k) => {
    const w = view(e), code = ({ Enter: 13, Escape: 27, Tab: 9, Backspace: 8, ' ': 32, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 })[k] || (k.length === 1 ? k.toUpperCase().charCodeAt(0) : 0);
    const o = { key: k, code: k.length === 1 ? 'Key' + k.toUpperCase() : k, keyCode: code, which: code, bubbles: true, cancelable: true, composed: true };
    const go = e.dispatchEvent(new w.KeyboardEvent('keydown', o)) && (k !== 'Enter' && k.length > 1 || e.dispatchEvent(new w.KeyboardEvent('keypress', o)));
    if (go) {
      if (k === 'Enter' && tag(e) === 'textarea') w.document.execCommand('insertText', false, '\n');
      else if (k === 'Enter' && tag(e) === 'input' && e.form) { const b = e.form.querySelector('[type=submit],button:not([type])'); b ? b.click() : e.form.requestSubmit() }
      else if ((k === 'Enter' || k === ' ') && /^(a|button|summary)$/.test(tag(e))) e.click();
      else if (k === 'Tab') { const all = [...document.querySelectorAll('a[href],button,input,select,textarea,[tabindex]')].filter(x => !x.disabled && x.tabIndex >= 0 && seen(x)); (all[all.indexOf(e) + 1] || all[0] || document.body).focus() }
      else if (k === 'Backspace') w.document.execCommand('delete');
      else if (k.length === 1 && (/^(input|textarea)$/.test(tag(e)) || e.isContentEditable)) w.document.execCommand('insertText', false, k);
    }
    e.dispatchEvent(new w.KeyboardEvent('keyup', o));
  };
  const gone = { error: 'There is no such element any more. Read the page again.' };

  if (c === 'state') return { url: location.href, title: tidy(document.title), busy: document.readyState === 'loading' };
  if (c === 'read') { const e = a.ref ? get(a.ref) : document.body; return e ? { text: outline(e, a.only === 'controls') || 'The page is empty.' } : gone }
  if (c === 'text') { const e = document.querySelector('main,article,[role=main]') || document.body; return { text: (e ? e.innerText : '').replace(/\n{3,}/g, '\n\n').slice(0, 60000) || 'The page has no text.' } }
  if (c === 'has') return { has: !!document.body && document.body.innerText.toLowerCase().includes(String(a.text).toLowerCase()) };
  if (c === 'look') {
    const e = c && a.ref ? get(a.ref) : at(); if (!e) return gone;
    const b = a.enter && e.form && e.form.querySelector('[type=submit],button:not([type])');
    return { name: name(b || e), secret: secret(e), heavy: a.enter ? !!b && heavy(b) || tag(e) !== 'input' && heavy(e) : heavy(e), off: !!e.disabled };
  }
  if (c === 'scroll') {
    if (/^r\d+$/.test(a.to)) { const e = get(a.to); if (!e) return gone; e.scrollIntoView({ block: 'center', behavior: 'instant' }) }
    else {
      const s = document.scrollingElement || document.body, t = { top: -1e9, bottom: 1e9, up: -innerHeight * .85, down: innerHeight * .85 }[a.to];
      if (t === undefined) return { error: 'Scroll to: down, up, top, bottom, or an element such as r12.' };
      const y = s.scrollTop; s.scrollBy({ top: t, behavior: 'instant' });
      if (s.scrollTop === y) { const m = [...document.querySelectorAll('*')].filter(e => e.scrollHeight > e.clientHeight + 40 && /auto|scroll/.test(getComputedStyle(e).overflowY)).sort((p, q) => q.clientHeight * q.clientWidth - p.clientHeight * p.clientWidth)[0]; if (m) m.scrollBy({ top: t, behavior: 'instant' }) }
    }
    const s = document.scrollingElement || document.body;
    return { text: 'Scrolled. ' + Math.round(100 * (s.scrollTop + innerHeight) / Math.max(s.scrollHeight, 1)) + '% of the page is above the lower edge.' };
  }
  if (c === 'click') { const e = get(a.ref); if (!e) return gone; if (e.disabled) return { error: 'This is disabled.' }; if (e.type === 'file') return { error: 'Only the user can choose files.' }; const n = name(e); press(e); return { text: 'Clicked "' + n + '".' } }
  if (c === 'fill') {
    const e = get(a.ref); if (!e) return gone;
    if (secret(e)) return { error: 'Only the user fills this in. Ask them to do it in the Gennium window.' };
    if (e.disabled || e.readOnly) return { error: 'This field cannot be changed.' };
    const w = view(e), t = String(a.text), fire = () => { e.dispatchEvent(new w.InputEvent('input', { bubbles: true, composed: true, data: t, inputType: 'insertText' })); e.dispatchEvent(new w.Event('change', { bubbles: true })) };
    e.scrollIntoView({ block: 'center', behavior: 'instant' }); e.focus({ preventScroll: true });
    if (tag(e) === 'select') {
      const l = t.trim().toLowerCase(), o = [...e.options].find(o => o.text.trim().toLowerCase() === l || o.value === t) || [...e.options].find(o => o.text.toLowerCase().includes(l));
      if (!o) return { error: 'There is no such option. The options are: ' + [...e.options].slice(0, 60).map(o => tidy(o.text, 60)).join(', ') };
      e.value = o.value; fire(); return { text: 'Chose "' + tidy(o.text) + '".' };
    }
    if (/^(checkbox|radio|submit|button|reset|image)$/.test(e.type)) return { error: 'Click this instead.' };
    if (e.isContentEditable) { const s = w.getSelection(); s.selectAllChildren(e); w.document.execCommand('insertText', false, t) }
    else if (/^(input|textarea)$/.test(tag(e))) { Object.getOwnPropertyDescriptor((tag(e) === 'input' ? w.HTMLInputElement : w.HTMLTextAreaElement).prototype, 'value').set.call(e, t); fire() }
    else return { error: 'This is not a field.' };
    if (a.enter) key(e, 'Enter');
    return { text: 'Filled in "' + name(e) + '".' };
  }
  if (c === 'key') { const e = at(); if (secret(e) && a.key.length === 1) return { error: 'Only the user fills this in.' }; key(e, a.key); return { text: 'Pressed ' + a.key + '.' } }
  return { error: 'Unknown command.' };
})();
  // Whose page this was, in case another one has opened in the meantime.
  answer.at = location.origin;
  return answer;
})
