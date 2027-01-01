<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Browser web yang ringan dan aman, ditulis dengan Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Browser web yang ringan dan aman, ditulis dengan Rust.</b><br>
Dengan langitnya sendiri dan pengukur jejak karbon dari kegiatan berselancar Anda.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <b>Bahasa Indonesia</b> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Unduh</b></a> ·
  <a href="#demo"><b>Demo</b></a> ·
  <a href="#faq"><b>Tanya jawab</b></a> ·
  <a href="#privacy"><b>Privasi</b></a> ·
  <a href="#development"><b>Pengembangan</b></a>
</p>

Gennium adalah browser gratis bersumber terbuka untuk pemakaian sehari-hari. Ia terbuka dengan cepat, memblokir iklan sejak halaman pertama, dan selalu menampilkan apa yang dipakai saat Anda berselancar: memori komputer dan CO₂ dari data yang dimuat. Anda tidak memerlukan akun, dan Gennium tidak melaporkan kegiatan Anda.

- **Ringan.** Programnya sendiri sekitar 5 MB. Tab yang ditinggalkan akan tidur, dan Anda yang menentukan seberapa banyak memori boleh dipakai Gennium.
- **Aman.** Iklan dan pelacak diblokir sejak awal, situs dibuka lewat HTTPS lebih dulu, DNS dapat dienkripsi, dan Gennium tidak mengirim data pemakaian.
- **Sadar jejak karbon.** Di sebelah meter memori terlihat berapa gram CO₂ yang diwakili data hari ini.
- **Privat saat diperlukan.** Tab Meteor menutup sendiri setelah 5 sampai 60 menit beserta riwayat dan cookie-nya.
- **Lengkap.** Mode baca, penerjemah, video di jendela kecil, unduhan yang bisa dijeda dan dilanjutkan, profil, kontainer untuk beberapa akun di satu situs, serta ekstensi dari Chrome Web Store.
- **Terbuka untuk agen AI.** Claude Code, Codex, dan lainnya dapat bekerja di tabnya sendiri setelah Anda menyalakannya dan mengizinkan tiap situs.
- **Dalam 23 bahasa**, termasuk yang ditulis dari kanan ke kiri.

**Dapatkan:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, tanpa pemasangan](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS dan Windows sudah tersedia sekarang. Linux tersedia sebagai pratinjau.

<a id="demo"></a>

## Demo

### 1 · Halaman awal

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Satu kotak untuk mencari, membuka alamat, pindah ke tab yang terbuka, atau menjalankan perintah, dengan bookmark dan halaman terakhir di bawahnya."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Halaman yang sama pada malam hari, dengan bintang di atas planetnya."></td>
</tr>
<tr>
<td><b>Windows.</b> Satu kotak untuk mencari, membuka alamat, pindah ke tab yang terbuka, atau menjalankan perintah, dengan bookmark dan halaman terakhir di bawahnya.</td>
<td><b>macOS.</b> Halaman yang sama pada malam hari, dengan bintang di atas planetnya.</td>
</tr>
</table>

### 2 · Tab seperti planet

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Tab seperti planet"></td>
<td>Tab yang sedang dibuka adalah planet bercincin. Saat halaman dimuat, sebuah bulan mengitari cincinnya. Bulan sabit menandai tab yang tidur dan menghemat memori, dan tab dalam satu grup terhubung seperti rasi bintang. Tab berada di samping atau, bila Anda lebih suka, di atas. Tiap tab menunjukkan berapa megabita yang dipakainya, dan bilah di bawah menjumlahkannya terhadap batas Anda.</td>
</tr>
</table>

### 3 · Jejak karbon

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Jejak karbon"></td>
<td>Klik daun untuk melihat hari ini, 30 hari terakhir, dan cara menghitungnya. Datanya dihitung sungguhan. Pengubahannya menjadi CO₂ adalah perkiraan menurut <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: sekitar 148 gram untuk tiap gigabita.</td>
</tr>
</table>

### 4 · Sesuaikan dengan selera

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Mode gelap. Situs tanpa mode gelap juga dapat digelapkan."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Enam wallpaper, atau gambar Anda sendiri."></td>
</tr>
<tr>
<td><b>Mode gelap.</b> Situs tanpa mode gelap juga dapat digelapkan.</td>
<td><b>Enam wallpaper</b>, atau gambar Anda sendiri.</td>
</tr>
</table>

### 5 · Bahasa Anda

<img src="../../docs/assets/readme/languages.webp" alt="Bahasa Anda" width="100%">

Gennium dimulai dalam bahasa sistem Anda, dan bahasanya dapat diganti kapan saja. Penerjemah mengubah halaman dan teks yang dipilih ke bahasa Anda.

<a id="why"></a>

## Mengapa Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Ukuran aplikasi | 19 MB | 328 MB | 641 MB |
| Waktu buka | 0,35 s | 0,39 s | 0,41 s |
| Memori tanpa situs | 84 MB | 353 MB | 198 MB |
| Memori dengan lima situs, setelah 1 menit | 934 MB | 909 MB | 842 MB |
| Memori dengan lima situs, setelah 5 menit | 456 MB | 860 MB | 800 MB |

Diukur dalam tiga putaran pada 30 dan 31 Desember 2026 di Mac dengan M5 Pro dan memori 24 GB. Tabel memuat nilai tengahnya. Setiap browser dijalankan sendiri dengan profil kosong. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Unduh

**Di Mac, satu baris adalah cara termudah.** Tempelkan di Terminal, dan Gennium terbuka tanpa peringatan dari Apple. Baris ini juga berlaku di Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Komputer Anda | Berkas | Kebutuhan |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 atau lebih baru, Apple silicon atau Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 atau 11 versi 64-bit |
| **Windows, tanpa pemasangan** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Sama; dapat dijalankan dari folder mana pun atau dari USB |
| **Windows, 32-bit** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10 versi 32-bit |
| **Linux** (pratinjau) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13, atau lebih baru: `sudo apt install ./Gennium.deb` |

Di PowerShell Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Skrip ini mengunduh berkas untuk komputer Anda, memeriksa tanda tangannya, lalu baru memasangnya. Baris yang sama juga memperbarui Gennium.

<details>
<summary><b>Pertama kali dibuka di Mac</b></summary>

Bila dipasang dengan baris di atas, Gennium langsung terbuka. Dengan image disk ada satu langkah lagi. Buka image disk, lalu seret Gennium ke folder Aplikasi. Pada pembukaan pertama, macOS memberi tahu bahwa pengembangnya tidak dapat diperiksa, karena Gennium tidak terdaftar di Apple. Buka Pengaturan Sistem, lalu Privasi & Keamanan (Privacy & Security), gulir ke bawah, dan klik tombol untuk tetap membuka (Open Anyway).

</details>

<details>
<summary><b>Pertama kali dibuka di Windows</b></summary>

Buka pemasangnya. Windows memasang Gennium, lalu Gennium terbuka sendiri. Jika Windows menampilkan peringatan biru, klik Info selengkapnya (More info), lalu Tetap jalankan (Run anyway): pemasangnya tidak memiliki sertifikat berbayar. Windows 10 mungkin juga memerlukan [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) gratis dari Microsoft.

</details>

<a id="how"></a>

## Cara kerja

Jendela, tab, menu, pengaturan, dan halaman awal digambar oleh kode Rust milik Gennium yang dipakai bersama oleh semua edisi. Halaman web ditampilkan oleh mesin milik sistem: WebKit di macOS, Microsoft WebView2 (Chromium) di Windows, dan WebKitGTK di Linux. Karena itu browser ini tidak perlu membawa mesin sendiri.

<a id="development"></a>

## Pengembangan

Anda memerlukan [Rust](https://rustup.rs/). Hasilnya ditulis ke `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Susunan proyek dan aturan perubahan ada di [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Tanya jawab

<details>
<summary><b>Apakah gratis?</b></summary>

Ya, dan kode sumbernya terbuka dengan Apache License 2.0.

</details>

<details>
<summary><b>Bagaimana saya tahu berkasnya aman?</b></summary>

GitHub membangun setiap berkas secara terbuka dari kode sumber ini, di mesinnya sendiri, dan mencatat dari versi kode mana berkas itu berasal. Siapa pun dapat memeriksanya: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium dan pemasang satu baris juga memeriksa tanda tangan yang kuncinya tidak ada di GitHub. Jadi orang yang membobol akun di sana pun tidak dapat menyusupkan berkas lain.

</details>

<details>
<summary><b>Apakah ekstensi Chrome saya berjalan?</b></summary>

Di Windows, ekstensi berjalan di mesin Chromium. Di Mac, ekstensi berjalan di WebKit; banyak yang berjalan dan beberapa tidak. Di Linux, ekstensi belum berjalan.

</details>

<details>
<summary><b>Bagaimana dengan kata sandi saya?</b></summary>

Di Windows, Gennium menyimpannya dan mengimpornya dari berkas CSV. Di Mac, gunakan pengelola sandi berupa ekstensi; pembukaan pertama menawarkan Bitwarden, 1Password, dan Dashlane. Di Linux, untuk sementara gunakan aplikasi pengelola sandi.

</details>

<details>
<summary><b>Bagaimana mendapatkan versi baru?</b></summary>

Gennium memberi tahu Anda. Di Windows dan Mac, versi baru dipasang setelah Anda setuju, lalu Gennium terbuka lagi dengan tab Anda. Di Linux, tombolnya membuka halaman unduhan.

</details>

<details>
<summary><b>Bagaimana menghapusnya?</b></summary>

Di Windows melalui Setelan, lalu Aplikasi. Di Mac, seret Gennium ke Tong Sampah.

</details>

<a id="privacy"></a>

## Privasi

Gennium tidak mengirim data pemakaian. Riwayat, bookmark, pengaturan, dan jumlah jejak karbon tetap di komputer Anda. Server lain dihubungi hanya untuk yang Anda pakai: situs yang dibuka atau ditandai, mesin pencari, penerjemah, toko ekstensi, DNS pilihan Anda, dan GitHub untuk versi baru.

Mesin web memberi peringatan tentang situs berbahaya. Di Windows, itu Microsoft Defender SmartScreen: ia memeriksa situs yang Anda buka dan berkas yang Anda unduh, lalu mengirim data tentangnya ke Microsoft ([pernyataan privasi](https://aka.ms/privacy)). Di Mac, pemeriksaannya sama dengan Safari, lewat Google dan Apple; alamatnya sendiri tidak dikirim. Anda dapat mematikannya di Pengaturan, bagian Privasi. Di Linux tidak ada pemeriksaan seperti itu.

WebView2, mesin web di Windows, juga mengirim data diagnostik ke Microsoft. Banyaknya diatur di Windows, pada Diagnostik & umpan balik. Bila sebuah halaman macet, laporannya disimpan Gennium di komputer Anda.

<a id="license"></a>

## Lisensi

[Apache License 2.0](../../LICENSE). Bagian karya pihak lain tercantum di [THIRD-PARTY.md](../../THIRD-PARTY.md).
