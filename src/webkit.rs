//! Scripts that Gennium adds to pages in WebKit, on macOS and Linux, and where downloads go.
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

/// Holds back the first address of a tab until the block lists are ready, so that no page opens without them. They are
/// compiled once for every version of the blocker, and until then a short list stands in, which is there in a moment; see
/// `rules::FIRST`.
#[derive(Default)]
pub struct Gate {
    left: Cell<usize>,
    waiting: RefCell<Vec<Box<dyn FnOnce()>>>,
}

impl Gate {
    pub fn close(&self, lists: usize) {
        self.left.set(lists);
    }
    pub fn pass(&self, f: impl FnOnce() + 'static) {
        if self.left.get() == 0 { f() } else { self.waiting.borrow_mut().push(Box::new(f)) }
    }
    /// One list is ready, or cannot be made.
    pub fn ready(&self) {
        self.left.set(self.left.get().saturating_sub(1));
        if self.left.get() == 0 {
            self.waiting.take().into_iter().for_each(|f| f());
        }
    }
}

/// The form that was sent last. When its connection breaks, the address alone is no use: the site would be asked without
/// what was filled in. The page that sent it is still there, so that one is shown again.
#[derive(Default)]
pub struct Form(RefCell<String>);

impl Form {
    /// A page is about to load. A site may pass a form on to another address, as a form or as an ordinary page.
    pub fn asked(&self, url: &str, method: &str) {
        if method != "GET" {
            self.0.replace(bare(url).into());
        } else if self.lost(url) {
            self.0.take();
        }
    }
    /// Whether the page that did not open was the answer to a form.
    pub fn lost(&self, url: &str) -> bool {
        !url.is_empty() && *self.0.borrow() == bare(url)
    }
}

/// An address without the place on the page, which is not sent to the site.
fn bare(url: &str) -> &str {
    url.split('#').next().unwrap_or(url)
}

/// Gives the shared scripts the message channel they know from WebView2, and reports what only the page can tell:
/// what is under a right click, links opened with the middle button, media being loaded, and whether the user touched the
/// page or typed.
pub const BRIDGE_JS: &str = r#"(()=>{if(window.__genniumHear)return;const ears=[],send=m=>webkit.messageHandlers.gennium.postMessage(JSON.stringify(m));
Object.defineProperty(window,'chrome',{value:{webview:{postMessage:send,addEventListener:(t,f)=>{if(t==='message')ears.push(f)}}}});
window.__genniumHear=d=>{for(const f of ears)try{f({data:d})}catch(e){console.error('Gennium:',e)}};
const link=e=>{for(const n of e.composedPath())if(n.tagName==='A'&&n.href)return n.href;return''};
addEventListener('contextmenu',e=>send({__gennium_under:1,link:link(e),text:String(getSelection()).trim().slice(0,2000),x:e.clientX,y:e.clientY}),true);
let felt=0;if(top===self)for(const t of ['pointerdown','keydown'])addEventListener(t,e=>{if(e.isTrusted&&e.key!=='Escape'&&Date.now()-felt>400){felt=Date.now();send({__gennium_touch:1})}},true);
addEventListener('auxclick',e=>{const l=e.isTrusted&&e.button===1?link(e):'';if(/^https?:/.test(l)){e.preventDefault();send({__gennium_open:l,front:e.shiftKey})}},true);
window.__genniumHears=1;addEventListener('input',e=>{if(e.isTrusted&&!window.__genniumTyped){window.__genniumTyped=1;if(top!==self)send({__gennium_typed:1})}},true);
const seen=new Set,media=u=>{if(/^https?:/.test(u)&&!seen.has(u)&&seen.size<200){seen.add(u);send({__gennium_media:u,ua:navigator.userAgent})}};
for(const t of ['loadedmetadata','playing'])document.addEventListener(t,e=>{if(e.target instanceof HTMLMediaElement)media(e.target.currentSrc)},true);
try{new PerformanceObserver(l=>{for(const e of l.getEntries())if(/\.m3u8([?#]|$)/i.test(e.name))media(e.name)}).observe({type:'resource',buffered:true})}catch{}
})();"#;

/// WebKit has no notifications for programs that embed it, so the page gets them from here.
pub const NOTE_JS: &str = r#"(()=>{if(top!==self||!isSecureContext||!webkit.messageHandlers.genniumNote)return;
const say=m=>webkit.messageHandlers.genniumNote.postMessage(JSON.stringify(m)),live=new Map,waits=[];let n=0,perm=__OK__.includes(location.origin)?'granted':'default';
class Notification extends EventTarget{#d;constructor(title,o){super();if(!arguments.length)throw new TypeError('1 argument required, but only 0 present.');o=o||{};
const s=v=>v===undefined||v===null?'':String(v),k=String(++n);this.#d={k,title:String(title),body:s(o.body),tag:s(o.tag),icon:s(o.icon),data:o.data===undefined?null:o.data,silent:!!o.silent};
this.onclick=this.onclose=this.onshow=this.onerror=null;
if(perm!=='granted'){queueMicrotask(()=>this.__tell('error'));return}
live.set(k,this);say({key:k,title:this.title,body:this.body,tag:this.tag,silent:this.silent})}
get title(){return this.#d.title}get body(){return this.#d.body}get tag(){return this.#d.tag}get icon(){return this.#d.icon}get data(){return this.#d.data}get silent(){return this.#d.silent}
close(){if(live.has(this.#d.k))say({shut:this.#d.k})}
__tell(t){const e=new Event(t);this.dispatchEvent(e);const f=this['on'+t];if(typeof f==='function')f.call(this,e)}
static get permission(){return perm}static get maxActions(){return 0}
static requestPermission(cb){const p=perm!=='default'?Promise.resolve(perm):new Promise(r=>{waits.push(r);if(waits.length===1)say({ask:1})});if(cb)p.then(cb);return p}}
Object.defineProperty(window,'Notification',{value:Notification,configurable:true,writable:true});
Object.defineProperty(window,'__genniumNote',{value:(k,what)=>{if(!k){perm=what;waits.splice(0).forEach(r=>r(perm));if(what==='denied')perm='default';return}
const o=live.get(k);if(!o)return;if(what!=='show')live.delete(k);o.__tell(what);if(what==='click')o.__tell('close')}});
const R=window.ServiceWorkerRegistration&&ServiceWorkerRegistration.prototype;
if(R){R.showNotification=function(t,o){if(perm!=='granted')return Promise.reject(new TypeError('No notification permission has been granted for this origin.'));new Notification(t,o);return Promise.resolve()};
R.getNotifications=function(f){return Promise.resolve([...live.values()].filter(x=>!f||!f.tag||x.tag===f.tag))}}
const Q=navigator.permissions;if(Q&&Q.query){const q=Q.query.bind(Q);Q.query=d=>d&&d.name==='notifications'?Promise.resolve(Object.assign(new EventTarget,{state:perm==='default'?'prompt':perm,name:'notifications',onchange:null})):q(d)}
})();"#;

/// Reports the names of classes and ids that turn up on a page, and hides those that belong to ads. The answer comes from
/// `rules::hide`, so that no page has to carry the whole list.
pub const HIDE_JS: &str = r#"(()=>{const ask=webkit.messageHandlers.genniumHide;if(!ask||!/^https?:$/.test(location.protocol))return;
const seen=new Set;let fresh=[],names=[],due=0,sheet;
const add=n=>{if(!seen.has(n)){seen.add(n);names.push(n)}},note=e=>{const i=e.id;if(typeof i==='string'&&i&&!/\s/.test(i))add('#'+i);for(const c of e.classList)add('.'+c)};
const look=async()=>{due=0;const now=new Set(fresh);fresh=[];
for(const n of now)if(n.isConnected&&!now.has(n.parentNode)){note(n);for(const e of n.querySelectorAll('[id],[class]'))note(e)}
const put=()=>{if(!document.adoptedStyleSheets.includes(sheet))document.adoptedStyleSheets=[...document.adoptedStyleSheets,sheet]};if(sheet)put();
if(!names.length)return;const l=names.join('\n');names=[];const r=await ask.postMessage(l).catch(()=>null);
if(r===null){eye.disconnect();fresh=[];return}if(!r)return;
if(!sheet){sheet=new CSSStyleSheet;put()}sheet.insertRule(r+'{display:none!important}',sheet.cssRules.length)};
const soon=()=>{if(!due)due=setTimeout(look,50)};
const eye=new MutationObserver(l=>{for(const m of l)for(const n of m.addedNodes)if(n.nodeType===1)fresh.push(n);if(fresh.length)soon()});
eye.observe(document,{childList:true,subtree:true});
addEventListener('load',()=>{if(document.documentElement){fresh.push(document.documentElement);soon()}},{once:true});
})();"#;

/// Whether the user would lose something with this page: a form they changed, or a text they are writing. Sites change
/// their own forms too, so without a key or click from the user the answer is no.
pub const TYPED_JS: &str = include_str!("../assets/typed.js");

/// Moves the largest playing video to a small window, or brings it back.
pub const PIP_JS: &str = r#"const all=[];const walk=d=>{all.push(...d.querySelectorAll('video'));for(const f of d.querySelectorAll('iframe'))try{if(f.contentDocument)walk(f.contentDocument)}catch{}};walk(document);
const mode='picture-in-picture',on=all.find(v=>v.webkitPresentationMode===mode);if(on){on.webkitSetPresentationMode('inline');return 'off'}
const size=v=>v.clientWidth*v.clientHeight,v=all.filter(v=>v.readyState>0).sort((a,b)=>(a.paused-b.paused)||size(b)-size(a))[0];if(!v)return 'none';
v.disablePictureInPicture=false;if(v.webkitSupportsPresentationMode&&v.webkitSupportsPresentationMode(mode)){v.webkitSetPresentationMode(mode);return 'on'}
try{await v.requestPictureInPicture();return 'on'}catch(e){return String(e)}"#;

/// Darkens a page without a dark mode: everything is inverted, and pictures and videos are turned back.
pub const NIGHT_JS: &str = r#"(on=>{const id='__gennium_night__',old=document.getElementById(id);if(!on){old&&old.remove();return}if(old)return;const s=document.createElement('style');s.id=id;
s.textContent='html{scrollbar-color:#8a8a8a #ededed;background:#fff!important;filter:invert(.93) hue-rotate(180deg)!important}img,video,canvas,iframe,embed,object,picture>*,svg image,[style*="background-image"],#__gennium_reader__{filter:invert(1) hue-rotate(180deg)!important}picture>img{filter:none!important}picture{filter:invert(1) hue-rotate(180deg)!important}';
(document.head||document.documentElement).appendChild(s)})"#;

/// Addresses of the site's logo, best first.
pub const LOGO_JS: &str = r#"(()=>{const l=[];for(const e of document.querySelectorAll('link[rel~="icon" i],link[rel^="apple-touch-icon" i]')){if(!/^https?:/.test(e.href)||/svg/.test(e.type)||/\.svg([?#]|$)/.test(e.href))continue;
const touch=/apple/i.test(e.rel),n=parseInt((e.getAttribute('sizes')||'').split('x')[0])||(touch?180:16);l.push([n>=32?n+(touch?1e4:0):2e4-n,e.href])}
l.sort((a,b)=>a[0]-b[0]);return[...new Set([...l.map(x=>x[1]),location.origin+'/favicon.ico'])].slice(0,4)})()"#;

/// A name without folders, and a place in `dir` where nothing is yet.
pub fn free_place(dir: &Path, name: &str) -> PathBuf {
    let name: String = name.chars().map(|c| if c == '/' || c == ':' || c.is_control() { '_' } else { c }).collect();
    let name = match name.trim().trim_start_matches('.') {
        "" => "unduhan",
        n => n,
    };
    let p = Path::new(name);
    let (stem, ext) = (p.file_stem().unwrap_or_default().to_string_lossy(), p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
    // File names hold at most 255 bytes.
    let mut stem: String = stem.into_owned();
    while stem.len() + ext.len() > 240 {
        stem.pop();
    }
    (0..10_000).map(|n| dir.join(if n == 0 { format!("{stem}{ext}") } else { format!("{stem} ({n}){ext}") })).find(|p| !p.exists()).unwrap_or_else(|| dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menunggu_daftar() {
        let (g, seen) = (Gate::default(), std::rc::Rc::new(Cell::new(0)));
        let go = |g: &Gate, n: i32| {
            let s = seen.clone();
            g.pass(move || s.set(s.get() * 10 + n));
        };
        go(&g, 1);
        g.close(2);
        go(&g, 2);
        go(&g, 3);
        g.ready();
        assert_eq!(seen.get(), 1);
        g.ready();
        assert_eq!(seen.get(), 123);
        go(&g, 4);
        g.ready();
        assert_eq!(seen.get(), 1234);
    }

    #[test]
    fn formulir_yang_hilang() {
        let f = Form::default();
        assert!(!f.lost("") && !f.lost("https://a.example/"));
        f.asked("https://a.example/kirim#isi", "POST");
        // A place on the same page, or a frame, while the form is on its way.
        f.asked("https://a.example/lain", "GET");
        assert!(f.lost("https://a.example/kirim") && !f.lost("https://a.example/lain"));
        // Passed on, as a form and then as a page.
        f.asked("https://b.example/kirim", "POST");
        assert!(f.lost("https://b.example/kirim") && !f.lost("https://a.example/kirim"));
        f.asked("https://b.example/selesai", "GET");
        assert!(!f.lost("https://b.example/selesai"));
        // The same address, typed by the user.
        f.asked("https://b.example/kirim", "GET");
        assert!(!f.lost("https://b.example/kirim"));
    }

    #[test]
    fn nama_berkas_unduhan() {
        let dir = std::env::temp_dir().join(format!("gennium-unduh-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(free_place(&dir, "a/b:c.tar.gz"), dir.join("a_b_c.tar.gz"));
        assert_eq!(free_place(&dir, "..").file_name().unwrap(), "unduhan");
        std::fs::write(dir.join("x.pdf"), "").unwrap();
        assert_eq!(free_place(&dir, "x.pdf"), dir.join("x (1).pdf"));
        assert!(free_place(&dir, &format!("{}.pdf", "é".repeat(400))).file_name().unwrap().len() <= 255);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
