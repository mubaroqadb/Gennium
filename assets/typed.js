(()=>{if(window.__genniumHears&&!window.__genniumTyped)return false;for(const e of document.querySelectorAll('input,textarea,select')){const t=e.type;if(/^(hidden|button|submit|reset|image)$/.test(t))continue;
if(e.options?[...e.options].some(o=>o.selected!==o.defaultSelected):t==='checkbox'||t==='radio'?e.checked!==e.defaultChecked:e.value&&e.value!==e.defaultValue)return true}
for(const e of document.querySelectorAll('[contenteditable]:not([contenteditable="false"])'))if(e.textContent.trim())return true;return document.designMode==='on'})()
