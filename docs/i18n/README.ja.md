<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Rust で書かれた、軽くて安全なウェブブラウザー。" width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Rust で書かれた、軽くて安全なウェブブラウザー。</b><br>
自分だけの空と、閲覧のカーボンフットプリントを示すメーターを備えています。</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>ダウンロード</b></a> ·
  <a href="#demo"><b>デモ</b></a> ·
  <a href="#faq"><b>よくある質問</b></a> ·
  <a href="#privacy"><b>プライバシー</b></a> ·
  <a href="#development"><b>開発</b></a>
</p>

Gennium は、毎日使える無料のオープンソースブラウザーです。すばやく起動し、最初のページから広告をブロックし、閲覧にかかるものをいつも表示します。コンピューターのメモリと、読み込んだデータの CO₂ です。アカウントは不要で、Gennium があなたの行動を報告することはありません。

- **軽い。** プログラム本体は約 5 MB です。使っていないタブはスリープし、Gennium が使えるメモリの量はあなたが決めます。
- **安全。** 広告とトラッカーは最初からブロックされ、サイトはまず HTTPS で開き、DNS は暗号化でき、Gennium は利用データを送信しません。
- **足跡がわかる。** メモリメーターの隣に、今日のデータが何グラムの CO₂ に当たるかが表示されます。
- **必要なときはプライベートに。** メテオタブは 5～60 分後に自動で閉じ、履歴と Cookie も一緒に消えます。
- **ひととおり揃う。** リーダーモード、翻訳、小窓の動画、一時停止と再開ができるダウンロード、プロファイル、同じサイトで複数のアカウントを使えるコンテナー、Chrome Web Store の拡張機能。
- **AI エージェントに対応。** オンにしてサイトごとに許可すると、Claude Code や Codex などが専用のタブで作業できます。
- **23 の言語に対応**。右から左に書く言語も含みます。

**入手：** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows（インストール不要）](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS 版と Windows 版を公開中です。Linux 版はプレビューとして利用できます。

<a id="demo"></a>

## デモ

### 1 · スタートページ

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows。 検索、アドレスを開く、開いているタブへの切り替え、コマンドの実行が 1 つの入力欄でできます。その下にはブックマークと最近のページが並びます。"></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS。 夜の同じページです。惑星の上に星が出ています。"></td>
</tr>
<tr>
<td><b>Windows。</b> 検索、アドレスを開く、開いているタブへの切り替え、コマンドの実行が 1 つの入力欄でできます。その下にはブックマークと最近のページが並びます。</td>
<td><b>macOS。</b> 夜の同じページです。惑星の上に星が出ています。</td>
</tr>
</table>

### 2 · 惑星のようなタブ

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="惑星のようなタブ"></td>
<td>手前のタブは環のある惑星です。ページの読み込み中は月が環を巡ります。三日月はスリープしてメモリを節約しているタブの印で、同じグループのタブは星座のように結ばれます。タブは横に並び、上に置くこともできます。各タブには使っているメモリが MB で表示され、下のバーがその合計を上限と比べて示します。</td>
</tr>
</table>

### 3 · カーボンフットプリント

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="カーボンフットプリント"></td>
<td>葉をクリックすると、今日、過去 30 日間、計算方法を確認できます。データ量は推測ではなく実測です。CO₂ への換算は <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a> による推定で、1 ギガバイトあたり約 148 グラムです。</td>
</tr>
</table>

### 4 · 自分好みに

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="ダークモード。 ダークモードのないサイトも暗くできます。"></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="6 つの壁紙。自分の画像も使えます。"></td>
</tr>
<tr>
<td><b>ダークモード。</b> ダークモードのないサイトも暗くできます。</td>
<td><b>6 つの壁紙</b>。自分の画像も使えます。</td>
</tr>
</table>

### 5 · あなたの言語で

<img src="../../docs/assets/readme/languages.webp" alt="あなたの言語で" width="100%">

Gennium はシステムの言語で起動し、いつでも変更できます。翻訳機能は、ページや選択した文章をあなたの言語にします。

<a id="why"></a>

## Gennium を選ぶ理由

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| アプリのサイズ | 19 MB | 328 MB | 641 MB |
| 起動時間 | 0.35 s | 0.39 s | 0.41 s |
| サイトを開いていないときのメモリ | 84 MB | 353 MB | 198 MB |
| 5 サイトを開いて 1 分後のメモリ | 934 MB | 909 MB | 842 MB |
| 5 サイトを開いて 5 分後のメモリ | 456 MB | 860 MB | 800 MB |

2026 年 12 月 30 日と 31 日に、M5 Pro と 24 GB のメモリを搭載した Mac で 3 回計測しました。表の値は中央値です。各ブラウザーは空のプロファイルで単独で動かしました。 [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## ダウンロード

**Mac では 1 行のコマンドがいちばん簡単です。** ターミナルに貼り付けると、Gennium は Apple の警告なしで開きます。Linux でも使えます：

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| お使いのコンピューター | ファイル | 必要なもの |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 以降、Apple silicon または Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64 ビット版の Windows 10 または 11 |
| **Windows（インストール不要）** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | 同上。どのフォルダーや USB ドライブからでも動きます |
| **Windows（32 ビット版）** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32 ビット版の Windows 10 |
| **Linux** (プレビュー) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04、Debian 13 以降: `sudo apt install ./Gennium.deb` |

Windows の PowerShell で：

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

スクリプトはお使いのパソコンに合うファイルをダウンロードし、署名を確認してからインストールします。同じ 1 行で Gennium の更新もできます。

<details>
<summary><b>Mac で初めて開くとき</b></summary>

上の 1 行でインストールした場合、Gennium はそのまま開きます。ディスクイメージの場合は、もう一手間かかります。ディスクイメージを開き、Gennium を「アプリケーション」フォルダーにドラッグします。初回は、Gennium が Apple に登録されていないため、開発元を確認できないと macOS が表示します。「システム設定」の「プライバシーとセキュリティ」を開き、下にスクロールして「このまま開く」（Open Anyway）をクリックしてください。

</details>

<details>
<summary><b>Windows で初めて開くとき</b></summary>

インストーラーを開くと、Windows が Gennium をインストールし、自動的に起動します。Windows が青い警告を表示したら、「詳細情報」（More info）、「実行」（Run anyway）の順にクリックします。インストーラーに有料の証明書がないためです。Windows 10 では、Microsoft の無料の [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) も必要になることがあります。

</details>

<a id="how"></a>

## しくみ

ウィンドウ、タブ、メニュー、設定、スタートページは、すべてのエディションが共有する Gennium 独自の Rust コードで描かれます。ウェブページはシステムのエンジンが表示します。macOS では WebKit、Windows では Microsoft WebView2（Chromium）、Linux では WebKitGTK です。そのためブラウザーにエンジンを同梱する必要がありません。

<a id="development"></a>

## 開発

[Rust](https://rustup.rs/) が必要です。結果は `dist/` に書き出されます。

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

プロジェクトの構成と変更のルールは [CONTRIBUTING.md](../../CONTRIBUTING.md) にあります。

<a id="faq"></a>

## よくある質問

<details>
<summary><b>無料ですか？</b></summary>

はい。ソースコードも Apache License 2.0 で公開されています。

</details>

<details>
<summary><b>ファイルが安全だとどうすればわかりますか？</b></summary>

どのファイルも、GitHub が自社のマシン上でこのソースコードから公開の場でビルドし、どの版のコードから作られたかを記録しています。これは誰でも確認できます：`gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`。Gennium と 1 行のインストーラーは署名も確認しますが、その鍵は GitHub 上にはありません。そのため、GitHub のアカウントに侵入した人でも別のファイルを紛れ込ませることはできません。

</details>

<details>
<summary><b>Chrome の拡張機能は動きますか？</b></summary>

Windows では Chromium エンジンで動きます。Mac では WebKit で動き、多くは使えますが、使えないものもあります。Linux ではまだ動きません。

</details>

<details>
<summary><b>パスワードはどうなりますか？</b></summary>

Windows では Gennium が保存し、CSV ファイルから取り込めます。Mac では拡張機能のパスワードマネージャーを使ってください。初回起動時に Bitwarden、1Password、Dashlane を選べます。Linux では、当面はパスワードマネージャーのアプリをお使いください。

</details>

<details>
<summary><b>新しいバージョンはどう入手しますか？</b></summary>

Gennium が知らせます。Windows と Mac では、同意すると新しいバージョンをインストールし、タブをそのままにして開き直します。Linux ではボタンでダウンロードページが開きます。

</details>

<details>
<summary><b>削除するには？</b></summary>

Windows では「設定」の「アプリ」から。Mac では Gennium をゴミ箱にドラッグします。

</details>

<a id="privacy"></a>

## プライバシー

Gennium は利用データを送信しません。履歴、ブックマーク、設定、カーボンフットプリントの合計はコンピューターの中に残ります。ほかのサーバーに接続するのは、使うものに必要なときだけです。開いた、または登録したサイト、検索エンジン、翻訳、拡張機能のストア、選んだ DNS、そして新しいバージョンの確認に使う GitHub です。

危険なサイトについてはウェブエンジンが警告します。Windows では Microsoft Defender SmartScreen が、開いたサイトとダウンロードしたファイルを確認し、それに関するデータを Microsoft に送信します（[プライバシーに関する声明](https://aka.ms/privacy)）。Mac では Safari と同じく Google と Apple で確認し、アドレス自体は送信しません。「設定」の「プライバシー」でオフにできます。Linux にはこの確認はありません。

Windows のエンジンである WebView2 は、診断データも Microsoft に送信します。その範囲は Windows の「診断とフィードバック」で設定します。ページがクラッシュしたときの報告は、Gennium がコンピューターの中に残します。

<a id="license"></a>

## ライセンス

[Apache License 2.0](../../LICENSE). 第三者の部分は [THIRD-PARTY.md](../../THIRD-PARTY.md) に記載しています。
