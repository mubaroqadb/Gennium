<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Ein leichter und sicherer Webbrowser, geschrieben in Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Ein leichter und sicherer Webbrowser, geschrieben in Rust.</b><br>
Mit einem eigenen Himmel und einer Anzeige für den CO₂-Fußabdruck deines Surfens.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <b>Deutsch</b> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Download</b></a> ·
  <a href="#demo"><b>Demo</b></a> ·
  <a href="#faq"><b>Häufige Fragen</b></a> ·
  <a href="#privacy"><b>Datenschutz</b></a> ·
  <a href="#development"><b>Entwicklung</b></a>
</p>

Gennium ist ein kostenloser Open-Source-Browser für jeden Tag. Er öffnet schnell, blockiert Werbung ab der ersten Seite und zeigt immer, was dein Surfen kostet: den Speicher deines Computers und das CO₂ der geladenen Daten. Du brauchst kein Konto, und Gennium meldet niemandem, was du tust.

- **Leicht.** Das Programm selbst ist etwa 5 MB groß. Unbenutzte Tabs schlafen ein, und du bestimmst, wie viel Speicher Gennium nutzen darf.
- **Sicher.** Werbung und Tracker sind von Anfang an blockiert, Websites öffnen sich zuerst über HTTPS, DNS lässt sich verschlüsseln, und Gennium sendet keine Nutzungsdaten.
- **Mit Blick auf den Fußabdruck.** Neben der Speicheranzeige siehst du, für wie viele Gramm CO₂ die Daten von heute stehen.
- **Privat, wenn du willst.** Ein Meteor-Tab schließt sich nach 5 bis 60 Minuten selbst und nimmt Verlauf und Cookies mit.
- **Vollständig.** Lesemodus, Übersetzer, Video im kleinen Fenster, Downloads mit Pause und Fortsetzung, Profile, Container für mehrere Konten auf einer Website und Erweiterungen aus dem Chrome Web Store.
- **Offen für KI-Agenten.** Claude Code, Codex und andere können in eigenen Tabs arbeiten, sobald du sie einschaltest und jede Website erlaubst.
- **In 23 Sprachen**, auch von rechts nach links.

**Holen:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, ohne Installation](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS und Windows sind jetzt verfügbar. Linux gibt es als Vorschau.

<a id="demo"></a>

## Demo

### 1 · Startseite

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Ein Feld zum Suchen, zum Öffnen einer Adresse, zum Wechseln in einen offenen Tab und für Befehle, darunter deine Lesezeichen und die letzten Seiten."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Dieselbe Seite bei Nacht, mit Sternen über dem Planeten."></td>
</tr>
<tr>
<td><b>Windows.</b> Ein Feld zum Suchen, zum Öffnen einer Adresse, zum Wechseln in einen offenen Tab und für Befehle, darunter deine Lesezeichen und die letzten Seiten.</td>
<td><b>macOS.</b> Dieselbe Seite bei Nacht, mit Sternen über dem Planeten.</td>
</tr>
</table>

### 2 · Tabs wie Planeten

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Tabs wie Planeten"></td>
<td>Der vordere Tab ist ein Planet mit Ring. Während eine Seite lädt, läuft ein Mond über den Ring. Eine Mondsichel kennzeichnet schlafende Tabs, die Speicher sparen, und die Tabs einer Gruppe sind wie ein Sternbild verbunden. Die Tabs stehen an der Seite oder, wenn du magst, oben. Jeder zeigt, wie viele Megabyte er braucht, und der Balken unten zählt sie gegen dein Limit zusammen.</td>
</tr>
</table>

### 3 · CO₂-Fußabdruck

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="CO₂-Fußabdruck"></td>
<td>Klicke auf das Blatt, um heute, die letzten 30 Tage und den Rechenweg zu sehen. Die Daten werden gezählt, nicht geraten. Die Umrechnung in CO₂ ist eine Schätzung nach dem <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: etwa 148 Gramm pro Gigabyte.</td>
</tr>
</table>

### 4 · Ganz nach deinem Geschmack

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Dunkelmodus. Auch Websites ohne Dunkelmodus lassen sich abdunkeln."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Sechs Hintergründe, oder ein eigenes Bild."></td>
</tr>
<tr>
<td><b>Dunkelmodus.</b> Auch Websites ohne Dunkelmodus lassen sich abdunkeln.</td>
<td><b>Sechs Hintergründe</b>, oder ein eigenes Bild.</td>
</tr>
</table>

### 5 · Deine Sprache

<img src="../../docs/assets/readme/languages.webp" alt="Deine Sprache" width="100%">

Gennium startet in der Sprache deines Systems, und du kannst sie jederzeit ändern. Der Übersetzer überträgt Seiten und ausgewählten Text in deine Sprache.

<a id="why"></a>

## Warum Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Größe der App | 19 MB | 328 MB | 641 MB |
| Zeit bis zum Öffnen | 0,35 s | 0,39 s | 0,41 s |
| Speicher ohne Website | 84 MB | 353 MB | 198 MB |
| Speicher mit fünf Websites, nach 1 Minute | 934 MB | 909 MB | 842 MB |
| Speicher mit fünf Websites, nach 5 Minuten | 456 MB | 860 MB | 800 MB |

In drei Runden gemessen, am 30. und 31. Dezember 2026, auf einem Mac mit M5 Pro und 24 GB Speicher. Die Tabelle zeigt den mittleren Wert. Jeder Browser lief allein mit einem leeren Profil. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Download

**Auf dem Mac ist eine Zeile der einfachste Weg.** Im Terminal eingefügt, öffnet sich Gennium danach ohne Warnung von Apple. Sie funktioniert auch unter Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Dein Computer | Datei | Voraussetzung |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 oder neuer, Apple silicon oder Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 oder 11, 64 Bit |
| **Windows, ohne Installation** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Dasselbe; läuft aus jedem Ordner oder von einem USB-Stick |
| **Windows, 32 Bit** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10, 32 Bit |
| **Linux** (Vorschau) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 oder neuer: `sudo apt install ./Gennium.deb` |

In der PowerShell unter Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Das Skript lädt die Datei für Ihren Computer herunter, prüft ihre Signatur und installiert sie erst dann. Dieselbe Zeile bringt Gennium auch auf den neuesten Stand.

<details>
<summary><b>Erster Start auf dem Mac</b></summary>

Mit der Zeile oben installiert, öffnet sich Gennium einfach. Mit dem Image braucht es einen Schritt mehr. Öffne das Image und ziehe Gennium in den Ordner Programme. Beim ersten Mal meldet macOS, dass der Entwickler nicht überprüft werden kann, weil Gennium nicht bei Apple registriert ist. Öffne die Systemeinstellungen, dann Datenschutz & Sicherheit, scrolle nach unten und klicke auf Dennoch öffnen (Open Anyway).

</details>

<details>
<summary><b>Erster Start unter Windows</b></summary>

Öffne das Installationsprogramm. Windows installiert Gennium, und es öffnet sich von selbst. Zeigt Windows eine blaue Warnung, klicke auf Weitere Informationen (More info) und dann auf Trotzdem ausführen (Run anyway): Das Programm hat kein kostenpflichtiges Zertifikat. Windows 10 braucht eventuell noch die kostenlose [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) von Microsoft.

</details>

<a id="how"></a>

## So funktioniert es

Fenster, Tabs, Menüs, Einstellungen und Startseite zeichnet Genniums eigener Rust-Code, den alle Ausgaben teilen. Webseiten stellt die Engine des Systems dar: WebKit unter macOS, Microsoft WebView2 (Chromium) unter Windows und WebKitGTK unter Linux. Der Browser muss also keine Engine mitbringen.

<a id="development"></a>

## Entwicklung

Du brauchst [Rust](https://rustup.rs/). Die Ergebnisse landen in `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Aufbau des Projekts und Regeln für Änderungen stehen in [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Häufige Fragen

<details>
<summary><b>Ist er kostenlos?</b></summary>

Ja, und der Quellcode ist unter der Apache License 2.0 offen.

</details>

<details>
<summary><b>Woher weiß ich, dass die Dateien sicher sind?</b></summary>

GitHub baut jede Datei öffentlich aus diesem Quellcode, auf eigenen Rechnern, und hält fest, aus welchem Stand des Codes sie stammt. Das kann jeder prüfen: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium und die Installation in einer Zeile prüfen außerdem eine Signatur, deren Schlüssel nicht auf GitHub liegt. Selbst wer in das Konto dort eindringt, kann also keine andere Datei unterschieben.

</details>

<details>
<summary><b>Funktionieren meine Chrome-Erweiterungen?</b></summary>

Unter Windows laufen sie in der Chromium-Engine. Auf dem Mac laufen sie in WebKit; viele funktionieren, einige nicht. Unter Linux laufen sie noch nicht.

</details>

<details>
<summary><b>Was ist mit meinen Passwörtern?</b></summary>

Unter Windows speichert Gennium sie und importiert sie aus einer CSV-Datei. Auf dem Mac nutzt du einen Passwortmanager als Erweiterung; der erste Start bietet Bitwarden, 1Password und Dashlane an. Unter Linux nimmst du vorerst die App eines Passwortmanagers.

</details>

<details>
<summary><b>Wie bekomme ich eine neue Version?</b></summary>

Gennium meldet sich. Unter Windows und auf dem Mac installiert es die neue Version, wenn du zustimmst, und öffnet sich wieder mit deinen Tabs. Unter Linux öffnet die Taste die Download-Seite.

</details>

<details>
<summary><b>Wie entferne ich ihn?</b></summary>

Unter Windows über Einstellungen, Apps. Auf dem Mac ziehst du Gennium in den Papierkorb.

</details>

<a id="privacy"></a>

## Datenschutz

Gennium sendet keine Nutzungsdaten. Verlauf, Lesezeichen, Einstellungen und die Summen des CO₂-Fußabdrucks bleiben auf deinem Computer. Andere Server werden nur für das kontaktiert, was du nutzt: geöffnete oder gemerkte Websites, die Suchmaschine, den Übersetzer, den Erweiterungsladen, das gewählte DNS und GitHub für neue Versionen.

Die Web-Engine warnt vor gefährlichen Websites. Unter Windows ist das Microsoft Defender SmartScreen: Es prüft die Websites, die du öffnest, und die Dateien, die du herunterlädst, und sendet Daten darüber an Microsoft ([Datenschutzerklärung](https://aka.ms/privacy)). Auf dem Mac ist es die Prüfung von Safari, mit Google und Apple; die Adresse selbst wird nicht gesendet. Abschalten lässt sie sich in den Einstellungen unter Datenschutz. Unter Linux gibt es keine solche Prüfung.

WebView2, die Engine unter Windows, sendet außerdem Diagnosedaten an Microsoft. Wie viel, legst du in Windows unter Diagnose und Feedback fest. Stürzt eine Seite ab, behält Gennium den Bericht auf deinem Computer.

<a id="license"></a>

## Lizenz

[Apache License 2.0](../../LICENSE). Teile von anderen sind in [THIRD-PARTY.md](../../THIRD-PARTY.md) aufgeführt.
