<p align="center">
  <picture>
    <source srcset="docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="docs/assets/readme/hero.webp" alt="Gennium: A light and safe web browser, written in Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>A light and safe web browser, written in Rust.</b><br>
With a sky of its own and a meter for the carbon footprint of your browsing.</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><b>English</b> · <a href="docs/i18n/README.es.md">Español</a> · <a href="docs/i18n/README.pt-BR.md">Português</a> · <a href="docs/i18n/README.de.md">Deutsch</a> · <a href="docs/i18n/README.fr.md">Français</a> · <a href="docs/i18n/README.it.md">Italiano</a> · <a href="docs/i18n/README.nl.md">Nederlands</a> · <a href="docs/i18n/README.pl.md">Polski</a> · <a href="docs/i18n/README.cs.md">Čeština</a> · <a href="docs/i18n/README.hu.md">Magyar</a> · <a href="docs/i18n/README.tr.md">Türkçe</a> · <a href="docs/i18n/README.ru.md">Русский</a> · <a href="docs/i18n/README.id.md">Bahasa Indonesia</a> · <a href="docs/i18n/README.ms.md">Bahasa Melayu</a> · <a href="docs/i18n/README.vi.md">Tiếng Việt</a> · <a href="docs/i18n/README.zh-CN.md">简体中文</a> · <a href="docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="docs/i18n/README.ja.md">日本語</a> · <a href="docs/i18n/README.ko.md">한국어</a> · <a href="docs/i18n/README.th.md">ไทย</a> · <a href="docs/i18n/README.hi.md">हिन्दी</a> · <a href="docs/i18n/README.ar.md">العربية</a> · <a href="docs/i18n/README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Download</b></a> ·
  <a href="#demo"><b>Demo</b></a> ·
  <a href="#faq"><b>FAQ</b></a> ·
  <a href="#privacy"><b>Privacy</b></a> ·
  <a href="#development"><b>Development</b></a>
</p>

Gennium is a free, open-source browser for everyday use. It opens fast, blocks ads from the first page on, and always shows what your browsing costs: the memory of your computer and the CO₂ of the data you load. You do not need an account, and Gennium does not report what you do.

- **Light.** The program itself is about 5 MB. Tabs you leave alone go to sleep, and you decide how much memory Gennium may use.
- **Safe.** Ads and trackers are blocked from the start, sites open over HTTPS first, DNS can be encrypted, and Gennium sends no usage data.
- **Aware of its footprint.** Next to the memory meter you see how many grams of CO₂ the data of today stands for.
- **Private when you want.** A Meteor tab closes itself after 5 to 60 minutes and takes its history and cookies with it.
- **Complete.** Reader view, translator, video in a small window, downloads that pause and resume, profiles, containers for several accounts on one website, and extensions from the Chrome Web Store.
- **Open to AI agents.** Claude Code, Codex, and others can work in tabs of their own, once you switch them on and allow each website.
- **In 23 languages**, also from right to left.

**Get it:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, without installing](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS and Windows are ready now. Linux is here as a preview.

## Demo

### 1 · Start page

<table>
<tr>
<td width="54%"><img src="docs/assets/readme/start-windows.webp" alt="Windows. One box to search, open an address, switch to an open tab, or run a command, with your bookmarks and the latest pages below it."></td>
<td width="46%"><img src="docs/assets/readme/start-macos.webp" alt="macOS. The same page at night, with stars above the planet."></td>
</tr>
<tr>
<td><b>Windows.</b> One box to search, open an address, switch to an open tab, or run a command, with your bookmarks and the latest pages below it.</td>
<td><b>macOS.</b> The same page at night, with stars above the planet.</td>
</tr>
</table>

### 2 · Tabs like planets

<table>
<tr>
<td width="46%"><img src="docs/assets/readme/tabs.webp" alt="Tabs like planets"></td>
<td>The tab in front is a planet with a ring. While a page loads, a moon runs along the ring. A crescent marks tabs that are asleep and save memory, and the tabs of a group are joined like a constellation. The tabs stand at the side or, if you prefer, on top. Each one tells how many megabytes it takes, and the bar at the bottom adds them up against your limit.</td>
</tr>
</table>

### 3 · Carbon footprint

<table>
<tr>
<td width="46%"><img src="docs/assets/readme/footprint.webp" alt="Carbon footprint"></td>
<td>Click the leaf to see today, the last 30 days, and how it is calculated. The data is counted, not guessed. Turning it into CO₂ is an estimate after the <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: about 148 grams for each gigabyte.</td>
</tr>
</table>

### 4 · Make it yours

<table>
<tr>
<td width="54%"><img src="docs/assets/readme/dark-side.webp" alt="Dark mode. Websites without a dark mode can turn dark too."></td>
<td width="46%"><img src="docs/assets/readme/settings-windows.webp" alt="Six wallpapers, or a picture of your own."></td>
</tr>
<tr>
<td><b>Dark mode.</b> Websites without a dark mode can turn dark too.</td>
<td><b>Six wallpapers</b>, or a picture of your own.</td>
</tr>
</table>

### 5 · Your language

<img src="docs/assets/readme/languages.webp" alt="Your language" width="100%">

Gennium starts in the language of your system, and you can change it at any time. The translator turns pages and selected text into your language.

## Why Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Size of the app | 19 MB | 328 MB | 641 MB |
| Time to open | 0.35 s | 0.39 s | 0.41 s |
| Memory without a website | 84 MB | 353 MB | 198 MB |
| Memory with five websites, after 1 minute | 934 MB | 909 MB | 842 MB |
| Memory with five websites, after 5 minutes | 456 MB | 860 MB | 800 MB |

Measured in three rounds on 30 and 31 December 2026, on a Mac with an M5 Pro and 24 GB of memory. The table shows the middle value. Every browser ran by itself with an empty profile. [`mac/bench/ukur.py`](mac/bench/ukur.py)

## Download

**On a Mac, one line is the simplest way.** Paste it into Terminal, and Gennium opens without a warning from Apple. It works on Linux too:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Your computer | File | You need |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 or later, Apple silicon or Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64-bit Windows 10 or 11 |
| **Windows, without installing** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | The same; it runs from any folder or a USB drive |
| **Windows, 32-bit** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32-bit Windows 10 |
| **Linux** (preview) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13, or later: `sudo apt install ./Gennium.deb` |

In PowerShell on Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

The script downloads the file for your computer, checks its signature, and only then installs it. The same line also brings Gennium up to date.

<details>
<summary><b>First start on a Mac</b></summary>

Installed with the line above, Gennium simply opens. With the disk image it takes a step more. Open the disk image and drag Gennium onto the Applications folder. The first time, macOS says that it cannot check the developer, because Gennium is not registered with Apple. Open System Settings, then Privacy & Security, scroll down, and click Open Anyway.

</details>

<details>
<summary><b>First start on Windows</b></summary>

Open the installer. Windows sets Gennium up, and it opens by itself. If Windows shows a blue warning, click More info, then Run anyway: the installer has no paid certificate. Windows 10 may also need the free [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) from Microsoft.

</details>

## How it works

The window, tabs, menus, settings, and start page are drawn by Gennium's own Rust code, which all editions share. Web pages are rendered by the engine of the system: WebKit on macOS, Microsoft WebView2 (Chromium) on Windows, and WebKitGTK on Linux. So no engine has to come with the browser.

## Development

You need [Rust](https://rustup.rs/). The results are written to `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

The project layout and the rules for changes are in [CONTRIBUTING.md](CONTRIBUTING.md).

## FAQ

<details>
<summary><b>Is it free?</b></summary>

Yes, and the source code is open under the Apache License 2.0.

</details>

<details>
<summary><b>How do I know that the files are safe?</b></summary>

GitHub builds every file in public from this source code, on its own machines, and records which version of the code it came from. Anyone can check that: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium and the installer in one line also check a signature, and its key is not on GitHub. So even someone who breaks into the account there cannot slip in another file.

</details>

<details>
<summary><b>Do my Chrome extensions work?</b></summary>

On Windows they run in the Chromium engine. On a Mac they run in WebKit, where many work and some do not. On Linux they do not run yet.

</details>

<details>
<summary><b>What about my passwords?</b></summary>

On Windows, Gennium saves them and imports them from a CSV file. On a Mac, use a password manager as an extension; the first start offers Bitwarden, 1Password, and Dashlane. On Linux, use the app of a password manager for now.

</details>

<details>
<summary><b>How do I get a new version?</b></summary>

Gennium tells you. On Windows and on a Mac, it installs the new version when you agree and opens again with your tabs. On Linux, the button opens the download page.

</details>

<details>
<summary><b>How do I remove it?</b></summary>

On Windows through Settings, then Apps. On a Mac, drag Gennium to the Trash.

</details>

## Privacy

Gennium sends no usage data. History, bookmarks, settings, and the totals of the carbon footprint stay on your computer. It contacts other servers only for what you use: the websites you open or bookmark, the search engine, the translator, the extension store, the DNS you choose, and GitHub for new versions.

The web engine warns about dangerous sites. On Windows this is Microsoft Defender SmartScreen: it checks the sites you open and the files you download, and sends data about them to Microsoft ([privacy statement](https://aka.ms/privacy)). On a Mac the check is the one of Safari, with Google and Apple; the address itself is not sent. You can switch it off under Settings, Privacy. On Linux there is no such check.

WebView2, the engine on Windows, also sends diagnostic data to Microsoft. How much is set in Windows, under Diagnostics & feedback. When a page crashes, Gennium keeps the report on your computer.

## License

[Apache License 2.0](LICENSE). Parts by others are listed in [THIRD-PARTY.md](THIRD-PARTY.md).
