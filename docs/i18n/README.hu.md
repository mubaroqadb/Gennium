<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Könnyű és biztonságos webböngésző, Rust nyelven írva." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Könnyű és biztonságos webböngésző, Rust nyelven írva.</b><br>
Saját égbolttal és a böngészésed szénlábnyomát mutató mérővel.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <b>Magyar</b> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Letöltés</b></a> ·
  <a href="#demo"><b>Bemutató</b></a> ·
  <a href="#faq"><b>Gyakori kérdések</b></a> ·
  <a href="#privacy"><b>Adatvédelem</b></a> ·
  <a href="#development"><b>Fejlesztés</b></a>
</p>

A Gennium ingyenes, nyílt forráskódú böngésző a mindennapokra. Gyorsan megnyílik, az első oldaltól letiltja a hirdetéseket, és mindig megmutatja, mibe kerül a böngészés: a számítógép memóriájába és a betöltött adatok CO₂-kibocsátásába. Nem kell hozzá fiók, és a Gennium senkinek sem jelenti, mit csinálsz.

- **Könnyű.** Maga a program körülbelül 5 MB. A magukra hagyott lapok elalszanak, és te döntöd el, mennyi memóriát használhat a Gennium.
- **Biztonságos.** A hirdetések és követők kezdettől le vannak tiltva, a webhelyek először HTTPS-en nyílnak meg, a DNS titkosítható, és a Gennium nem küld használati adatokat.
- **Ismeri a lábnyomát.** A memóriamérő mellett látod, hány gramm CO₂-nek felelnek meg a mai adatok.
- **Privát, amikor szeretnéd.** A Meteor lap 5–60 perc után magától bezárul, és viszi magával az előzményeit és a sütijeit.
- **Teljes.** Olvasó mód, fordító, videó kis ablakban, szüneteltethető és folytatható letöltések, profilok, konténerek több fiókhoz ugyanazon a webhelyen, valamint bővítmények a Chrome Web Store-ból.
- **Nyitott az MI-ügynökök előtt.** A Claude Code, a Codex és mások saját lapokon dolgozhatnak, ha bekapcsolod őket, és minden webhelyet engedélyezel.
- **23 nyelven**, jobbról balra írva is.

**Szerezd be:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, telepítés nélkül](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
A macOS és a Windows már elérhető. A Linux előzetes változatként érhető el.

<a id="demo"></a>

## Bemutató

### 1 · Kezdőlap

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Egyetlen mező kereséshez, címek megnyitásához, nyitott lapra váltáshoz és parancsokhoz, alatta a könyvjelzőid és a legutóbbi oldalak."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Ugyanaz az oldal éjszaka, csillagokkal a bolygó fölött."></td>
</tr>
<tr>
<td><b>Windows.</b> Egyetlen mező kereséshez, címek megnyitásához, nyitott lapra váltáshoz és parancsokhoz, alatta a könyvjelzőid és a legutóbbi oldalak.</td>
<td><b>macOS.</b> Ugyanaz az oldal éjszaka, csillagokkal a bolygó fölött.</td>
</tr>
</table>

### 2 · Lapok, mint a bolygók

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Lapok, mint a bolygók"></td>
<td>Az elöl lévő lap gyűrűs bolygó. Amíg egy oldal töltődik, hold kering a gyűrűn. A holdsarló a memóriát kímélő, alvó lapokat jelöli, egy csoport lapjait pedig csillagképként köti össze egy vonal. A lapok oldalt állnak, vagy ha úgy jobban tetszik, felül. Mindegyik jelzi, hány megabájtot foglal, az alsó sáv pedig a korláthoz mérve összeadja őket.</td>
</tr>
</table>

### 3 · Szénlábnyom

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Szénlábnyom"></td>
<td>Kattints a levélre a mai nap, az elmúlt 30 nap és a számítás módja megtekintéséhez. Az adat mért, nem becsült. Az átváltás CO₂-re becslés a <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a> szerint: körülbelül 148 gramm gigabájtonként.</td>
</tr>
</table>

### 4 · Igazítsd magadhoz

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Sötét mód. A sötét mód nélküli webhelyek is elsötétíthetők."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Hat háttérkép, vagy egy saját kép."></td>
</tr>
<tr>
<td><b>Sötét mód.</b> A sötét mód nélküli webhelyek is elsötétíthetők.</td>
<td><b>Hat háttérkép</b>, vagy egy saját kép.</td>
</tr>
</table>

### 5 · A te nyelved

<img src="../../docs/assets/readme/languages.webp" alt="A te nyelved" width="100%">

A Gennium a rendszered nyelvén indul, és a nyelv bármikor átállítható. A fordító az oldalakat és a kijelölt szöveget a te nyelvedre fordítja.

<a id="why"></a>

## Miért a Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Az alkalmazás mérete | 19 MB | 328 MB | 641 MB |
| Megnyitási idő | 0,35 s | 0,39 s | 0,41 s |
| Memória webhely nélkül | 84 MB | 353 MB | 198 MB |
| Memória öt webhellyel, 1 perc után | 934 MB | 909 MB | 842 MB |
| Memória öt webhellyel, 5 perc után | 456 MB | 860 MB | 800 MB |

Három körben mérve, 2026. december 30-án és 31-én, M5 Pro processzoros, 24 GB memóriás Macen. A táblázat a középső értéket mutatja. Minden böngésző egyedül futott, üres profillal. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Letöltés

**Macen egyetlen sor a legegyszerűbb.** Illeszd be a Terminálba, és a Gennium az Apple figyelmeztetése nélkül nyílik meg. Linuxon is működik:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| A számítógéped | Fájl | Szükséges |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 vagy újabb, Apple silicon vagy Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64 bites Windows 10 vagy 11 |
| **Windows, telepítés nélkül** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Ugyanaz; bármely mappából vagy USB-meghajtóról fut |
| **Windows, 32 bites** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32 bites Windows 10 |
| **Linux** (előzetes) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 vagy újabb: `sudo apt install ./Gennium.deb` |

Windows PowerShellben:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

A szkript letölti a számítógéphez való fájlt, ellenőrzi az aláírását, és csak ezután telepíti. Ugyanez a sor frissíti is a Genniumot.

<details>
<summary><b>Első indítás Macen</b></summary>

A fenti sorral telepítve a Gennium egyszerűen megnyílik. A lemezképpel egy lépéssel több kell. Nyisd meg a lemezképet, és húzd a Genniumot az Alkalmazások mappába. Első alkalommal a macOS jelzi, hogy nem tudja ellenőrizni a fejlesztőt, mert a Gennium nincs regisztrálva az Apple-nél. Nyisd meg a Rendszerbeállításokat, majd az Adatvédelem és biztonság részt, görgess le, és kattints a Megnyitás mindenképp (Open Anyway) gombra.

</details>

<details>
<summary><b>Első indítás Windowson</b></summary>

Nyisd meg a telepítőt. A Windows telepíti a Genniumot, amely utána magától megnyílik. Ha a Windows kék figyelmeztetést mutat, kattints a További információ (More info), majd a Futtatás mindenképpen (Run anyway) lehetőségre: a telepítőnek nincs fizetős tanúsítványa. A Windows 10-hez szükség lehet a Microsoft ingyenes [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) összetevőjére is.

</details>

<a id="how"></a>

## Hogyan működik

Az ablakot, a lapokat, a menüket, a beállításokat és a kezdőlapot a Gennium saját Rust-kódja rajzolja, amelyen minden kiadás osztozik. A weboldalakat a rendszer motorja jeleníti meg: macOS alatt a WebKit, Windows alatt a Microsoft WebView2 (Chromium), Linux alatt a WebKitGTK. Így a böngészőnek nem kell motort magával hoznia.

<a id="development"></a>

## Fejlesztés

Szükséged van a [Rust](https://rustup.rs/) eszközeire. Az eredmény a `dist/` mappába kerül.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

A projekt felépítése és a módosítások szabályai a [CONTRIBUTING.md](../../CONTRIBUTING.md) fájlban vannak.

<a id="faq"></a>

## Gyakori kérdések

<details>
<summary><b>Ingyenes?</b></summary>

Igen, és a forráskód az Apache License 2.0 alatt nyílt.

</details>

<details>
<summary><b>Honnan tudom, hogy a fájlok biztonságosak?</b></summary>

A GitHub minden fájlt nyilvánosan, a saját gépein készít el ebből a forráskódból, és rögzíti, hogy a kód melyik változatából származik. Ezt bárki ellenőrizheti: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. A Gennium és az egysoros telepítő egy aláírást is ellenőriz, amelynek a kulcsa nincs a GitHubon. Így az sem tud más fájlt becsempészni, aki feltöri az ottani fiókot.

</details>

<details>
<summary><b>Működnek a Chrome-bővítményeim?</b></summary>

Windowson a Chromium motorjában futnak. Macen a WebKit futtatja őket, ahol sok működik, néhány nem. Linuxon még nem futnak.

</details>

<details>
<summary><b>Mi lesz a jelszavaimmal?</b></summary>

Windowson a Gennium menti őket, és CSV-fájlból importálja. Macen használj jelszókezelőt bővítményként; az első indítás a Bitwarden, az 1Password és a Dashlane közül kínál. Linuxon egyelőre használd egy jelszókezelő alkalmazását.

</details>

<details>
<summary><b>Hogyan kapok új verziót?</b></summary>

A Gennium szól. Windowson és Macen a hozzájárulásoddal telepíti az új verziót, majd újra megnyílik a lapjaiddal. Linuxon a gomb a letöltési oldalt nyitja meg.

</details>

<details>
<summary><b>Hogyan távolítom el?</b></summary>

Windowson a Gépház, Alkalmazások részben. Macen húzd a Genniumot a Kukába.

</details>

<a id="privacy"></a>

## Adatvédelem

A Gennium nem küld használati adatokat. Az előzmények, a könyvjelzők, a beállítások és a szénlábnyom összegei a számítógépeden maradnak. Más kiszolgálókhoz csak azért fordul, amit használsz: a megnyitott vagy elmentett webhelyekért, a keresőért, a fordítóért, a bővítmények áruházáért, a választott DNS-ért és a GitHubért az új verziók miatt.

A webmotor figyelmeztet a veszélyes webhelyekre. Windowson ez a Microsoft Defender SmartScreen: ellenőrzi a megnyitott webhelyeket és a letöltött fájlokat, és adatokat küld róluk a Microsoftnak ([adatvédelmi nyilatkozat](https://aka.ms/privacy)). Macen ez a Safari ellenőrzése, a Google és az Apple segítségével; magát a címet nem küldi el. A Beállítások Adatvédelem részében kikapcsolható. Linuxon nincs ilyen ellenőrzés.

A WebView2, a Windows alatti motor, diagnosztikai adatokat is küld a Microsoftnak. Ennek mértéke a Windowsban, a Diagnosztika és visszajelzés résznél állítható. Ha egy oldal összeomlik, a Gennium a jelentést a számítógépeden tartja.

<a id="license"></a>

## Licenc

[Apache License 2.0](../../LICENSE). A mások által készített részeket a [THIRD-PARTY.md](../../THIRD-PARTY.md) sorolja fel.
