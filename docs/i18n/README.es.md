<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Un navegador web ligero y seguro, escrito en Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Un navegador web ligero y seguro, escrito en Rust.</b><br>
Con un cielo propio y un medidor de la huella de carbono de tu navegación.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <b>Español</b> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Descargar</b></a> ·
  <a href="#demo"><b>Demostración</b></a> ·
  <a href="#faq"><b>Preguntas frecuentes</b></a> ·
  <a href="#privacy"><b>Privacidad</b></a> ·
  <a href="#development"><b>Desarrollo</b></a>
</p>

Gennium es un navegador gratuito y de código abierto para el uso diario. Se abre rápido, bloquea los anuncios desde la primera página y muestra siempre lo que cuesta navegar: la memoria del equipo y el CO₂ de los datos que cargas. No necesitas una cuenta, y Gennium no informa de lo que haces.

- **Ligero.** El programa en sí ocupa unos 5 MB. Las pestañas que dejas de usar se duermen, y tú decides cuánta memoria puede usar Gennium.
- **Seguro.** Los anuncios y rastreadores se bloquean desde el principio, los sitios se abren primero por HTTPS, el DNS puede cifrarse y Gennium no envía datos de uso.
- **Consciente de su huella.** Junto al medidor de memoria ves cuántos gramos de CO₂ representan los datos de hoy.
- **Privado cuando quieras.** Una pestaña Meteoro se cierra sola tras 5 a 60 minutos y se lleva su historial y sus cookies.
- **Completo.** Vista de lectura, traductor, vídeo en una ventana pequeña, descargas que se pausan y se reanudan, perfiles, contenedores para varias cuentas en un mismo sitio y extensiones de Chrome Web Store.
- **Abierto a los agentes de IA.** Claude Code, Codex y otros pueden trabajar en sus propias pestañas cuando los activas y permites cada sitio.
- **En 23 idiomas**, también de derecha a izquierda.

**Consíguelo:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, sin instalar](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS y Windows ya están disponibles. Linux está disponible como versión preliminar.

<a id="demo"></a>

## Demostración

### 1 · Página de inicio

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Un solo cuadro para buscar, abrir una dirección, ir a una pestaña abierta o ejecutar un comando, con tus marcadores y las últimas páginas debajo."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. La misma página de noche, con estrellas sobre el planeta."></td>
</tr>
<tr>
<td><b>Windows.</b> Un solo cuadro para buscar, abrir una dirección, ir a una pestaña abierta o ejecutar un comando, con tus marcadores y las últimas páginas debajo.</td>
<td><b>macOS.</b> La misma página de noche, con estrellas sobre el planeta.</td>
</tr>
</table>

### 2 · Pestañas como planetas

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Pestañas como planetas"></td>
<td>La pestaña activa es un planeta con anillo. Mientras carga una página, una luna recorre el anillo. Una luna menguante marca las pestañas dormidas, que ahorran memoria, y las pestañas de un grupo se unen como una constelación. Las pestañas están al lado o, si lo prefieres, arriba. Cada una indica cuántos megabytes ocupa, y la barra inferior los suma frente a tu límite.</td>
</tr>
</table>

### 3 · Huella de carbono

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Huella de carbono"></td>
<td>Haz clic en la hoja para ver el día de hoy, los últimos 30 días y cómo se calcula. Los datos se cuentan, no se adivinan. Convertirlos en CO₂ es una estimación según el <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: unos 148 gramos por gigabyte.</td>
</tr>
</table>

### 4 · A tu gusto

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Modo oscuro. Los sitios sin modo oscuro también pueden oscurecerse."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Seis fondos, o una imagen tuya."></td>
</tr>
<tr>
<td><b>Modo oscuro.</b> Los sitios sin modo oscuro también pueden oscurecerse.</td>
<td><b>Seis fondos</b>, o una imagen tuya.</td>
</tr>
</table>

### 5 · Tu idioma

<img src="../../docs/assets/readme/languages.webp" alt="Tu idioma" width="100%">

Gennium empieza en el idioma de tu sistema y puedes cambiarlo en cualquier momento. El traductor pasa páginas y texto seleccionado a tu idioma.

<a id="why"></a>

## Por qué Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Tamaño de la aplicación | 19 MB | 328 MB | 641 MB |
| Tiempo de apertura | 0,35 s | 0,39 s | 0,41 s |
| Memoria sin ningún sitio | 84 MB | 353 MB | 198 MB |
| Memoria con cinco sitios, tras 1 minuto | 934 MB | 909 MB | 842 MB |
| Memoria con cinco sitios, tras 5 minutos | 456 MB | 860 MB | 800 MB |

Medido en tres rondas, el 30 y el 31 de diciembre de 2026, en un Mac con M5 Pro y 24 GB de memoria. La tabla muestra el valor central. Cada navegador se ejecutó solo y con un perfil vacío. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Descargar

**En un Mac, una sola línea es lo más sencillo.** Pégala en Terminal y Gennium se abre sin avisos de Apple. También funciona en Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Tu equipo | Archivo | Necesitas |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 o posterior, Apple silicon o Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 u 11 de 64 bits |
| **Windows, sin instalar** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Lo mismo; funciona desde cualquier carpeta o una memoria USB |
| **Windows de 32 bits** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10 de 32 bits |
| **Linux** (versión preliminar) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 o posterior: `sudo apt install ./Gennium.deb` |

En PowerShell de Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

El script descarga el archivo para su ordenador, comprueba su firma y solo entonces lo instala. La misma línea también actualiza Gennium.

<details>
<summary><b>Primer inicio en un Mac</b></summary>

Si lo instalas con la línea de arriba, Gennium se abre sin más. Con la imagen de disco hace falta un paso más. Abre la imagen de disco y arrastra Gennium a la carpeta Aplicaciones. La primera vez, macOS avisa de que no puede comprobar al desarrollador, porque Gennium no está registrado en Apple. Abre Ajustes del Sistema, luego Privacidad y seguridad, baja y haz clic en Abrir igualmente (Open Anyway).

</details>

<details>
<summary><b>Primer inicio en Windows</b></summary>

Abre el instalador. Windows instala Gennium y se abre solo. Si Windows muestra un aviso azul, haz clic en Más información (More info) y luego en Ejecutar de todas formas (Run anyway): el instalador no tiene un certificado de pago. Windows 10 puede necesitar además el [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) gratuito de Microsoft.

</details>

<a id="how"></a>

## Cómo funciona

La ventana, las pestañas, los menús, los ajustes y la página de inicio los dibuja el código Rust propio de Gennium, común a todas las ediciones. Las páginas web las muestra el motor del sistema: WebKit en macOS, Microsoft WebView2 (Chromium) en Windows y WebKitGTK en Linux. Por eso el navegador no tiene que incluir un motor.

<a id="development"></a>

## Desarrollo

Necesitas [Rust](https://rustup.rs/). Los resultados se guardan en `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

La estructura del proyecto y las reglas para los cambios están en [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Preguntas frecuentes

<details>
<summary><b>¿Es gratis?</b></summary>

Sí, y el código fuente es abierto bajo la Apache License 2.0.

</details>

<details>
<summary><b>¿Cómo sé que los archivos son seguros?</b></summary>

GitHub crea cada archivo a la vista de todos a partir de este código fuente, en sus propias máquinas, y registra de qué versión del código procede. Cualquiera puede comprobarlo: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium y el instalador de una sola línea verifican además una firma cuya clave no está en GitHub. Así, ni siquiera quien entre en la cuenta puede colar otro archivo.

</details>

<details>
<summary><b>¿Funcionan mis extensiones de Chrome?</b></summary>

En Windows funcionan en el motor Chromium. En un Mac funcionan en WebKit, donde muchas van bien y algunas no. En Linux todavía no funcionan.

</details>

<details>
<summary><b>¿Y mis contraseñas?</b></summary>

En Windows, Gennium las guarda y las importa desde un archivo CSV. En un Mac, usa un gestor de contraseñas como extensión; el primer inicio ofrece Bitwarden, 1Password y Dashlane. En Linux, usa por ahora la aplicación de un gestor de contraseñas.

</details>

<details>
<summary><b>¿Cómo obtengo una versión nueva?</b></summary>

Gennium te avisa. En Windows y en Mac instala la versión nueva cuando aceptas y se vuelve a abrir con tus pestañas. En Linux, el botón abre la página de descarga.

</details>

<details>
<summary><b>¿Cómo lo elimino?</b></summary>

En Windows, desde Configuración, Aplicaciones. En un Mac, arrastra Gennium a la Papelera.

</details>

<a id="privacy"></a>

## Privacidad

Gennium no envía datos de uso. El historial, los marcadores, los ajustes y los totales de la huella de carbono se quedan en tu equipo. Solo contacta con otros servidores para lo que usas: los sitios que abres o guardas, el buscador, el traductor, la tienda de extensiones, el DNS que elijas y GitHub para las versiones nuevas.

El motor web avisa de los sitios peligrosos. En Windows es Microsoft Defender SmartScreen: comprueba los sitios que abres y los archivos que descargas, y envía datos sobre ellos a Microsoft ([declaración de privacidad](https://aka.ms/privacy)). En un Mac la comprobación es la de Safari, con Google y Apple; la dirección en sí no se envía. Puedes desactivarla en Ajustes, Privacidad. En Linux no existe esa comprobación.

WebView2, el motor en Windows, también envía datos de diagnóstico a Microsoft. La cantidad se elige en Windows, en Diagnósticos y comentarios. Si una página falla, Gennium guarda el informe en tu equipo.

<a id="license"></a>

## Licencia

[Apache License 2.0](../../LICENSE). Las partes de terceros figuran en [THIRD-PARTY.md](../../THIRD-PARTY.md).
