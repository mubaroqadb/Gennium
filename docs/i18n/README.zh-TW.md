<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: 以 Rust 撰寫的輕巧安全網頁瀏覽器。" width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>以 Rust 撰寫的輕巧安全網頁瀏覽器。</b><br>
有自己的天空，還能顯示您瀏覽網頁的碳足跡。</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <b>繁體中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>下載</b></a> ·
  <a href="#demo"><b>示範</b></a> ·
  <a href="#faq"><b>常見問題</b></a> ·
  <a href="#privacy"><b>隱私權</b></a> ·
  <a href="#development"><b>開發</b></a>
</p>

Gennium 是供日常使用的免費開放原始碼瀏覽器。它開啟迅速，從第一個頁面就封鎖廣告，並隨時顯示瀏覽的代價：電腦的記憶體，以及所載入資料的 CO₂。您不需要帳號，Gennium 也不會回報您的行為。

- **輕巧。** 程式本身約 5 MB。閒置的分頁會休眠，Gennium 能用多少記憶體由您決定。
- **安全。** 從一開始就封鎖廣告與追蹤器，網站優先透過 HTTPS 開啟，DNS 可以加密，Gennium 不會傳送使用資料。
- **了解自己的足跡。** 在記憶體計量旁，可看到今天的資料相當於多少公克 CO₂。
- **需要時保持私密。** 流星分頁會在 5 到 60 分鐘後自動關閉，並帶走它的記錄與 Cookie。
- **功能完整。** 閱讀模式、翻譯、小視窗影片、可暫停與繼續的下載、設定檔、可在同一網站使用多個帳號的容器，以及來自 Chrome Web Store 的擴充功能。
- **向 AI 代理開放。** 在您開啟並允許每個網站之後，Claude Code、Codex 等可以在自己的分頁中工作。
- **支援 23 種語言**，包括由右至左書寫的語言。

**取得：** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows 免安裝版](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS 與 Windows 現已可用，Linux 提供預覽版。

<a id="demo"></a>

## 示範

### 1 · 起始頁

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows。 一個輸入框即可搜尋、開啟網址、切換到已開啟的分頁或執行指令，下方是您的書籤與最近的頁面。"></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS。 夜間的同一頁面，行星上方繁星點點。"></td>
</tr>
<tr>
<td><b>Windows。</b> 一個輸入框即可搜尋、開啟網址、切換到已開啟的分頁或執行指令，下方是您的書籤與最近的頁面。</td>
<td><b>macOS。</b> 夜間的同一頁面，行星上方繁星點點。</td>
</tr>
</table>

### 2 · 像行星一樣的分頁

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="像行星一樣的分頁"></td>
<td>目前的分頁是一顆帶環的行星。頁面載入時，一顆月亮沿著環運行。弦月標示正在休眠、節省記憶體的分頁，同一群組的分頁則像星座一樣相連。分頁位於側邊，您也可以放在頂部。每個分頁都顯示占用多少 MB，底部的長條將其加總，並與您的上限比較。</td>
</tr>
</table>

### 3 · 碳足跡

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="碳足跡"></td>
<td>點選葉子，即可查看今天、最近 30 天以及計算方式。資料是實際計數的，不是猜測。換算為 CO₂ 則是依據 <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a> 的估算：每 GB 約 148 公克。</td>
</tr>
</table>

### 4 · 依您喜好

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="深色模式。 沒有深色模式的網站也可以變暗。"></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="六張桌布，也可以使用您自己的圖片。"></td>
</tr>
<tr>
<td><b>深色模式。</b> 沒有深色模式的網站也可以變暗。</td>
<td><b>六張桌布</b>，也可以使用您自己的圖片。</td>
</tr>
</table>

### 5 · 您的語言

<img src="../../docs/assets/readme/languages.webp" alt="您的語言" width="100%">

Gennium 以系統語言啟動，您可以隨時變更。翻譯功能可將網頁與選取的文字譯成您的語言。

<a id="why"></a>

## 為什麼選擇 Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| 應用程式大小 | 19 MB | 328 MB | 641 MB |
| 開啟時間 | 0.35 s | 0.39 s | 0.41 s |
| 未開啟網站時的記憶體 | 84 MB | 353 MB | 198 MB |
| 開啟五個網站，1 分鐘後的記憶體 | 934 MB | 909 MB | 842 MB |
| 開啟五個網站，5 分鐘後的記憶體 | 456 MB | 860 MB | 800 MB |

於 2026 年 12 月 30 日和 31 日在配備 M5 Pro 與 24 GB 記憶體的 Mac 上測量三輪。表中為中位數。每個瀏覽器皆單獨執行，並使用空白設定檔。 [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## 下載

**在 Mac 上，一行指令最簡單。** 將它貼到「終端機」中，Gennium 開啟時就不會出現 Apple 的警告。它也適用於 Linux：

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| 您的電腦 | 檔案 | 需求 |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 或以上版本，Apple silicon 或 Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64 位元 Windows 10 或 11 |
| **Windows 免安裝版** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | 同上；可從任何資料夾或 USB 隨身碟執行 |
| **Windows 32 位元** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32 位元 Windows 10 |
| **Linux** (預覽版) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04、Debian 13 或以上版本: `sudo apt install ./Gennium.deb` |

在 Windows 的 PowerShell 中：

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

指令碼會下載適合您電腦的檔案，檢查簽章，確認無誤後才安裝。同一行指令也可用來更新 Gennium。

<details>
<summary><b>在 Mac 上首次開啟</b></summary>

用上面的指令安裝後，Gennium 可直接開啟。使用磁碟映像檔則需要多一步。開啟磁碟映像檔，將 Gennium 拖入「應用程式」資料夾。首次開啟時，macOS 會表示無法驗證開發者，因為 Gennium 未向 Apple 註冊。請開啟「系統設定」，進入「隱私權與安全性」，向下捲動並點選「強制打開」（Open Anyway）。

</details>

<details>
<summary><b>在 Windows 上首次開啟</b></summary>

開啟安裝程式，Windows 會安裝 Gennium，然後自動開啟它。如果 Windows 顯示藍色警告，請點選「其他資訊」（More info），再點選「仍要執行」（Run anyway）：安裝程式沒有付費憑證。Windows 10 可能還需要 Microsoft 免費的 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。

</details>

<a id="how"></a>

## 運作方式

視窗、分頁、選單、設定與起始頁由 Gennium 自己的 Rust 程式碼繪製，所有版本共用。網頁由系統的引擎呈現：macOS 上是 WebKit，Windows 上是 Microsoft WebView2（Chromium），Linux 上是 WebKitGTK。因此瀏覽器不需自帶引擎。

<a id="development"></a>

## 開發

您需要 [Rust](https://rustup.rs/)。結果會寫入 `dist/`。

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

專案結構與修改規則請見 [CONTRIBUTING.md](../../CONTRIBUTING.md)。

<a id="faq"></a>

## 常見問題

<details>
<summary><b>它是免費的嗎？</b></summary>

是的，原始碼依 Apache License 2.0 開放。

</details>

<details>
<summary><b>我怎麼知道這些檔案是安全的？</b></summary>

每個檔案都由 GitHub 在自己的機器上，用這份原始碼公開建置，並記錄它來自哪個版本的程式碼。任何人都可以查證：`gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`。Gennium 和一行指令安裝程式還會檢查簽章，而簽章的金鑰不在 GitHub 上。因此，即使有人侵入那裡的帳號，也無法混入別的檔案。

</details>

<details>
<summary><b>我的 Chrome 擴充功能能用嗎？</b></summary>

在 Windows 上，它們在 Chromium 引擎中執行。在 Mac 上，它們在 WebKit 中執行，許多可用，有些不行。在 Linux 上目前還不能執行。

</details>

<details>
<summary><b>我的密碼怎麼辦？</b></summary>

在 Windows 上，Gennium 會儲存密碼，並可從 CSV 檔案匯入。在 Mac 上，請使用擴充功能形式的密碼管理員；首次啟動時會提供 Bitwarden、1Password 與 Dashlane。在 Linux 上，請暫時使用密碼管理器的應用程式。

</details>

<details>
<summary><b>如何取得新版本？</b></summary>

Gennium 會通知您。在 Windows 和 Mac 上，經您同意後安裝新版本，然後重新開啟並保留分頁。在 Linux 上，按鈕會開啟下載頁面。

</details>

<details>
<summary><b>如何移除？</b></summary>

在 Windows 上，透過「設定」中的「應用程式」。在 Mac 上，將 Gennium 拖到垃圾桶。

</details>

<a id="privacy"></a>

## 隱私權

Gennium 不會傳送使用資料。瀏覽記錄、書籤、設定與碳足跡總計都留在您的電腦上。只有在您使用相應功能時，它才會聯絡其他伺服器：您開啟或加入書籤的網站、搜尋引擎、翻譯、擴充功能商店、您選擇的 DNS，以及查詢新版本的 GitHub。

網頁引擎會對危險網站發出警告。在 Windows 上，這是 Microsoft Defender SmartScreen：它會檢查您開啟的網站與下載的檔案，並將相關資料傳送給 Microsoft（[隱私權聲明](https://aka.ms/privacy)）。在 Mac 上，檢查方式與 Safari 相同，透過 Google 與 Apple 進行，不會傳送網址本身。您可以在「設定」的「隱私權」中將其關閉。Linux 上沒有這種檢查。

Windows 上的引擎 WebView2 也會將診斷資料傳送給 Microsoft，多寡由 Windows 的「診斷與意見反應」決定。頁面當機時，Gennium 會將報告留在您的電腦上。

<a id="license"></a>

## 授權

[Apache License 2.0](../../LICENSE). 他人的組成部分列於 [THIRD-PARTY.md](../../THIRD-PARTY.md)。
