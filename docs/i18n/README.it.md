<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Un browser web leggero e sicuro, scritto in Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Un browser web leggero e sicuro, scritto in Rust.</b><br>
Con un cielo tutto suo e un indicatore dell’impronta di carbonio della tua navigazione.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <b>Italiano</b> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Scarica</b></a> ·
  <a href="#demo"><b>Demo</b></a> ·
  <a href="#faq"><b>Domande frequenti</b></a> ·
  <a href="#privacy"><b>Privacy</b></a> ·
  <a href="#development"><b>Sviluppo</b></a>
</p>

Gennium è un browser gratuito e open source per tutti i giorni. Si apre in fretta, blocca gli annunci dalla prima pagina e mostra sempre quanto costa navigare: la memoria del computer e la CO₂ dei dati caricati. Non serve un account, e Gennium non riferisce quello che fai.

- **Leggero.** Il programma in sé occupa circa 5 MB. Le schede lasciate da parte vanno in sospensione, e decidi tu quanta memoria può usare Gennium.
- **Sicuro.** Annunci e tracker sono bloccati da subito, i siti si aprono prima in HTTPS, il DNS può essere cifrato e Gennium non invia dati di utilizzo.
- **Attento alla propria impronta.** Accanto all’indicatore della memoria vedi quanti grammi di CO₂ rappresentano i dati di oggi.
- **Privato quando vuoi.** Una scheda Meteora si chiude da sola dopo 5-60 minuti e porta con sé cronologia e cookie.
- **Completo.** Modalità lettura, traduttore, video in una finestra piccola, download con pausa e ripresa, profili, contenitori per più account sullo stesso sito ed estensioni dal Chrome Web Store.
- **Aperto agli agenti IA.** Claude Code, Codex e altri possono lavorare in schede proprie, quando li attivi e autorizzi ogni sito.
- **In 23 lingue**, anche da destra a sinistra.

**Ottienilo:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, senza installazione](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS e Windows sono già disponibili. Linux è disponibile in anteprima.

<a id="demo"></a>

## Demo

### 1 · Schermata iniziale

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Una sola casella per cercare, aprire un indirizzo, passare a una scheda aperta o eseguire un comando, con i segnalibri e le ultime pagine subito sotto."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. La stessa schermata di notte, con le stelle sopra il pianeta."></td>
</tr>
<tr>
<td><b>Windows.</b> Una sola casella per cercare, aprire un indirizzo, passare a una scheda aperta o eseguire un comando, con i segnalibri e le ultime pagine subito sotto.</td>
<td><b>macOS.</b> La stessa schermata di notte, con le stelle sopra il pianeta.</td>
</tr>
</table>

### 2 · Schede come pianeti

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Schede come pianeti"></td>
<td>La scheda attiva è un pianeta con un anello. Mentre una pagina si carica, una luna percorre l’anello. Una falce di luna segna le schede in sospensione, che risparmiano memoria, e le schede di un gruppo sono unite come una costellazione. Le schede stanno di lato o, se preferisci, in alto. Ognuna indica quanti megabyte occupa, e la barra in basso li somma rispetto al tuo limite.</td>
</tr>
</table>

### 3 · Impronta di carbonio

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Impronta di carbonio"></td>
<td>Fai clic sulla foglia per vedere oggi, gli ultimi 30 giorni e il metodo di calcolo. I dati sono contati, non indovinati. La conversione in CO₂ è una stima secondo il <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: circa 148 grammi per ogni gigabyte.</td>
</tr>
</table>

### 4 · A modo tuo

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Modalità scura. Anche i siti senza modalità scura possono scurirsi."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Sei sfondi, oppure una tua immagine."></td>
</tr>
<tr>
<td><b>Modalità scura.</b> Anche i siti senza modalità scura possono scurirsi.</td>
<td><b>Sei sfondi</b>, oppure una tua immagine.</td>
</tr>
</table>

### 5 · La tua lingua

<img src="../../docs/assets/readme/languages.webp" alt="La tua lingua" width="100%">

Gennium parte nella lingua del tuo sistema e puoi cambiarla in ogni momento. Il traduttore volge pagine e testo selezionato nella tua lingua.

<a id="why"></a>

## Perché Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Dimensione dell’app | 19 MB | 328 MB | 641 MB |
| Tempo di apertura | 0,35 s | 0,39 s | 0,41 s |
| Memoria senza siti | 84 MB | 353 MB | 198 MB |
| Memoria con cinque siti, dopo 1 minuto | 934 MB | 909 MB | 842 MB |
| Memoria con cinque siti, dopo 5 minuti | 456 MB | 860 MB | 800 MB |

Misurato in tre serie, il 30 e il 31 dicembre 2026, su un Mac con M5 Pro e 24 GB di memoria. La tabella mostra il valore centrale. Ogni browser era in funzione da solo con un profilo vuoto. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Scarica

**Su Mac, una sola riga è il modo più semplice.** Incollala nel Terminale e Gennium si apre senza avvisi di Apple. Funziona anche su Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Il tuo computer | File | Requisiti |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 o successivo, Apple silicon o Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 o 11 a 64 bit |
| **Windows, senza installazione** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Gli stessi; funziona da qualsiasi cartella o da una chiavetta USB |
| **Windows a 32 bit** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10 a 32 bit |
| **Linux** (anteprima) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 o successivo: `sudo apt install ./Gennium.deb` |

In PowerShell su Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Lo script scarica il file per il computer in uso, ne verifica la firma e solo allora lo installa. La stessa riga serve anche ad aggiornare Gennium.

<details>
<summary><b>Primo avvio su Mac</b></summary>

Installato con la riga qui sopra, Gennium si apre e basta. Con l’immagine disco serve un passaggio in più. Apri l’immagine disco e trascina Gennium nella cartella Applicazioni. La prima volta macOS avvisa che non può verificare lo sviluppatore, perché Gennium non è registrato presso Apple. Apri Impostazioni di Sistema, poi Privacy e sicurezza, scorri in basso e fai clic su Apri comunque (Open Anyway).

</details>

<details>
<summary><b>Primo avvio su Windows</b></summary>

Apri il programma di installazione. Windows installa Gennium, che poi si apre da solo. Se Windows mostra un avviso blu, fai clic su Ulteriori informazioni (More info), poi su Esegui comunque (Run anyway): il programma non ha un certificato a pagamento. Windows 10 può richiedere anche il [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) gratuito di Microsoft.

</details>

<a id="how"></a>

## Come funziona

La finestra, le schede, i menu, le impostazioni e la schermata iniziale sono disegnati dal codice Rust di Gennium, comune a tutte le edizioni. Le pagine web sono mostrate dal motore del sistema: WebKit su macOS, Microsoft WebView2 (Chromium) su Windows e WebKitGTK su Linux. Così il browser non deve includere un motore.

<a id="development"></a>

## Sviluppo

Ti serve [Rust](https://rustup.rs/). I risultati vengono scritti in `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

La struttura del progetto e le regole per le modifiche sono in [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Domande frequenti

<details>
<summary><b>È gratuito?</b></summary>

Sì, e il codice sorgente è aperto con Apache License 2.0.

</details>

<details>
<summary><b>Come faccio a sapere che i file sono sicuri?</b></summary>

GitHub crea ogni file pubblicamente a partire da questo codice sorgente, sulle proprie macchine, e registra da quale versione del codice proviene. Chiunque può verificarlo: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium e l’installazione in una riga controllano anche una firma la cui chiave non si trova su GitHub. Così nemmeno chi violasse l’account potrebbe inserire un altro file.

</details>

<details>
<summary><b>Le mie estensioni di Chrome funzionano?</b></summary>

Su Windows funzionano nel motore Chromium. Su Mac funzionano in WebKit, dove molte vanno bene e alcune no. Su Linux non funzionano ancora.

</details>

<details>
<summary><b>E le mie password?</b></summary>

Su Windows Gennium le salva e le importa da un file CSV. Su Mac usa un gestore di password come estensione; il primo avvio propone Bitwarden, 1Password e Dashlane. Su Linux usa per ora l’app di un gestore di password.

</details>

<details>
<summary><b>Come ottengo una nuova versione?</b></summary>

Gennium ti avvisa. Su Windows e su Mac installa la nuova versione quando accetti e si riapre con le tue schede. Su Linux il pulsante apre la pagina di download.

</details>

<details>
<summary><b>Come lo rimuovo?</b></summary>

Su Windows da Impostazioni, App. Su Mac trascina Gennium nel Cestino.

</details>

<a id="privacy"></a>

## Privacy

Gennium non invia dati di utilizzo. Cronologia, segnalibri, impostazioni e i totali dell’impronta di carbonio restano sul tuo computer. Contatta altri server solo per ciò che usi: i siti che apri o salvi, il motore di ricerca, il traduttore, il negozio delle estensioni, il DNS scelto e GitHub per le nuove versioni.

Il motore web avvisa dei siti pericolosi. Su Windows è Microsoft Defender SmartScreen: controlla i siti che apri e i file che scarichi, e invia dati al riguardo a Microsoft ([informativa sulla privacy](https://aka.ms/privacy)). Su Mac il controllo è quello di Safari, con Google e Apple; l’indirizzo in sé non viene inviato. Puoi disattivarlo in Impostazioni, Privacy. Su Linux questo controllo non c’è.

WebView2, il motore su Windows, invia anche dati di diagnostica a Microsoft. Quanti, si sceglie in Windows, in Diagnostica e feedback. Se una pagina si blocca, Gennium conserva il rapporto sul tuo computer.

<a id="license"></a>

## Licenza

[Apache License 2.0](../../LICENSE). Le parti di terzi sono elencate in [THIRD-PARTY.md](../../THIRD-PARTY.md).
