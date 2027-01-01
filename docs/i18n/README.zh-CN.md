<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: 用 Rust 编写的轻巧安全的网页浏览器。" width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>用 Rust 编写的轻巧安全的网页浏览器。</b><br>
有自己的天空，还能显示您浏览网页的碳足迹。</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <b>简体中文</b> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>下载</b></a> ·
  <a href="#demo"><b>演示</b></a> ·
  <a href="#faq"><b>常见问题</b></a> ·
  <a href="#privacy"><b>隐私</b></a> ·
  <a href="#development"><b>开发</b></a>
</p>

Gennium 是一款供日常使用的免费开源浏览器。它启动迅速，从第一个页面起就拦截广告，并始终显示浏览的代价：电脑的内存，以及所加载数据的 CO₂。您不需要帐号，Gennium 也不会报告您的行为。

- **轻巧。** 程序本身约 5 MB。闲置的标签页会休眠，Gennium 能用多少内存由您决定。
- **安全。** 从一开始就拦截广告和跟踪器，网站优先通过 HTTPS 打开，DNS 可以加密，Gennium 不发送使用数据。
- **了解自己的足迹。** 在内存表旁边，可以看到今天的数据相当于多少克 CO₂。
- **需要时保持私密。** 流星标签页会在 5 到 60 分钟后自动关闭，并带走它的历史记录和 Cookie。
- **功能齐全。** 阅读模式、翻译、小窗视频、可暂停和继续的下载、用户配置、可在同一网站使用多个帐号的容器，以及来自 Chrome Web Store 的扩展程序。
- **向 AI 智能体开放。** 在您开启并允许每个网站之后，Claude Code、Codex 等可以在自己的标签页中工作。
- **支持 23 种语言**，包括从右到左书写的语言。

**获取：** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows 免安装版](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS 和 Windows 现已可用，Linux 提供预览版。

<a id="demo"></a>

## 演示

### 1 · 起始页

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows。 一个输入框即可搜索、打开网址、切换到已打开的标签页或执行命令，下方是您的书签和最近的页面。"></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS。 夜间的同一页面，行星上方繁星点点。"></td>
</tr>
<tr>
<td><b>Windows。</b> 一个输入框即可搜索、打开网址、切换到已打开的标签页或执行命令，下方是您的书签和最近的页面。</td>
<td><b>macOS。</b> 夜间的同一页面，行星上方繁星点点。</td>
</tr>
</table>

### 2 · 像行星一样的标签页

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="像行星一样的标签页"></td>
<td>当前标签页是一颗带环的行星。页面加载时，一颗月亮沿着环运行。月牙标记正在休眠、节省内存的标签页，同一组的标签页像星座一样相连。标签页位于侧边，您也可以放在顶部。每个标签页都显示占用多少 MB，底部的长条将其相加，并与您的上限对比。</td>
</tr>
</table>

### 3 · 碳足迹

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="碳足迹"></td>
<td>点击叶子，可查看今天、最近 30 天以及计算方法。数据是实际计数的，不是猜测。换算为 CO₂ 则是依据 <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a> 的估算：每 GB 约 148 克。</td>
</tr>
</table>

### 4 · 随您喜好

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="深色模式。 没有深色模式的网站也可以变暗。"></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="六张壁纸，也可以用您自己的图片。"></td>
</tr>
<tr>
<td><b>深色模式。</b> 没有深色模式的网站也可以变暗。</td>
<td><b>六张壁纸</b>，也可以用您自己的图片。</td>
</tr>
</table>

### 5 · 您的语言

<img src="../../docs/assets/readme/languages.webp" alt="您的语言" width="100%">

Gennium 以系统语言启动，您可以随时更改。翻译功能可将网页和所选文字译成您的语言。

<a id="why"></a>

## 为什么选择 Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| 应用大小 | 19 MB | 328 MB | 641 MB |
| 打开时间 | 0.35 s | 0.39 s | 0.41 s |
| 未打开网站时的内存 | 84 MB | 353 MB | 198 MB |
| 打开五个网站，1 分钟后的内存 | 934 MB | 909 MB | 842 MB |
| 打开五个网站，5 分钟后的内存 | 456 MB | 860 MB | 800 MB |

于 2026 年 12 月 30 日和 31 日在配备 M5 Pro 和 24 GB 内存的 Mac 上测量三轮。表中为中位数。每个浏览器均单独运行，并使用空白配置。 [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## 下载

**在 Mac 上，一行命令最简单。** 将它粘贴到“终端”中，Gennium 打开时就不会出现 Apple 的警告。它也适用于 Linux：

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| 您的电脑 | 文件 | 要求 |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 或更高版本，Apple silicon 或 Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64 位 Windows 10 或 11 |
| **Windows 免安装版** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | 同上；可从任意文件夹或 USB 盘运行 |
| **Windows 32 位** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32 位 Windows 10 |
| **Linux** (预览版) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04、Debian 13 或更高版本: `sudo apt install ./Gennium.deb` |

在 Windows 的 PowerShell 中：

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

脚本会下载适合您电脑的文件，检查签名，确认无误后才安装。同一行命令也可用来更新 Gennium。

<details>
<summary><b>在 Mac 上首次打开</b></summary>

用上面的命令安装后，Gennium 可直接打开。使用磁盘映像则需要多一步。打开磁盘映像，将 Gennium 拖入“应用程序”文件夹。首次打开时，macOS 会提示无法验证开发者，因为 Gennium 未在 Apple 注册。请打开“系统设置”，进入“隐私与安全性”，向下滚动并点击“仍要打开”（Open Anyway）。

</details>

<details>
<summary><b>在 Windows 上首次打开</b></summary>

打开安装程序，Windows 会安装 Gennium，然后自动打开它。如果 Windows 显示蓝色警告，请点击“更多信息”（More info），再点击“仍要运行”（Run anyway）：安装程序没有付费证书。Windows 10 可能还需要 Microsoft 免费的 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。

</details>

<a id="how"></a>

## 工作原理

窗口、标签页、菜单、设置和起始页由 Gennium 自己的 Rust 代码绘制，所有版本共用。网页由系统的引擎呈现：macOS 上是 WebKit，Windows 上是 Microsoft WebView2（Chromium），Linux 上是 WebKitGTK。因此浏览器无需自带引擎。

<a id="development"></a>

## 开发

您需要 [Rust](https://rustup.rs/)。结果会写入 `dist/`。

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

项目结构和修改规则见 [CONTRIBUTING.md](../../CONTRIBUTING.md)。

<a id="faq"></a>

## 常见问题

<details>
<summary><b>它是免费的吗？</b></summary>

是的，源代码依据 Apache License 2.0 开放。

</details>

<details>
<summary><b>我怎么知道这些文件是安全的？</b></summary>

每个文件都由 GitHub 在自己的机器上，用这份源代码公开构建，并记录它来自哪个版本的代码。任何人都可以核实：`gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`。Gennium 和一行命令安装程序还会检查签名，而签名的密钥不在 GitHub 上。因此，即使有人侵入那里的账号，也无法混入别的文件。

</details>

<details>
<summary><b>我的 Chrome 扩展程序能用吗？</b></summary>

在 Windows 上，它们在 Chromium 引擎中运行。在 Mac 上，它们在 WebKit 中运行，许多可用，有些不行。在 Linux 上暂时还不能运行。

</details>

<details>
<summary><b>我的密码怎么办？</b></summary>

在 Windows 上，Gennium 会保存密码，并可从 CSV 文件导入。在 Mac 上，请使用扩展程序形式的密码管理器；首次启动时会提供 Bitwarden、1Password 和 Dashlane。在 Linux 上，请暂时使用密码管理器的应用。

</details>

<details>
<summary><b>如何获取新版本？</b></summary>

Gennium 会通知您。在 Windows 和 Mac 上，经您同意后安装新版本，然后重新打开并保留标签页。在 Linux 上，按钮会打开下载页面。

</details>

<details>
<summary><b>如何卸载？</b></summary>

在 Windows 上，通过“设置”中的“应用”。在 Mac 上，将 Gennium 拖到废纸篓。

</details>

<a id="privacy"></a>

## 隐私

Gennium 不发送使用数据。历史记录、书签、设置和碳足迹总计都留在您的电脑上。只有在您使用相应功能时，它才会联系其他服务器：您打开或收藏的网站、搜索引擎、翻译、扩展商店、您选择的 DNS，以及查询新版本的 GitHub。

网页引擎会对危险网站发出警告。在 Windows 上，这是 Microsoft Defender SmartScreen：它会检查您打开的网站和下载的文件，并向 Microsoft 发送相关数据（[隐私声明](https://aka.ms/privacy)）。在 Mac 上，检查方式与 Safari 相同，通过 Google 和 Apple 进行，不会发送网址本身。您可以在“设置”的“隐私”中将其关闭。Linux 上没有这种检查。

Windows 上的引擎 WebView2 还会向 Microsoft 发送诊断数据，多少由 Windows 的“诊断和反馈”决定。页面崩溃时，Gennium 会把报告留在您的电脑上。

<a id="license"></a>

## 许可证

[Apache License 2.0](../../LICENSE). 他人的组成部分列于 [THIRD-PARTY.md](../../THIRD-PARTY.md)。
