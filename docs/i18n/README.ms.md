<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Pelayar web yang ringan dan selamat, ditulis dalam Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Pelayar web yang ringan dan selamat, ditulis dalam Rust.</b><br>
Dengan langitnya sendiri dan meter untuk jejak karbon pelayaran anda.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <b>Bahasa Melayu</b> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Muat turun</b></a> ·
  <a href="#demo"><b>Demo</b></a> ·
  <a href="#faq"><b>Soalan lazim</b></a> ·
  <a href="#privacy"><b>Privasi</b></a> ·
  <a href="#development"><b>Pembangunan</b></a>
</p>

Gennium ialah pelayar percuma bersumber terbuka untuk kegunaan harian. Ia dibuka dengan pantas, menyekat iklan dari halaman pertama, dan sentiasa menunjukkan apa yang digunakan semasa anda melayari web: memori komputer dan CO₂ daripada data yang dimuatkan. Anda tidak memerlukan akaun, dan Gennium tidak melaporkan aktiviti anda.

- **Ringan.** Programnya sendiri kira-kira 5 MB. Tab yang ditinggalkan akan tidur, dan anda menentukan berapa banyak memori yang boleh digunakan oleh Gennium.
- **Selamat.** Iklan dan penjejak disekat dari mula, laman dibuka melalui HTTPS dahulu, DNS boleh disulitkan, dan Gennium tidak menghantar data penggunaan.
- **Peka terhadap jejaknya.** Di sebelah meter memori, anda melihat berapa gram CO₂ yang diwakili oleh data hari ini.
- **Peribadi apabila perlu.** Tab Meteor menutup sendiri selepas 5 hingga 60 minit bersama sejarah dan kukinya.
- **Lengkap.** Mod pembaca, penterjemah, video dalam tetingkap kecil, muat turun yang boleh dijeda dan disambung, profil, bekas untuk beberapa akaun pada satu laman, serta sambungan daripada Chrome Web Store.
- **Terbuka kepada ejen AI.** Claude Code, Codex dan yang lain boleh bekerja dalam tab sendiri selepas anda menghidupkannya dan membenarkan setiap laman.
- **Dalam 23 bahasa**, termasuk yang ditulis dari kanan ke kiri.

**Dapatkannya:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, tanpa pemasangan](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS dan Windows sudah tersedia sekarang. Linux tersedia sebagai pratonton.

<a id="demo"></a>

## Demo

### 1 · Halaman permulaan

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Satu kotak untuk mencari, membuka alamat, beralih ke tab yang terbuka atau menjalankan arahan, dengan penanda buku dan halaman terkini di bawahnya."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Halaman yang sama pada waktu malam, dengan bintang di atas planet."></td>
</tr>
<tr>
<td><b>Windows.</b> Satu kotak untuk mencari, membuka alamat, beralih ke tab yang terbuka atau menjalankan arahan, dengan penanda buku dan halaman terkini di bawahnya.</td>
<td><b>macOS.</b> Halaman yang sama pada waktu malam, dengan bintang di atas planet.</td>
</tr>
</table>

### 2 · Tab seperti planet

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Tab seperti planet"></td>
<td>Tab di hadapan ialah planet bergelang. Semasa halaman dimuatkan, sebuah bulan bergerak di sepanjang gelangnya. Bulan sabit menandakan tab yang tidur dan menjimatkan memori, dan tab dalam satu kumpulan disambungkan seperti buruj. Tab berada di sisi atau, jika anda mahu, di atas. Setiap tab menunjukkan berapa megabait yang digunakannya, dan bar di bawah menjumlahkannya berbanding had anda.</td>
</tr>
</table>

### 3 · Jejak karbon

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Jejak karbon"></td>
<td>Klik daun untuk melihat hari ini, 30 hari lalu dan cara pengiraannya. Data dikira, bukan diteka. Penukarannya kepada CO₂ ialah anggaran mengikut <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: kira-kira 148 gram bagi setiap gigabait.</td>
</tr>
</table>

### 4 · Jadikan milik anda

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Mod gelap. Laman tanpa mod gelap juga boleh digelapkan."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Enam kertas dinding, atau gambar anda sendiri."></td>
</tr>
<tr>
<td><b>Mod gelap.</b> Laman tanpa mod gelap juga boleh digelapkan.</td>
<td><b>Enam kertas dinding</b>, atau gambar anda sendiri.</td>
</tr>
</table>

### 5 · Bahasa anda

<img src="../../docs/assets/readme/languages.webp" alt="Bahasa anda" width="100%">

Gennium bermula dalam bahasa sistem anda, dan anda boleh menukarnya pada bila-bila masa. Penterjemah menukar halaman dan teks yang dipilih ke bahasa anda.

<a id="why"></a>

## Mengapa Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Saiz aplikasi | 19 MB | 328 MB | 641 MB |
| Masa untuk dibuka | 0.35 s | 0.39 s | 0.41 s |
| Memori tanpa laman web | 84 MB | 353 MB | 198 MB |
| Memori dengan lima laman web, selepas 1 minit | 934 MB | 909 MB | 842 MB |
| Memori dengan lima laman web, selepas 5 minit | 456 MB | 860 MB | 800 MB |

Diukur dalam tiga pusingan pada 30 dan 31 Disember 2026 pada Mac dengan M5 Pro dan memori 24 GB. Jadual menunjukkan nilai tengahnya. Setiap pelayar dijalankan bersendirian dengan profil kosong. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Muat turun

**Pada Mac, satu baris ialah cara paling mudah.** Tampalkannya dalam Terminal, dan Gennium dibuka tanpa amaran daripada Apple. Baris ini juga berfungsi pada Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Komputer anda | Fail | Keperluan |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 atau lebih baharu, Apple silicon atau Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 atau 11 versi 64-bit |
| **Windows, tanpa pemasangan** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Sama; berjalan dari mana-mana folder atau pemacu USB |
| **Windows, 32-bit** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10 versi 32-bit |
| **Linux** (pratonton) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 atau lebih baharu: `sudo apt install ./Gennium.deb` |

Dalam PowerShell Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Skrip ini memuat turun fail untuk komputer anda, menyemak tandatangannya, dan hanya selepas itu memasangnya. Baris yang sama juga mengemas kini Gennium.

<details>
<summary><b>Kali pertama dibuka pada Mac</b></summary>

Jika dipasang dengan baris di atas, Gennium terus dibuka. Dengan imej cakera, ada satu langkah lagi. Buka imej cakera dan seret Gennium ke folder Aplikasi. Pada kali pertama, macOS menyatakan bahawa ia tidak dapat menyemak pembangunnya kerana Gennium tidak berdaftar dengan Apple. Buka Tetapan Sistem, kemudian Privasi & Keselamatan (Privacy & Security), tatal ke bawah dan klik butang untuk tetap membukanya (Open Anyway).

</details>

<details>
<summary><b>Kali pertama dibuka pada Windows</b></summary>

Buka pemasang. Windows memasang Gennium, kemudian Gennium terbuka sendiri. Jika Windows memaparkan amaran biru, klik maklumat lanjut (More info), kemudian jalankan juga (Run anyway): pemasangnya tiada sijil berbayar. Windows 10 mungkin juga memerlukan [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) percuma daripada Microsoft.

</details>

<a id="how"></a>

## Cara ia berfungsi

Tetingkap, tab, menu, tetapan dan halaman permulaan dilukis oleh kod Rust milik Gennium yang dikongsi oleh semua edisi. Halaman web dipaparkan oleh enjin sistem: WebKit pada macOS, Microsoft WebView2 (Chromium) pada Windows dan WebKitGTK pada Linux. Jadi tiada enjin perlu disertakan bersama pelayar.

<a id="development"></a>

## Pembangunan

Anda memerlukan [Rust](https://rustup.rs/). Hasilnya ditulis ke `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Susunan projek dan peraturan perubahan terdapat dalam [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Soalan lazim

<details>
<summary><b>Adakah ia percuma?</b></summary>

Ya, dan kod sumbernya terbuka di bawah Apache License 2.0.

</details>

<details>
<summary><b>Bagaimanakah saya tahu bahawa fail ini selamat?</b></summary>

GitHub membina setiap fail secara terbuka daripada kod sumber ini, pada mesinnya sendiri, dan merekodkan versi kod asalnya. Sesiapa sahaja boleh menyemaknya: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium dan pemasang satu baris turut menyemak tandatangan yang kuncinya tiada di GitHub. Jadi, orang yang menceroboh akaun di sana pun tidak dapat menyeludup fail lain.

</details>

<details>
<summary><b>Adakah sambungan Chrome saya berfungsi?</b></summary>

Pada Windows, sambungan berjalan dalam enjin Chromium. Pada Mac, sambungan berjalan dalam WebKit; banyak yang berfungsi dan sesetengahnya tidak. Pada Linux, sambungan belum berfungsi.

</details>

<details>
<summary><b>Bagaimana dengan kata laluan saya?</b></summary>

Pada Windows, Gennium menyimpannya dan mengimportnya daripada fail CSV. Pada Mac, gunakan pengurus kata laluan sebagai sambungan; pembukaan pertama menawarkan Bitwarden, 1Password dan Dashlane. Pada Linux, gunakan aplikasi pengurus kata laluan buat masa ini.

</details>

<details>
<summary><b>Bagaimana mendapatkan versi baharu?</b></summary>

Gennium memberitahu anda. Pada Windows dan Mac, versi baharu dipasang apabila anda bersetuju, kemudian Gennium dibuka semula dengan tab anda. Pada Linux, butangnya membuka halaman muat turun.

</details>

<details>
<summary><b>Bagaimana membuangnya?</b></summary>

Pada Windows melalui Tetapan, kemudian Aplikasi. Pada Mac, seret Gennium ke Tong Sampah.

</details>

<a id="privacy"></a>

## Privasi

Gennium tidak menghantar data penggunaan. Sejarah, penanda buku, tetapan dan jumlah jejak karbon kekal pada komputer anda. Pelayan lain dihubungi hanya untuk perkara yang anda gunakan: laman web yang dibuka atau ditanda, enjin carian, penterjemah, kedai sambungan, DNS pilihan anda, dan GitHub untuk versi baharu.

Enjin web memberi amaran tentang laman berbahaya. Pada Windows, ini ialah Microsoft Defender SmartScreen: ia memeriksa laman yang anda buka dan fail yang anda muat turun, dan menghantar data tentangnya kepada Microsoft ([pernyataan privasi](https://aka.ms/privacy)). Pada Mac, pemeriksaannya sama seperti Safari, dengan Google dan Apple; alamat itu sendiri tidak dihantar. Anda boleh mematikannya dalam Tetapan, bahagian Privasi. Pada Linux tiada pemeriksaan seperti itu.

WebView2, enjin pada Windows, juga menghantar data diagnostik kepada Microsoft. Jumlahnya ditetapkan dalam Windows, di Diagnostik & maklum balas. Apabila sesebuah halaman ranap, Gennium menyimpan laporannya pada komputer anda.

<a id="license"></a>

## Lesen

[Apache License 2.0](../../LICENSE). Bahagian oleh pihak lain disenaraikan dalam [THIRD-PARTY.md](../../THIRD-PARTY.md).
