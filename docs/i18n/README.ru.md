<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Лёгкий и безопасный веб-браузер, написанный на Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Лёгкий и безопасный веб-браузер, написанный на Rust.</b><br>
Со своим небом и индикатором углеродного следа вашего просмотра.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <b>Русский</b> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Скачать</b></a> ·
  <a href="#demo"><b>Демонстрация</b></a> ·
  <a href="#faq"><b>Вопросы</b></a> ·
  <a href="#privacy"><b>Конфиденциальность</b></a> ·
  <a href="#development"><b>Разработка</b></a>
</p>

Gennium: бесплатный браузер с открытым кодом на каждый день. Он быстро открывается, блокирует рекламу с первой страницы и всегда показывает, чего стоит просмотр: память компьютера и CO₂ загруженных данных. Учётная запись не нужна, и Gennium никому не сообщает, что вы делаете.

- **Лёгкий.** Сама программа занимает около 5 МБ. Оставленные вкладки засыпают, а вы решаете, сколько памяти может занять Gennium.
- **Безопасный.** Реклама и трекеры блокируются с самого начала, сайты сначала открываются по HTTPS, DNS можно шифровать, а Gennium не отправляет данных об использовании.
- **Знает свой след.** Рядом с индикатором памяти видно, скольким граммам CO₂ соответствуют сегодняшние данные.
- **Приватный, когда нужно.** Вкладка «Метеор» сама закрывается через 5–60 минут вместе с историей и файлами cookie.
- **Полный.** Режим чтения, переводчик, видео в маленьком окне, загрузки с паузой и продолжением, профили, контейнеры для нескольких аккаунтов на одном сайте и расширения из Chrome Web Store.
- **Открыт для ИИ-агентов.** Claude Code, Codex и другие могут работать в собственных вкладках, когда вы их включите и разрешите каждый сайт.
- **На 23 языках**, в том числе с письмом справа налево.

**Получить:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, без установки](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS и Windows доступны уже сейчас. Linux доступен как предварительная версия.

<a id="demo"></a>

## Демонстрация

### 1 · Стартовая страница

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Одно поле, чтобы искать, открыть адрес, перейти к открытой вкладке или выполнить команду, а под ним закладки и последние страницы."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Та же страница ночью, со звёздами над планетой."></td>
</tr>
<tr>
<td><b>Windows.</b> Одно поле, чтобы искать, открыть адрес, перейти к открытой вкладке или выполнить команду, а под ним закладки и последние страницы.</td>
<td><b>macOS.</b> Та же страница ночью, со звёздами над планетой.</td>
</tr>
</table>

### 2 · Вкладки как планеты

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Вкладки как планеты"></td>
<td>Активная вкладка похожа на планету с кольцом. Пока страница загружается, по кольцу бежит луна. Полумесяц отмечает спящие вкладки, которые экономят память, а вкладки одной группы соединены, как созвездие. Вкладки стоят сбоку или, если хотите, сверху. Каждая показывает, сколько мегабайт она занимает, а полоса внизу складывает их и сравнивает с вашим лимитом.</td>
</tr>
</table>

### 3 · Углеродный след

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Углеродный след"></td>
<td>Нажмите на лист, чтобы увидеть сегодняшний день, последние 30 дней и способ расчёта. Данные подсчитаны, а не угаданы. Перевод в CO₂ приблизителен и следует модели <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: около 148 граммов на гигабайт.</td>
</tr>
</table>

### 4 · На ваш вкус

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Тёмный режим. Сайты без тёмного режима тоже можно затемнить."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Шесть обоев или ваша собственная картинка."></td>
</tr>
<tr>
<td><b>Тёмный режим.</b> Сайты без тёмного режима тоже можно затемнить.</td>
<td><b>Шесть обоев</b> или ваша собственная картинка.</td>
</tr>
</table>

### 5 · Ваш язык

<img src="../../docs/assets/readme/languages.webp" alt="Ваш язык" width="100%">

Gennium запускается на языке вашей системы, и его можно сменить в любой момент. Переводчик переводит страницы и выделенный текст на ваш язык.

<a id="why"></a>

## Почему Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Размер приложения | 19 MB | 328 MB | 641 MB |
| Время открытия | 0,35 s | 0,39 s | 0,41 s |
| Память без сайтов | 84 MB | 353 MB | 198 MB |
| Память с пятью сайтами через 1 минуту | 934 MB | 909 MB | 842 MB |
| Память с пятью сайтами через 5 минут | 456 MB | 860 MB | 800 MB |

Измерено в три круга, 30 и 31 декабря 2026 года, на Mac с M5 Pro и 24 ГБ памяти. В таблице указана медиана. Каждый браузер работал отдельно с пустым профилем. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Скачать

**На Mac проще всего одна строка.** Вставьте её в Терминал, и Gennium откроется без предупреждения Apple. Она работает и в Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Ваш компьютер | Файл | Требования |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 или новее, Apple silicon или Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64-разрядная Windows 10 или 11 |
| **Windows, без установки** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | То же; работает из любой папки или с USB-накопителя |
| **Windows, 32-разрядная** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32-разрядная Windows 10 |
| **Linux** (предварительная версия) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 или новее: `sudo apt install ./Gennium.deb` |

В PowerShell в Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Скрипт скачивает файл для вашего компьютера, проверяет его подпись и только после этого устанавливает. Та же строка и обновляет Gennium.

<details>
<summary><b>Первый запуск на Mac</b></summary>

После установки строкой выше Gennium просто открывается. С образом диска нужен ещё один шаг. Откройте образ диска и перетащите Gennium в папку «Программы». В первый раз macOS сообщит, что не может проверить разработчика: Gennium не зарегистрирован в Apple. Откройте «Системные настройки», затем «Конфиденциальность и безопасность», прокрутите вниз и нажмите «Всё равно открыть» (Open Anyway).

</details>

<details>
<summary><b>Первый запуск в Windows</b></summary>

Откройте установщик. Windows установит Gennium, и он откроется сам. Если Windows покажет синее предупреждение, нажмите «Подробнее» (More info), затем «Выполнить в любом случае» (Run anyway): у установщика нет платного сертификата. Для Windows 10 может понадобиться бесплатный [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) от Microsoft.

</details>

<a id="how"></a>

## Как это работает

Окно, вкладки, меню, настройки и стартовую страницу рисует собственный код Gennium на Rust, общий для всех версий. Веб-страницы отображает движок системы: WebKit в macOS, Microsoft WebView2 (Chromium) в Windows и WebKitGTK в Linux. Поэтому браузеру не нужно нести движок с собой.

<a id="development"></a>

## Разработка

Понадобится [Rust](https://rustup.rs/). Результаты сохраняются в `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Структура проекта и правила изменений описаны в [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Вопросы

<details>
<summary><b>Он бесплатный?</b></summary>

Да, а исходный код открыт по лицензии Apache License 2.0.

</details>

<details>
<summary><b>Откуда мне знать, что файлы безопасны?</b></summary>

GitHub открыто собирает каждый файл из этого исходного кода на своих машинах и записывает, из какой версии кода он получен. Проверить это может каждый: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium и установка одной строкой проверяют ещё и подпись, ключа которой на GitHub нет. Поэтому даже тот, кто взломает там учётную запись, не сможет подсунуть другой файл.

</details>

<details>
<summary><b>Работают ли мои расширения Chrome?</b></summary>

В Windows они работают на движке Chromium. На Mac они работают в WebKit: многие подходят, некоторые нет. В Linux они пока не работают.

</details>

<details>
<summary><b>Что с паролями?</b></summary>

В Windows Gennium сохраняет их и импортирует из файла CSV. На Mac пользуйтесь менеджером паролей в виде расширения; при первом запуске предлагаются Bitwarden, 1Password и Dashlane. В Linux пока используйте приложение менеджера паролей.

</details>

<details>
<summary><b>Как получить новую версию?</b></summary>

Gennium сообщит о ней. В Windows и на Mac он установит новую версию с вашего согласия и снова откроется с вашими вкладками. В Linux кнопка открывает страницу загрузки.

</details>

<details>
<summary><b>Как его удалить?</b></summary>

В Windows через «Параметры», раздел «Приложения». На Mac перетащите Gennium в Корзину.

</details>

<a id="privacy"></a>

## Конфиденциальность

Gennium не отправляет данных об использовании. История, закладки, настройки и суммы углеродного следа остаются на вашем компьютере. К другим серверам он обращается только ради того, чем вы пользуетесь: открытых и сохранённых сайтов, поисковой системы, переводчика, магазина расширений, выбранного DNS и GitHub для новых версий.

Веб-движок предупреждает об опасных сайтах. В Windows это Microsoft Defender SmartScreen: он проверяет открываемые сайты и загружаемые файлы и отправляет данные о них в Microsoft ([заявление о конфиденциальности](https://aka.ms/privacy)). На Mac это проверка из Safari, через Google и Apple; сам адрес не отправляется. Отключить её можно в настройках, в разделе «Конфиденциальность». В Linux такой проверки нет.

WebView2, движок в Windows, также отправляет в Microsoft диагностические данные. Их объём задаётся в Windows, в разделе «Диагностика и отзывы». Если страница аварийно завершится, Gennium оставит отчёт на вашем компьютере.

<a id="license"></a>

## Лицензия

[Apache License 2.0](../../LICENSE). Части других авторов перечислены в [THIRD-PARTY.md](../../THIRD-PARTY.md).
