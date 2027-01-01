<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Lekka i bezpieczna przeglądarka internetowa napisana w języku Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Lekka i bezpieczna przeglądarka internetowa napisana w języku Rust.</b><br>
Z własnym niebem i miernikiem śladu węglowego twojego przeglądania.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <b>Polski</b> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Pobieranie</b></a> ·
  <a href="#demo"><b>Demo</b></a> ·
  <a href="#faq"><b>Pytania</b></a> ·
  <a href="#privacy"><b>Prywatność</b></a> ·
  <a href="#development"><b>Rozwój</b></a>
</p>

Gennium to darmowa przeglądarka o otwartym kodzie na co dzień. Otwiera się szybko, blokuje reklamy od pierwszej strony i zawsze pokazuje, ile kosztuje przeglądanie: pamięć komputera i CO₂ wczytanych danych. Konto nie jest potrzebne, a Gennium nikomu nie zgłasza, co robisz.

- **Lekka.** Sam program zajmuje około 5 MB. Nieużywane karty zasypiają, a ty decydujesz, ile pamięci może zająć Gennium.
- **Bezpieczna.** Reklamy i elementy śledzące są blokowane od początku, strony otwierają się najpierw przez HTTPS, DNS można szyfrować, a Gennium nie wysyła danych o użyciu.
- **Świadoma swojego śladu.** Obok miernika pamięci widać, ilu gramom CO₂ odpowiadają dzisiejsze dane.
- **Prywatna, gdy chcesz.** Karta Meteor zamyka się sama po 5 do 60 minutach i zabiera ze sobą historię oraz pliki cookie.
- **Kompletna.** Tryb czytania, tłumacz, film w małym oknie, pobieranie z wstrzymaniem i wznowieniem, profile, kontenery na kilka kont w jednej witrynie oraz rozszerzenia z Chrome Web Store.
- **Otwarta na agentów AI.** Claude Code, Codex i inne mogą pracować we własnych kartach, gdy je włączysz i zezwolisz na każdą witrynę.
- **W 23 językach**, także pisanych od prawej do lewej.

**Pobierz:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, bez instalacji](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS i Windows są już dostępne. Linux jest dostępny jako wersja zapoznawcza.

<a id="demo"></a>

## Demo

### 1 · Strona startowa

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Jedno pole, by szukać, otworzyć adres, przejść do otwartej karty lub wykonać polecenie, a pod nim zakładki i ostatnie strony."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Ta sama strona nocą, z gwiazdami nad planetą."></td>
</tr>
<tr>
<td><b>Windows.</b> Jedno pole, by szukać, otworzyć adres, przejść do otwartej karty lub wykonać polecenie, a pod nim zakładki i ostatnie strony.</td>
<td><b>macOS.</b> Ta sama strona nocą, z gwiazdami nad planetą.</td>
</tr>
</table>

### 2 · Karty jak planety

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Karty jak planety"></td>
<td>Aktywna karta to planeta z pierścieniem. Gdy strona się ładuje, po pierścieniu krąży księżyc. Sierp księżyca oznacza uśpione karty, które oszczędzają pamięć, a karty jednej grupy są połączone jak gwiazdozbiór. Karty stoją z boku albo, jeśli wolisz, na górze. Każda pokazuje, ile megabajtów zajmuje, a pasek na dole sumuje je względem twojego limitu.</td>
</tr>
</table>

### 3 · Ślad węglowy

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Ślad węglowy"></td>
<td>Kliknij liść, aby zobaczyć dzisiejszy dzień, ostatnie 30 dni i sposób liczenia. Dane są liczone, a nie zgadywane. Przeliczenie na CO₂ to szacunek według <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: około 148 gramów na gigabajt.</td>
</tr>
</table>

### 4 · Po swojemu

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Tryb ciemny. Witryny bez trybu ciemnego też mogą ściemnieć."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Sześć tapet albo własny obraz."></td>
</tr>
<tr>
<td><b>Tryb ciemny.</b> Witryny bez trybu ciemnego też mogą ściemnieć.</td>
<td><b>Sześć tapet</b> albo własny obraz.</td>
</tr>
</table>

### 5 · Twój język

<img src="../../docs/assets/readme/languages.webp" alt="Twój język" width="100%">

Gennium uruchamia się w języku systemu i w każdej chwili można go zmienić. Tłumacz przekłada strony i zaznaczony tekst na twój język.

<a id="why"></a>

## Dlaczego Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Rozmiar aplikacji | 19 MB | 328 MB | 641 MB |
| Czas otwarcia | 0,35 s | 0,39 s | 0,41 s |
| Pamięć bez witryn | 84 MB | 353 MB | 198 MB |
| Pamięć z pięcioma witrynami, po 1 minucie | 934 MB | 909 MB | 842 MB |
| Pamięć z pięcioma witrynami, po 5 minutach | 456 MB | 860 MB | 800 MB |

Zmierzono w trzech rundach, 30 i 31 grudnia 2026, na Macu z M5 Pro i 24 GB pamięci. Tabela podaje wartość środkową. Każda przeglądarka działała sama, z pustym profilem. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Pobieranie

**Na Macu najprościej użyć jednego polecenia.** Wklej je w Terminalu, a Gennium otworzy się bez ostrzeżenia od Apple. Działa też w Linuksie:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Twój komputer | Plik | Wymagania |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 lub nowszy, Apple silicon lub Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64-bitowy Windows 10 lub 11 |
| **Windows, bez instalacji** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | To samo; działa z dowolnego folderu lub z pamięci USB |
| **Windows, 32-bitowy** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32-bitowy Windows 10 |
| **Linux** (wersja zapoznawcza) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 lub nowszy: `sudo apt install ./Gennium.deb` |

W PowerShellu w systemie Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Skrypt pobiera plik dla danego komputera, sprawdza jego podpis i dopiero wtedy go instaluje. To samo polecenie także aktualizuje Gennium.

<details>
<summary><b>Pierwsze uruchomienie na Macu</b></summary>

Zainstalowane powyższym poleceniem Gennium po prostu się otwiera. Z obrazem dysku potrzebny jest jeszcze jeden krok. Otwórz obraz dysku i przeciągnij Gennium do folderu Aplikacje. Za pierwszym razem macOS poinformuje, że nie może sprawdzić dewelopera, bo Gennium nie jest zarejestrowane w Apple. Otwórz Ustawienia systemowe, potem Prywatność i ochrona, przewiń w dół i kliknij Otwórz mimo to (Open Anyway).

</details>

<details>
<summary><b>Pierwsze uruchomienie w Windows</b></summary>

Otwórz instalator. Windows zainstaluje Gennium, które otworzy się samo. Jeśli Windows pokaże niebieskie ostrzeżenie, kliknij Więcej informacji (More info), a potem Uruchom mimo to (Run anyway): instalator nie ma płatnego certyfikatu. Windows 10 może też potrzebować darmowego [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) firmy Microsoft.

</details>

<a id="how"></a>

## Jak to działa

Okno, karty, menu, ustawienia i stronę startową rysuje własny kod Gennium w języku Rust, wspólny dla wszystkich wydań. Strony wyświetla silnik systemu: WebKit w macOS, Microsoft WebView2 (Chromium) w Windows i WebKitGTK w Linuksie. Dlatego przeglądarka nie musi zawierać silnika.

<a id="development"></a>

## Rozwój

Potrzebujesz [Rust](https://rustup.rs/). Wyniki trafiają do `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Układ projektu i zasady zmian opisuje [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Pytania

<details>
<summary><b>Czy jest darmowa?</b></summary>

Tak, a kod źródłowy jest otwarty na licencji Apache License 2.0.

</details>

<details>
<summary><b>Skąd wiadomo, że pliki są bezpieczne?</b></summary>

GitHub buduje każdy plik publicznie z tego kodu źródłowego, na własnych maszynach, i zapisuje, z której wersji kodu pochodzi. Każdy może to sprawdzić: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium i instalator w jednym poleceniu sprawdzają też podpis, którego klucza nie ma na GitHubie. Nawet ktoś, kto włamie się na tamtejsze konto, nie podsunie więc innego pliku.

</details>

<details>
<summary><b>Czy moje rozszerzenia z Chrome działają?</b></summary>

W Windows działają w silniku Chromium. Na Macu działają w WebKit, gdzie wiele działa, a niektóre nie. W Linuksie jeszcze nie działają.

</details>

<details>
<summary><b>Co z moimi hasłami?</b></summary>

W Windows Gennium je zapisuje i importuje z pliku CSV. Na Macu użyj menedżera haseł jako rozszerzenia; pierwsze uruchomienie proponuje Bitwarden, 1Password i Dashlane. W Linuksie na razie użyj aplikacji menedżera haseł.

</details>

<details>
<summary><b>Jak dostać nową wersję?</b></summary>

Gennium o niej powiadomi. W Windows i na Macu zainstaluje nową wersję za twoją zgodą i otworzy się ponownie z twoimi kartami. W Linuksie przycisk otwiera stronę pobierania.

</details>

<details>
<summary><b>Jak ją usunąć?</b></summary>

W Windows przez Ustawienia, Aplikacje. Na Macu przeciągnij Gennium do Kosza.

</details>

<a id="privacy"></a>

## Prywatność

Gennium nie wysyła danych o użyciu. Historia, zakładki, ustawienia i sumy śladu węglowego pozostają na twoim komputerze. Z innymi serwerami łączy się tylko w sprawie tego, czego używasz: otwieranych i zapisanych witryn, wyszukiwarki, tłumacza, sklepu z rozszerzeniami, wybranego DNS oraz GitHub w sprawie nowych wersji.

Silnik stron ostrzega przed niebezpiecznymi witrynami. W Windows jest to Microsoft Defender SmartScreen: sprawdza otwierane witryny i pobierane pliki i wysyła dane o nich do Microsoftu ([zasady zachowania poufności](https://aka.ms/privacy)). Na Macu jest to sprawdzanie znane z Safari, przez Google i Apple; sam adres nie jest wysyłany. Można je wyłączyć w Ustawieniach, w części Prywatność. W Linuksie nie ma takiego sprawdzania.

WebView2, silnik w Windows, wysyła też do Microsoftu dane diagnostyczne. Ich zakres ustawia się w Windows, w części Diagnostyka i opinie. Gdy strona ulegnie awarii, Gennium zachowuje raport na twoim komputerze.

<a id="license"></a>

## Licencja

[Apache License 2.0](../../LICENSE). Części innych autorów wymienia [THIRD-PARTY.md](../../THIRD-PARTY.md).
