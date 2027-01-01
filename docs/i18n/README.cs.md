<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Lehký a bezpečný webový prohlížeč napsaný v jazyce Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Lehký a bezpečný webový prohlížeč napsaný v jazyce Rust.</b><br>
S vlastní oblohou a měřičem uhlíkové stopy vašeho prohlížení.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <b>Čeština</b> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Stažení</b></a> ·
  <a href="#demo"><b>Ukázka</b></a> ·
  <a href="#faq"><b>Časté dotazy</b></a> ·
  <a href="#privacy"><b>Soukromí</b></a> ·
  <a href="#development"><b>Vývoj</b></a>
</p>

Gennium je bezplatný prohlížeč s otevřeným kódem pro každý den. Otevírá se rychle, blokuje reklamy od první stránky a vždy ukazuje, co prohlížení stojí: paměť počítače a CO₂ načtených dat. Účet nepotřebujete a Gennium nikomu nehlásí, co děláte.

- **Lehký.** Samotný program má asi 5 MB. Karty, které necháte být, se uspí a vy určíte, kolik paměti smí Gennium použít.
- **Bezpečný.** Reklamy a sledování jsou blokované od začátku, weby se otevírají nejdřív přes HTTPS, DNS lze šifrovat a Gennium neposílá žádné údaje o používání.
- **Zná svou stopu.** Vedle měřiče paměti vidíte, kolika gramům CO₂ odpovídají dnešní data.
- **Soukromý, když chcete.** Karta Meteor se po 5 až 60 minutách sama zavře a vezme s sebou historii i soubory cookie.
- **Úplný.** Režim čtení, překladač, video v malém okně, stahování s pozastavením a pokračováním, profily, kontejnery pro více účtů na jednom webu a rozšíření z Chrome Web Store.
- **Otevřený agentům AI.** Claude Code, Codex a další mohou pracovat ve vlastních kartách, jakmile je zapnete a povolíte každý web.
- **Ve 23 jazycích**, i zprava doleva.

**Získejte ho:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, bez instalace](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS a Windows jsou k dispozici už teď. Linux je tu jako ukázková verze.

<a id="demo"></a>

## Ukázka

### 1 · Úvodní stránka

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Jedno pole pro hledání, otevření adresy, přechod na otevřenou kartu nebo spuštění příkazu, pod ním vaše záložky a poslední stránky."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Stejná stránka v noci, s hvězdami nad planetou."></td>
</tr>
<tr>
<td><b>Windows.</b> Jedno pole pro hledání, otevření adresy, přechod na otevřenou kartu nebo spuštění příkazu, pod ním vaše záložky a poslední stránky.</td>
<td><b>macOS.</b> Stejná stránka v noci, s hvězdami nad planetou.</td>
</tr>
</table>

### 2 · Karty jako planety

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Karty jako planety"></td>
<td>Karta v popředí je planeta s prstencem. Když se stránka načítá, po prstenci obíhá měsíc. Srpek měsíce označuje uspané karty, které šetří paměť, a karty jedné skupiny jsou spojené jako souhvězdí. Karty stojí na boku nebo, pokud chcete, nahoře. Každá ukazuje, kolik megabajtů zabírá, a lišta dole je sčítá proti vašemu limitu.</td>
</tr>
</table>

### 3 · Uhlíková stopa

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Uhlíková stopa"></td>
<td>Kliknutím na list uvidíte dnešek, posledních 30 dní a způsob výpočtu. Data se počítají, neodhadují. Převod na CO₂ je odhad podle <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: asi 148 gramů na gigabajt.</td>
</tr>
</table>

### 4 · Podle vás

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Tmavý režim. Ztmavnout mohou i weby bez tmavého režimu."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Šest tapet, nebo vlastní obrázek."></td>
</tr>
<tr>
<td><b>Tmavý režim.</b> Ztmavnout mohou i weby bez tmavého režimu.</td>
<td><b>Šest tapet</b>, nebo vlastní obrázek.</td>
</tr>
</table>

### 5 · Váš jazyk

<img src="../../docs/assets/readme/languages.webp" alt="Váš jazyk" width="100%">

Gennium se spustí v jazyce vašeho systému a jazyk můžete kdykoli změnit. Překladač převádí stránky a vybraný text do vašeho jazyka.

<a id="why"></a>

## Proč Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Velikost aplikace | 19 MB | 328 MB | 641 MB |
| Doba otevření | 0,35 s | 0,39 s | 0,41 s |
| Paměť bez webu | 84 MB | 353 MB | 198 MB |
| Paměť s pěti weby, po 1 minutě | 934 MB | 909 MB | 842 MB |
| Paměť s pěti weby, po 5 minutách | 456 MB | 860 MB | 800 MB |

Měřeno ve třech kolech 30. a 31. prosince 2026 na Macu s M5 Pro a 24 GB paměti. Tabulka ukazuje prostřední hodnotu. Každý prohlížeč běžel sám s prázdným profilem. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Stažení

**Na Macu je nejjednodušší jeden řádek.** Vložte ho do Terminálu a Gennium se otevře bez varování od Applu. Funguje i v Linuxu:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Váš počítač | Soubor | Potřebujete |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 nebo novější, Apple silicon nebo Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64bitový Windows 10 nebo 11 |
| **Windows, bez instalace** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Totéž; běží z libovolné složky nebo z USB disku |
| **Windows, 32bitový** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32bitový Windows 10 |
| **Linux** (ukázková verze) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 nebo novější: `sudo apt install ./Gennium.deb` |

V PowerShellu ve Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Skript stáhne soubor pro váš počítač, ověří jeho podpis a teprve potom ho nainstaluje. Stejný řádek Gennium i aktualizuje.

<details>
<summary><b>První spuštění na Macu</b></summary>

Po instalaci řádkem výše se Gennium prostě otevře. S obrazem disku je potřeba ještě jeden krok. Otevřete obraz disku a přetáhněte Gennium do složky Aplikace. Napoprvé macOS oznámí, že nemůže ověřit vývojáře, protože Gennium není registrované u Applu. Otevřete Nastavení systému, pak Soukromí a zabezpečení, sjeďte dolů a klikněte na Přesto otevřít (Open Anyway).

</details>

<details>
<summary><b>První spuštění ve Windows</b></summary>

Otevřete instalátor. Windows Gennium nainstaluje a prohlížeč se sám otevře. Pokud Windows zobrazí modré varování, klikněte na Další informace (More info) a pak na Přesto spustit (Run anyway): instalátor nemá placený certifikát. Windows 10 může potřebovat i bezplatný [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) od Microsoftu.

</details>

<a id="how"></a>

## Jak to funguje

Okno, karty, nabídky, nastavení a úvodní stránku kreslí vlastní kód Gennium v jazyce Rust, společný pro všechna vydání. Webové stránky zobrazuje jádro systému: WebKit v macOS, Microsoft WebView2 (Chromium) ve Windows a WebKitGTK v Linuxu. Prohlížeč tak nemusí žádné jádro obsahovat.

<a id="development"></a>

## Vývoj

Potřebujete [Rust](https://rustup.rs/). Výsledky se ukládají do `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Uspořádání projektu a pravidla změn najdete v [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Časté dotazy

<details>
<summary><b>Je zdarma?</b></summary>

Ano, a zdrojový kód je otevřený pod licencí Apache License 2.0.

</details>

<details>
<summary><b>Jak poznám, že jsou soubory bezpečné?</b></summary>

GitHub sestavuje každý soubor veřejně z tohoto zdrojového kódu na vlastních strojích a zaznamenává, z které verze kódu pochází. Ověřit si to může každý: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium i instalace jedním řádkem navíc kontrolují podpis, jehož klíč na GitHubu není. Jiný soubor tak nepodstrčí ani ten, kdo by se do tamního účtu naboural.

</details>

<details>
<summary><b>Fungují moje rozšíření z Chromu?</b></summary>

Ve Windows běží v jádře Chromium. Na Macu běží ve WebKit, kde mnohá fungují a některá ne. V Linuxu zatím neběží.

</details>

<details>
<summary><b>Co moje hesla?</b></summary>

Ve Windows je Gennium ukládá a importuje ze souboru CSV. Na Macu použijte správce hesel jako rozšíření; při prvním spuštění se nabídne Bitwarden, 1Password a Dashlane. V Linuxu zatím použijte aplikaci správce hesel.

</details>

<details>
<summary><b>Jak získám novou verzi?</b></summary>

Gennium vás upozorní. Ve Windows a na Macu novou verzi po souhlasu nainstaluje a znovu se otevře s vašimi panely. V Linuxu tlačítko otevře stránku ke stažení.

</details>

<details>
<summary><b>Jak ho odeberu?</b></summary>

Ve Windows v Nastavení, Aplikace. Na Macu přetáhněte Gennium do Koše.

</details>

<a id="privacy"></a>

## Soukromí

Gennium neposílá žádné údaje o používání. Historie, záložky, nastavení i součty uhlíkové stopy zůstávají ve vašem počítači. Jiné servery kontaktuje jen kvůli tomu, co používáte: weby, které otevřete nebo uložíte, vyhledávač, překladač, obchod s rozšířeními, zvolené DNS a GitHub kvůli novým verzím.

Webové jádro varuje před nebezpečnými weby. Ve Windows je to Microsoft Defender SmartScreen: kontroluje weby, které otevřete, a soubory, které stáhnete, a posílá o nich data Microsoftu ([prohlášení o ochraně soukromí](https://aka.ms/privacy)). Na Macu je to kontrola ze Safari, přes Google a Apple; samotná adresa se neposílá. Vypnout ji můžete v Nastavení, v části Soukromí. V Linuxu taková kontrola není.

WebView2, jádro ve Windows, posílá Microsoftu také diagnostická data. Kolik, se nastavuje ve Windows v části Diagnostika a zpětná vazba. Když stránka spadne, Gennium si zprávu nechá ve vašem počítači.

<a id="license"></a>

## Licence

[Apache License 2.0](../../LICENSE). Části jiných autorů uvádí [THIRD-PARTY.md](../../THIRD-PARTY.md).
