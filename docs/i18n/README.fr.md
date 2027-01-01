<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Un navigateur web léger et sûr, écrit en Rust." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Un navigateur web léger et sûr, écrit en Rust.</b><br>
Avec son propre ciel et un compteur de l’empreinte carbone de votre navigation.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <b>Français</b> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>Télécharger</b></a> ·
  <a href="#demo"><b>Démonstration</b></a> ·
  <a href="#faq"><b>Questions fréquentes</b></a> ·
  <a href="#privacy"><b>Confidentialité</b></a> ·
  <a href="#development"><b>Développement</b></a>
</p>

Gennium est un navigateur gratuit et open source pour tous les jours. Il s’ouvre vite, bloque les publicités dès la première page et montre toujours ce que coûte votre navigation : la mémoire de l’ordinateur et le CO₂ des données chargées. Aucun compte n’est nécessaire, et Gennium ne rapporte pas ce que vous faites.

- **Léger.** Le programme lui-même pèse environ 5 Mo. Les onglets délaissés se mettent en veille, et vous décidez de la mémoire que Gennium peut utiliser.
- **Sûr.** Publicités et traqueurs sont bloqués dès le départ, les sites s’ouvrent d’abord en HTTPS, le DNS peut être chiffré et Gennium n’envoie aucune donnée d’utilisation.
- **Conscient de son empreinte.** À côté du compteur de mémoire, vous voyez combien de grammes de CO₂ représentent les données du jour.
- **Privé quand vous le voulez.** Un onglet Météore se ferme tout seul après 5 à 60 minutes et emporte son historique et ses cookies.
- **Complet.** Mode lecture, traducteur, vidéo dans une petite fenêtre, téléchargements avec pause et reprise, profils, conteneurs pour plusieurs comptes sur un même site et extensions du Chrome Web Store.
- **Ouvert aux agents IA.** Claude Code, Codex et d’autres peuvent travailler dans leurs propres onglets, une fois que vous les activez et autorisez chaque site.
- **En 23 langues**, y compris de droite à gauche.

**L’obtenir :** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, sans installation](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS et Windows sont déjà disponibles. Linux est proposé en avant-première.

<a id="demo"></a>

## Démonstration

### 1 · Page de démarrage

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Un seul champ pour chercher, ouvrir une adresse, passer à un onglet ouvert ou lancer une commande, avec vos favoris et les dernières pages juste en dessous."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. La même page la nuit, avec des étoiles au-dessus de la planète."></td>
</tr>
<tr>
<td><b>Windows.</b> Un seul champ pour chercher, ouvrir une adresse, passer à un onglet ouvert ou lancer une commande, avec vos favoris et les dernières pages juste en dessous.</td>
<td><b>macOS.</b> La même page la nuit, avec des étoiles au-dessus de la planète.</td>
</tr>
</table>

### 2 · Des onglets comme des planètes

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Des onglets comme des planètes"></td>
<td>L’onglet actif est une planète avec un anneau. Pendant le chargement d’une page, une lune parcourt l’anneau. Un croissant signale les onglets en veille, qui économisent la mémoire, et les onglets d’un groupe sont reliés comme une constellation. Les onglets se trouvent sur le côté ou, si vous préférez, en haut. Chacun indique combien de mégaoctets il occupe, et la barre du bas en fait le total par rapport à votre limite.</td>
</tr>
</table>

### 3 · Empreinte carbone

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Empreinte carbone"></td>
<td>Cliquez sur la feuille pour voir la journée, les 30 derniers jours et la méthode de calcul. Les données sont comptées, pas devinées. Leur conversion en CO₂ est une estimation selon le <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a> : environ 148 grammes par gigaoctet.</td>
</tr>
</table>

### 4 · À votre goût

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Mode sombre. Les sites sans mode sombre peuvent aussi s’assombrir."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Six fonds d’écran, ou votre propre image."></td>
</tr>
<tr>
<td><b>Mode sombre.</b> Les sites sans mode sombre peuvent aussi s’assombrir.</td>
<td><b>Six fonds d’écran</b>, ou votre propre image.</td>
</tr>
</table>

### 5 · Votre langue

<img src="../../docs/assets/readme/languages.webp" alt="Votre langue" width="100%">

Gennium démarre dans la langue de votre système, et vous pouvez en changer à tout moment. Le traducteur traduit les pages et le texte sélectionné dans votre langue.

<a id="why"></a>

## Pourquoi Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Taille de l’application | 19 MB | 328 MB | 641 MB |
| Temps d’ouverture | 0,35 s | 0,39 s | 0,41 s |
| Mémoire sans site | 84 MB | 353 MB | 198 MB |
| Mémoire avec cinq sites, après 1 minute | 934 MB | 909 MB | 842 MB |
| Mémoire avec cinq sites, après 5 minutes | 456 MB | 860 MB | 800 MB |

Mesuré en trois séries, les 30 et 31 décembre 2026, sur un Mac avec M5 Pro et 24 Go de mémoire. Le tableau donne la valeur médiane. Chaque navigateur tournait seul avec un profil vide. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## Télécharger

**Sur Mac, une seule ligne est le plus simple.** Collez-la dans le Terminal, et Gennium s’ouvre sans avertissement d’Apple. Elle fonctionne aussi sous Linux :

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Votre ordinateur | Fichier | Il vous faut |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 ou plus récent, Apple silicon ou Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | Windows 10 ou 11 en 64 bits |
| **Windows, sans installation** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | La même chose ; fonctionne depuis n’importe quel dossier ou une clé USB |
| **Windows en 32 bits** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | Windows 10 en 32 bits |
| **Linux** (avant-première) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 ou plus récent: `sudo apt install ./Gennium.deb` |

Dans PowerShell sous Windows :

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Le script télécharge le fichier adapté à votre ordinateur, vérifie sa signature et ne l’installe qu’ensuite. La même ligne met aussi Gennium à jour.

<details>
<summary><b>Premier lancement sur Mac</b></summary>

Installé avec la ligne ci-dessus, Gennium s’ouvre directement. Avec l’image disque, il faut une étape de plus. Ouvrez l’image disque et faites glisser Gennium dans le dossier Applications. La première fois, macOS indique qu’il ne peut pas vérifier le développeur, car Gennium n’est pas enregistré auprès d’Apple. Ouvrez Réglages Système, puis Confidentialité et sécurité, faites défiler et cliquez sur Ouvrir quand même (Open Anyway).

</details>

<details>
<summary><b>Premier lancement sur Windows</b></summary>

Ouvrez le programme d’installation. Windows installe Gennium, qui s’ouvre ensuite tout seul. Si Windows affiche un avertissement bleu, cliquez sur Informations complémentaires (More info), puis sur Exécuter quand même (Run anyway) : le programme n’a pas de certificat payant. Windows 10 peut aussi avoir besoin du [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) gratuit de Microsoft.

</details>

<a id="how"></a>

## Fonctionnement

La fenêtre, les onglets, les menus, les paramètres et la page de démarrage sont dessinés par le code Rust de Gennium, commun à toutes les éditions. Les pages web sont affichées par le moteur du système : WebKit sur macOS, Microsoft WebView2 (Chromium) sur Windows et WebKitGTK sur Linux. Le navigateur n’a donc pas à embarquer de moteur.

<a id="development"></a>

## Développement

Il vous faut [Rust](https://rustup.rs/). Les résultats sont écrits dans `dist/`.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

La structure du projet et les règles pour les changements se trouvent dans [CONTRIBUTING.md](../../CONTRIBUTING.md).

<a id="faq"></a>

## Questions fréquentes

<details>
<summary><b>Est-ce gratuit ?</b></summary>

Oui, et le code source est ouvert sous Apache License 2.0.

</details>

<details>
<summary><b>Comment savoir si les fichiers sont sûrs ?</b></summary>

GitHub construit chaque fichier au vu de tous à partir de ce code source, sur ses propres machines, et note de quelle version du code il provient. Chacun peut le vérifier : `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium et l’installation en une ligne vérifient aussi une signature dont la clé ne se trouve pas sur GitHub. Même une personne qui s’introduirait dans le compte ne pourrait donc pas glisser un autre fichier.

</details>

<details>
<summary><b>Mes extensions Chrome fonctionnent-elles ?</b></summary>

Sur Windows, elles tournent dans le moteur Chromium. Sur Mac, elles tournent dans WebKit, où beaucoup fonctionnent et certaines non. Sur Linux, elles ne fonctionnent pas encore.

</details>

<details>
<summary><b>Et mes mots de passe ?</b></summary>

Sur Windows, Gennium les enregistre et les importe depuis un fichier CSV. Sur Mac, utilisez un gestionnaire de mots de passe en extension ; le premier lancement propose Bitwarden, 1Password et Dashlane. Sur Linux, utilisez pour l’instant l’application d’un gestionnaire de mots de passe.

</details>

<details>
<summary><b>Comment obtenir une nouvelle version ?</b></summary>

Gennium vous prévient. Sur Windows et sur Mac, il installe la nouvelle version avec votre accord, puis se rouvre avec vos onglets. Sous Linux, le bouton ouvre la page de téléchargement.

</details>

<details>
<summary><b>Comment le supprimer ?</b></summary>

Sur Windows, dans Paramètres, Applications. Sur Mac, faites glisser Gennium dans la Corbeille.

</details>

<a id="privacy"></a>

## Confidentialité

Gennium n’envoie aucune donnée d’utilisation. L’historique, les favoris, les paramètres et les totaux de l’empreinte carbone restent sur votre ordinateur. Il ne contacte d’autres serveurs que pour ce que vous utilisez : les sites ouverts ou mis en favoris, le moteur de recherche, le traducteur, la boutique d’extensions, le DNS choisi et GitHub pour les nouvelles versions.

Le moteur web avertit des sites dangereux. Sous Windows, c’est Microsoft Defender SmartScreen : il vérifie les sites que vous ouvrez et les fichiers que vous téléchargez, et envoie des données à leur sujet à Microsoft ([déclaration de confidentialité](https://aka.ms/privacy)). Sur Mac, la vérification est celle de Safari, avec Google et Apple ; l’adresse elle-même n’est pas envoyée. Vous pouvez la désactiver dans Paramètres, Confidentialité. Sous Linux, cette vérification n’existe pas.

WebView2, le moteur sous Windows, envoie aussi des données de diagnostic à Microsoft. Leur étendue se règle dans Windows, sous Diagnostics et commentaires. Quand une page plante, Gennium garde le rapport sur votre ordinateur.

<a id="license"></a>

## Licence

[Apache License 2.0](../../LICENSE). Les éléments tiers sont listés dans [THIRD-PARTY.md](../../THIRD-PARTY.md).
