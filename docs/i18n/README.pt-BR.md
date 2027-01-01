<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Um navegador leve e seguro, escrito em Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Um navegador leve e seguro, escrito em Rust.</b><br>
Com um céu só seu e um medidor da pegada de carbono da sua navegação.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <b>Português</b> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Baixar</b></a> ·
  <a href="#demo"><b>Demonstração</b></a> ·
  <a href="#faq"><b>Perguntas frequentes</b></a> ·
  <a href="#privacy"><b>Privacidade</b></a> ·
  <a href="#development"><b>Desenvolvimento</b></a>
</p>

O Gennium é um navegador gratuito e de código aberto para o dia a dia. Ele abre rápido, bloqueia anúncios desde a primeira página e mostra sempre o que a sua navegação custa: a memória do computador e o CO₂ dos dados carregados. Você não precisa de conta, e o Gennium não relata o que você faz.

- **Leve.** O programa em si tem cerca de 5 MB. Abas deixadas de lado entram em repouso, e você decide quanta memória o Gennium pode usar.
- **Seguro.** Anúncios e rastreadores são bloqueados desde o início, os sites abrem primeiro por HTTPS, o DNS pode ser criptografado e o Gennium não envia dados de uso.
- **Atento à própria pegada.** Ao lado do medidor de memória você vê quantos gramas de CO₂ os dados de hoje representam.
- **Privado quando você quiser.** Uma aba Meteoro se fecha sozinha após 5 a 60 minutos e leva junto o histórico e os cookies.
- **Completo.** Modo de leitura, tradutor, vídeo em janela pequena, downloads que pausam e continuam, perfis, contêineres para várias contas no mesmo site e extensões da Chrome Web Store.
- **Aberto a agentes de IA.** Claude Code, Codex e outros podem trabalhar em abas próprias, depois que você os ativa e permite cada site.
- **Em 23 idiomas**, inclusive da direita para a esquerda.

**Obtenha:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, sem instalar](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS e Windows já estão disponíveis. O Linux está disponível como prévia.

<a id="demo"></a>

## Demonstração

### 1 · Tela inicial

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Uma única caixa para pesquisar, abrir um endereço, ir para uma aba aberta ou executar um comando, com seus favoritos e as últimas páginas logo abaixo."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. A mesma tela à noite, com estrelas acima do planeta."></td>
</tr>
<tr>
<td><b>Windows.</b> Uma única caixa para pesquisar, abrir um endereço, ir para uma aba aberta ou executar um comando, com seus favoritos e as últimas páginas logo abaixo.</td>
<td><b>macOS.</b> A mesma tela à noite, com estrelas acima do planeta.</td>
</tr>
</table>

### 2 · Abas como planetas

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Abas como planetas"></td>
<td>A aba ativa é um planeta com anel. Enquanto a página carrega, uma lua percorre o anel. Uma lua crescente marca as abas em repouso, que economizam memória, e as abas de um grupo se ligam como uma constelação. As abas ficam ao lado ou, se você preferir, em cima. Cada uma mostra quantos megabytes ocupa, e a barra embaixo soma tudo em relação ao seu limite.</td>
</tr>
</table>

### 3 · Pegada de carbono

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Pegada de carbono"></td>
<td>Clique na folha para ver o dia de hoje, os últimos 30 dias e como é calculado. Os dados são contados, não adivinhados. Convertê-los em CO₂ é uma estimativa segundo o <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a>: cerca de 148 gramas por gigabyte.</td>
</tr>
</table>

### 4 · Do seu jeito

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Modo escuro. Sites sem modo escuro também podem escurecer."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Seis papéis de parede, ou uma imagem sua."></td>
</tr>
<tr>
<td><b>Modo escuro.</b> Sites sem modo escuro também podem escurecer.</td>
<td><b>Seis papéis de parede</b>, ou uma imagem sua.</td>
</tr>
</table>

### 5 · Seu idioma

<img src="../../docs/assets/readme/languages.webp" alt="Seu idioma" width="100%">

O Gennium começa no idioma do seu sistema e pode ser alterado a qualquer momento. O tradutor passa páginas e textos selecionados para o seu idioma.

<a id="why"></a>

## Por que o Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Tamanho do aplicativo | 19 MB | 328 MB | 641 MB |
| Tempo para abrir | 0,35 s | 0,39 s | 0,41 s |
| Memória sem nenhum site | 84 MB | 353 MB | 198 MB |
| Memória com cinco sites, após 1 minuto | 934 MB | 909 MB | 842 MB |
| Memória com cinco sites, após 5 minutos | 456 MB | 860 MB | 800 MB |

Medido em três rodadas, em 30 e 31 de dezembro de 2026, em um Mac com M5 Pro e 24 GB de memória. A tabela mostra o valor do meio. Cada navegador rodou sozinho com um perfil vazio. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Baixar

**No Mac, uma única linha é o jeito mais simples.** Cole-a no Terminal, e o Gennium abre sem aviso da Apple. Ela também funciona no Linux:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Seu computador | Arquivo | Requisitos |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 ou posterior, Apple silicon ou Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 ou 11 de 64 bits |
| **Windows, sem instalar** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Os mesmos; roda de qualquer pasta ou de um pendrive USB |
| **Windows de 32 bits** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10 de 32 bits |
| **Linux** (prévia) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 ou posterior: `sudo apt install ./Gennium.deb` |

No PowerShell do Windows:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

O script baixa o arquivo para o seu computador, verifica a assinatura e só então o instala. A mesma linha também atualiza o Gennium.

<details>
<summary><b>Primeira abertura no Mac</b></summary>

Instalado com a linha acima, o Gennium simplesmente abre. Com a imagem de disco, há um passo a mais. Abra a imagem de disco e arraste o Gennium para a pasta Aplicativos. Na primeira vez, o macOS avisa que não pode verificar o desenvolvedor, porque o Gennium não é registrado na Apple. Abra Ajustes do Sistema, depois Privacidade e Segurança, role para baixo e clique em Abrir Mesmo Assim (Open Anyway).

</details>

<details>
<summary><b>Primeira abertura no Windows</b></summary>

Abra o instalador. O Windows instala o Gennium, que depois abre sozinho. Se o Windows mostrar um aviso azul, clique em Mais informações (More info) e depois em Executar assim mesmo (Run anyway): o instalador não tem certificado pago. O Windows 10 também pode precisar do [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) gratuito da Microsoft.

</details>

<a id="how"></a>

## Como funciona

A janela, as abas, os menus, as configurações e a tela inicial são desenhados pelo código Rust do próprio Gennium, comum a todas as edições. As páginas são exibidas pelo mecanismo do sistema: WebKit no macOS, Microsoft WebView2 (Chromium) no Windows e WebKitGTK no Linux. Por isso o navegador não precisa trazer um mecanismo próprio.

<a id="development"></a>

## Desenvolvimento

Você precisa do [Rust](https://rustup.rs/). Os resultados são gravados em `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

A estrutura do projeto e as regras para mudanças estão em [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Perguntas frequentes

<details>
<summary><b>É gratuito?</b></summary>

Sim, e o código-fonte é aberto sob a Apache License 2.0.

</details>

<details>
<summary><b>Como sei que os arquivos são seguros?</b></summary>

O GitHub gera cada arquivo em público a partir deste código-fonte, em suas próprias máquinas, e registra de qual versão do código ele veio. Qualquer pessoa pode conferir: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. O Gennium e o instalador de uma linha também verificam uma assinatura cuja chave não está no GitHub. Assim, nem quem invadir a conta consegue infiltrar outro arquivo.

</details>

<details>
<summary><b>Minhas extensões do Chrome funcionam?</b></summary>

No Windows elas rodam no mecanismo Chromium. No Mac elas rodam no WebKit, onde muitas funcionam e algumas não. No Linux elas ainda não rodam.

</details>

<details>
<summary><b>E as minhas senhas?</b></summary>

No Windows, o Gennium as salva e as importa de um arquivo CSV. No Mac, use um gerenciador de senhas como extensão; a primeira abertura oferece Bitwarden, 1Password e Dashlane. No Linux, use por enquanto o aplicativo de um gerenciador de senhas.

</details>

<details>
<summary><b>Como recebo uma nova versão?</b></summary>

O Gennium avisa você. No Windows e no Mac, ele instala a nova versão quando você concorda e abre de novo com as suas abas. No Linux, o botão abre a página de download.

</details>

<details>
<summary><b>Como faço para remover?</b></summary>

No Windows, em Configurações, Aplicativos. No Mac, arraste o Gennium para o Lixo.

</details>

<a id="privacy"></a>

## Privacidade

O Gennium não envia dados de uso. Histórico, favoritos, configurações e os totais da pegada de carbono ficam no seu computador. Ele só contata outros servidores para o que você usa: os sites que você abre ou salva, o buscador, o tradutor, a loja de extensões, o DNS escolhido e o GitHub para novas versões.

O mecanismo web avisa sobre sites perigosos. No Windows é o Microsoft Defender SmartScreen: ele verifica os sites que você abre e os arquivos que baixa, e envia dados sobre eles à Microsoft ([declaração de privacidade](https://aka.ms/privacy)). No Mac, a verificação é a do Safari, com o Google e a Apple; o endereço em si não é enviado. Você pode desativá-la em Configurações, Privacidade. No Linux não há essa verificação.

O WebView2, o mecanismo no Windows, também envia dados de diagnóstico à Microsoft. A quantidade é definida no Windows, em Diagnóstico e comentários. Quando uma página trava, o Gennium guarda o relatório no seu computador.

<a id="license"></a>

## Licença

[Apache License 2.0](../../LICENSE). As partes de terceiros estão listadas em [THIRD-PARTY.md](../../THIRD-PARTY.md).
