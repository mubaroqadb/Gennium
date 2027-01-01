#!/usr/bin/env python3
"""The website: python3 tools/site.py [FOLDER]  (dist/site when nothing is named)

One page per language, made from the README files, so that every text has one home. Only the few words in WORDS exist here
alone. The page loads nothing from other servers and stores nothing on the computer of its visitor.
"""
import html, json, os, re, shutil, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = "https://github.com/mubaroqadb/Gennium"
HOME = "https://mubaroqadb.github.io/Gennium/"
RTL = {"ar", "he"}
# Name of the language; the button; what this page has loaded; copying a line.
WORDS = {
    "en": ("English", "Download for {}", "This page loaded {}, which stands for {} of CO₂", "Copy", "Copied"),
    "es": ("Español", "Descargar para {}", "Esta página ha cargado {}, que equivalen a {} de CO₂", "Copiar", "Copiado"),
    "pt-BR": ("Português", "Baixar para {}", "Esta página carregou {}, o que equivale a {} de CO₂", "Copiar", "Copiado"),
    "de": ("Deutsch", "Für {} herunterladen", "Diese Seite hat {} geladen, das entspricht {} CO₂", "Kopieren", "Kopiert"),
    "fr": ("Français", "Télécharger pour {}", "Cette page a chargé {}, soit {} de CO₂", "Copier", "Copié"),
    "it": ("Italiano", "Scarica per {}", "Questa pagina ha caricato {}, pari a {} di CO₂", "Copia", "Copiato"),
    "nl": ("Nederlands", "Downloaden voor {}", "Deze pagina heeft {} geladen, dat staat voor {} CO₂", "Kopiëren", "Gekopieerd"),
    "pl": ("Polski", "Pobierz na {}", "Ta strona pobrała {}, co odpowiada {} CO₂", "Kopiuj", "Skopiowano"),
    "cs": ("Čeština", "Stáhnout pro {}", "Tato stránka načetla {}, což odpovídá {} CO₂", "Kopírovat", "Zkopírováno"),
    "hu": ("Magyar", "Letöltés erre: {}", "Ez az oldal {} adatot töltött be, ami {} CO₂-nak felel meg", "Másolás", "Másolva"),
    "tr": ("Türkçe", "{} için indir", "Bu sayfa {} yükledi; bu {} CO₂ demektir", "Kopyala", "Kopyalandı"),
    "ru": ("Русский", "Скачать для {}", "Эта страница загрузила {}, это соответствует {} CO₂", "Копировать", "Скопировано"),
    "id": ("Bahasa Indonesia", "Unduh untuk {}", "Halaman ini memuat {}, setara dengan {} CO₂", "Salin", "Tersalin"),
    "ms": ("Bahasa Melayu", "Muat turun untuk {}", "Halaman ini memuatkan {}, bersamaan dengan {} CO₂", "Salin", "Disalin"),
    "vi": ("Tiếng Việt", "Tải về cho {}", "Trang này đã tải {}, tương ứng với {} CO₂", "Sao chép", "Đã sao chép"),
    "zh-CN": ("简体中文", "下载 {} 版", "此页面加载了 {}，相当于 {} CO₂", "复制", "已复制"),
    "zh-TW": ("繁體中文", "下載 {} 版", "此頁面載入了 {}，相當於 {} CO₂", "複製", "已複製"),
    "ja": ("日本語", "{} 版をダウンロード", "このページの読み込みは {}、CO₂ にして {}", "コピー", "コピーしました"),
    "ko": ("한국어", "{}용 다운로드", "이 페이지는 {}를 불러왔으며, CO₂ {}에 해당합니다", "복사", "복사됨"),
    "th": ("ไทย", "ดาวน์โหลดสำหรับ {}", "หน้านี้โหลดข้อมูล {} เทียบเท่า CO₂ {}", "คัดลอก", "คัดลอกแล้ว"),
    "hi": ("हिन्दी", "{} के लिए डाउनलोड करें", "इस पेज ने {} लोड किया, जो {} CO₂ के बराबर है", "कॉपी करें", "कॉपी हो गया"),
    "ar": ("العربية", "تنزيل لنظام {}", "حمّلت هذه الصفحة {}، أي ما يعادل {} من CO₂", "نسخ", "تم النسخ"),
    "he": ("עברית", "הורדה ל-{}", "הדף הזה טען {}, שווה ערך ל-{} של CO₂", "העתקה", "הועתק"),
}
LEAF = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20c1-5 4-8 9-10M6.5 17.5C3 11 8 4 20 4c.5 11-5.500 17-13.500 13.500Z"/></svg>'


def inline(t):
    """The little Markdown the README files use inside a line."""
    keep = []
    def put(s):
        keep.append(s)
        return f"\0{len(keep) - 1}\0"
    def link(m):
        to = m[2]
        if not re.match("https?:|#", to):
            to = f"{REPO}/blob/main/{to.replace('../../', '')}"
        return put(f'<a href="{html.escape(to)}">') + m[1] + put("</a>")
    t = re.sub(r"`([^`]+)`", lambda m: put(f"<code>{html.escape(m[1])}</code>"), t)
    t = re.sub(r'<a href="([^"]+)">(.*?)</a>', lambda m: link([None, m[2], m[1]]), t)
    t = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, t)
    t = re.sub(r"</?b>", "**", t)
    t = html.escape(t, quote=False)
    t = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", t)
    while "\0" in t:
        t = re.sub("\0(\\d+)\0", lambda m: keep[int(m[1])], t)
    return t


def rows(text):
    t = [[c.strip() for c in l.strip().strip("|").split("|")] for l in text.split("\n") if l.startswith("|")]
    return [t[0], *t[2:]]


def paragraphs(text):
    return [p.strip() for p in re.split(r"\n\s*\n", text) if p.strip() and not re.match(r"<a id|<img|<details|\||```|#", p.strip())]


def folds(text):
    return [(re.sub("</?b>", "", q), paragraphs(a)) for q, a in re.findall(r"<summary>(.*?)</summary>\n(.*?)</details>", text, re.S)]


def readme(lang):
    """What a README says, by the place of its parts: they are the same in every language."""
    s = open(os.path.join(ROOT, "README.md" if lang == "en" else f"docs/i18n/README.{lang}.md"), encoding="utf-8").read()
    s = s.replace("\u200f", "")
    head, *parts = re.split(r"^## (?=.)", s, flags=re.M)
    part = [p.split("\n", 1) for p in parts]
    demo, why, get, how, _, faq, privacy, licence = part
    shows = [x.split("\n", 1)[1] for x in re.split(r"^### ", demo[1], flags=re.M)[1:]]
    cells = lambda x: re.findall(r"<td>(.*?)</td>", x, re.S)
    return {
        "title": re.search(r"<b>([^<]+)</b><br>\n(.*?)</p>", head, re.S).groups(),
        "intro": next(p for p in paragraphs(head) if not p.startswith(("<", "-", "**"))),
        "points": [(a, b[:1].upper() + b[1:]) for a, b in (re.match(r"- \*\*(.+?)\*\*[.。।,،、，]?\s*(.*)", l).groups() for l in head.split("\n") if l.startswith("- **"))],
        "start": cells(shows[0])[0], "tabs": cells(shows[1])[0], "carbon": cells(shows[2])[0], "dark": cells(shows[3])[0], "look": cells(shows[3])[1],
        "why": (why[0], rows(why[1]), paragraphs(why[1])[-1]),
        "get": (get[0], rows(get[1]), paragraphs(get[1]), folds(get[1])),
        "how": (how[0], paragraphs(how[1])[0]), "faq": (faq[0], folds(faq[1])), "privacy": (privacy[0], paragraphs(privacy[1])),
        "licence": (licence[0], paragraphs(licence[1])[0]),
    }


def version():
    return re.search(r'^version = "(.*)"', open(os.path.join(ROOT, "Cargo.toml")).read(), re.M)[1]


def sitemap():
    where = {l: HOME + ("" if l == "en" else l + "/") for l in WORDS}
    alt = "".join(f'<xhtml:link rel="alternate" hreflang="{l}" href="{u}"/>' for l, u in where.items())
    return ('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n'
            + "".join(f"<url><loc>{u}</loc>{alt}</url>\n" for u in where.values()) + "</urlset>\n")


def number(cell):
    return float(re.sub(r"[^\d.]", "", cell.replace(",", "")))


def page(lang, base):
    r, (name, button, meter, copy, copied) = readme(lang), WORDS[lang]
    up = "" if lang == "en" else "../"
    e = lambda t: html.escape(t, quote=True)
    files = f"{REPO}/releases/latest/download/"
    t = r["get"][1]
    need = {"Mac": t[1], "Windows": t[2], "Linux": t[4]}
    file = {"Mac": "Gennium.dmg", "Windows": "Gennium.msi", "Linux": "Gennium.deb"}
    line = {"sh": f"curl -fsSL {files}install.sh | sh", "ps1": f"irm {files}install.ps1 | iex"}
    plain = lambda t: re.sub("<[^>]+>", "", inline(t))
    # On a Mac the line comes first, because macOS warns about the disk image.
    big = "".join(
        f'<a class="get{" second" if o == "Mac" else ""}" data-for="{o.lower()}" href="{files}{file[o]}"{" hidden" if o != "Mac" else ""}><b>{e(button.format(o))}</b><span>{e(plain(need[o][2]).split(": ")[0])}</span></a>' for o in need)
    others = "".join(f'<a data-not="{o.lower()}" href="{files}{file[o]}">{o}</a>' for o in need)
    command = lambda k, extra="": f'<div class="line" {extra}><code dir="ltr">{e(line[k])}</code><button type="button" data-copy data-done="{e(copied)}">{e(copy)}</button></div>'
    langs = "".join(f'<li><a lang="{l}" hreflang="{l}" href="{up}{"" if l == "en" else l + "/"}"{" aria-current=page" if l == lang else ""}>{e(w[0])}</a></li>' for l, w in WORDS.items())
    points = "".join(f"<div><dt>{inline(a.rstrip('.'))}</dt><dd>{inline(b)}</dd></div>" for a, b in r["points"] if b.strip())
    # Bars start at zero and share one scale per row.
    bars, plainrows = "", readme("en")["why"][1] if lang != "en" else r["why"][1]
    for row, num in zip(r["why"][1][1:], plainrows[1:]):
        top = max(number(c) for c in num[1:])
        bars += f"<tr><th scope=row>{inline(row[0])}</th>" + "".join(
            f'<td><svg class="bar" aria-hidden="true"><rect width="{number(n) / top * 100:.1f}%" height="100%" rx="3"/></svg><span>{inline(c)}</span></td>' for c, n in zip(row[1:], num[1:])) + "</tr>"
    table = "".join(f"<tr><th scope=row>{inline(a)}</th><td>{inline(b)}</td><td>{inline(c)}</td></tr>" for a, b, c in t[1:])
    fold = lambda q, a: f"<details><summary>{inline(q)}</summary>{''.join(f'<p>{inline(x)}</p>' for x in a)}</details>"
    lines = r["get"][2]
    alt = "".join(f'<link rel="alternate" hreflang="{l}" href="{HOME}{"" if l == "en" else l + "/"}">' for l in WORDS)
    img = lambda f, w, h, t="": f'<img src="{up}img/{f}" width="{w}" height="{h}" alt="{e(plain(t))}" loading="lazy" decoding="async">'
    title = e(plain(r["title"][0]).rstrip(".。।"))
    here = HOME + ("" if lang == "en" else lang + "/")
    # What search engines show about a program; see https://schema.org/SoftwareApplication.
    about = json.dumps({
        "@context": "https://schema.org", "@type": "SoftwareApplication", "name": "Gennium", "applicationCategory": "BrowserApplication", "operatingSystem": "macOS 15.4, Windows 10, Windows 11, Linux",
        "description": plain(r["intro"]), "url": here, "inLanguage": lang, "image": HOME + "img/hero-dark.webp", "downloadUrl": f"{REPO}/releases/latest", "softwareVersion": version(),
        "license": "https://www.apache.org/licenses/LICENSE-2.0", "isAccessibleForFree": True, "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}, "sameAs": REPO,
    }, ensure_ascii=False).replace("</", "<\\/")
    return f"""<!doctype html>
<html lang="{lang}" dir="{'rtl' if lang in RTL else 'ltr'}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self'; style-src 'self'; script-src 'self'; base-uri 'none'; form-action 'none'">
<meta name="referrer" content="no-referrer">
<title>Gennium: {title}</title>
<meta name="description" content="{e(plain(r['intro']))}">
<meta property="og:type" content="website"><meta property="og:site_name" content="Gennium"><meta property="og:url" content="{here}"><meta property="og:locale" content="{lang.replace('-', '_')}">
<meta property="og:title" content="Gennium: {title}"><meta property="og:description" content="{e(plain(r['intro']))}">
<meta property="og:image" content="{HOME}img/hero-dark.webp"><meta property="og:image:width" content="2400"><meta property="og:image:height" content="1260"><meta name="twitter:card" content="summary_large_image">
<script type="application/ld+json">{about}</script>
<meta name="color-scheme" content="light dark">
<link rel="canonical" href="{here}"><link rel="alternate" hreflang="x-default" href="{HOME}">{alt}
<link rel="icon" href="{up}icon.png">
<link rel="stylesheet" href="{up}page.css">
<script src="{up}page.js"></script>
</head>
<body>
<header class="sky">
<nav>
<a class="brand" href="{REPO}"><img src="{up}icon.webp" width="36" height="36" alt=""><b>Gennium</b></a>
<a href="#why">{inline(r['why'][0])}</a><a href="#download">{inline(r['get'][0])}</a><a href="#faq">{inline(r['faq'][0])}</a><a href="{REPO}">GitHub</a>
<details class="langs"><summary>{e(name)}</summary><ul>{langs}</ul></details>
</nav>
<div class="hello">
<h1>{inline(r['title'][0])}</h1>
<p>{inline(' '.join(r['title'][1].split()))}</p>
<div class="first" data-for="mac"><p>{inline(lines[0])}</p>{command('sh')}</div>
<div class="gets">{big}<span class="others">{others}</span></div>
{command('ps1', 'data-for="windows" hidden')}{command('sh', 'data-for="linux" hidden')}
</div>
<p class="meter" data-text="{e(meter)}" hidden>{LEAF}<span></span></p>
</header>
<main>
<section class="intro"><p>{inline(r['intro'])}</p><dl>{points}</dl></section>
<section class="shows">
<figure>{img('start-windows.webp', 1400, 900, r['start'])}<figcaption>{inline(r['start'])}</figcaption></figure>
<figure>{img('tabs.webp', 700, 500, r['tabs'])}<figcaption>{inline(r['tabs'])}</figcaption></figure>
<figure>{img('dark-side.webp', 1400, 828, r['dark'])}<figcaption>{inline(r['dark'])}</figcaption></figure>
<figure>{img('footprint.webp', 700, 370, r['carbon'])}<figcaption>{inline(r['carbon'])}</figcaption></figure>
</section>
<section id="why"><h2>{inline(r['why'][0])}</h2>
<div class="scroll"><table class="bars"><thead><tr><td></td>{''.join(f'<th scope=col>{inline(c)}</th>' for c in r['why'][1][0][1:])}</tr></thead><tbody>{bars}</tbody></table></div>
<p class="note">{inline(r['why'][2])}</p></section>
<section id="download"><h2>{inline(r['get'][0])}</h2>
<div class="lines"><p>{inline(lines[0])}</p>{command('sh')}</div>
<div class="scroll"><table class="files"><thead><tr>{''.join(f'<th scope=col>{inline(c)}</th>' for c in t[0])}</tr></thead><tbody>{table}</tbody></table></div>
<div class="lines"><p>{inline(lines[1])}</p>{command('ps1')}<p>{inline(lines[2])}</p></div>
{''.join(fold(q, a) for q, a in r['get'][3])}</section>
<section id="faq"><h2>{inline(r['faq'][0])}</h2>{''.join(fold(q, a) for q, a in r['faq'][1])}</section>
<section class="pair"><div><h2>{inline(r['how'][0])}</h2><p>{inline(r['how'][1])}</p></div><div><h2>{inline(r['privacy'][0])}</h2>{''.join(f'<p>{inline(x)}</p>' for x in r['privacy'][1])}</div></section>
</main>
<footer><p>{inline(r['licence'][1])}</p></footer>
</body>
</html>
"""


def main():
    out = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "dist", "site"))
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(os.path.join(out, "img"))
    for f in os.listdir(os.path.join(ROOT, "site")):
        shutil.copy(os.path.join(ROOT, "site", f), out)
    for f in ("start-windows.webp", "tabs.webp", "dark-side.webp", "footprint.webp", "hero-dark.webp"):
        shutil.copy(os.path.join(ROOT, "docs", "assets", "readme", f), os.path.join(out, "img"))
    for l in WORDS:
        d = out if l == "en" else os.path.join(out, l)
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, "index.html"), "w", encoding="utf-8").write(page(l, out))
    open(os.path.join(out, "sitemap.xml"), "w", encoding="utf-8").write(sitemap())
    print(f"{len(WORDS)} pages in {out}")


main()
