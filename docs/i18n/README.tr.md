<p align="center">
  <picture>
    <source srcset="../../docs/assets/readme/hero-dark.webp" media="(prefers-color-scheme: dark)">
    <img src="../../docs/assets/readme/hero.webp" alt="Gennium: Rust ile yazılmış hafif ve güvenli bir web tarayıcısı." width="100%">
  </picture>
</p>

<h1 align="center">Gennium</h1>

<p align="center"><b>Rust ile yazılmış hafif ve güvenli bir web tarayıcısı.</b><br>
Kendi gökyüzü ve gezinmenizin karbon ayak izini gösteren bir ölçeriyle.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/mubaroqadb/Gennium" alt="License: Apache-2.0"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases/latest"><img src="https://img.shields.io/github/v/release/mubaroqadb/Gennium" alt="Latest release"></a>
  <a href="https://github.com/mubaroqadb/Gennium/releases"><img src="https://img.shields.io/github/downloads/mubaroqadb/Gennium/total" alt="Downloads"></a>
  <a href="https://github.com/mubaroqadb/Gennium/stargazers"><img src="https://img.shields.io/github/stars/mubaroqadb/Gennium?style=flat" alt="GitHub stars"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.cs.md">Čeština</a> · <a href="README.hu.md">Magyar</a> · <b>Türkçe</b> · <a href="README.ru.md">Русский</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.ms.md">Bahasa Melayu</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.hi.md">हिन्दी</a> · <a href="README.ar.md">العربية</a> · <a href="README.he.md">עברית</a></p>

<p align="center">
  <a href="#download"><b>İndir</b></a> ·
  <a href="#demo"><b>Tanıtım</b></a> ·
  <a href="#faq"><b>Sık sorulanlar</b></a> ·
  <a href="#privacy"><b>Gizlilik</b></a> ·
  <a href="#development"><b>Geliştirme</b></a>
</p>

Gennium, her gün kullanım için ücretsiz ve açık kaynaklı bir tarayıcıdır. Hızlı açılır, reklamları ilk sayfadan itibaren engeller ve gezinmenizin bedelini her zaman gösterir: bilgisayarınızın belleği ve yüklediğiniz verinin CO₂ karşılığı. Hesap gerekmez ve Gennium ne yaptığınızı kimseye bildirmez.

- **Hafif.** Programın kendisi yaklaşık 5 MB. Bıraktığınız sekmeler uyur ve Gennium’un ne kadar bellek kullanabileceğine siz karar verirsiniz.
- **Güvenli.** Reklamlar ve izleyiciler baştan engellenir, siteler önce HTTPS ile açılır, DNS şifrelenebilir ve Gennium kullanım verisi göndermez.
- **Ayak izinin farkında.** Bellek ölçerin yanında bugünkü verinin kaç gram CO₂ ettiğini görürsünüz.
- **İstediğinizde özel.** Meteor sekmesi 5 ila 60 dakika sonra kendini kapatır, geçmişini ve çerezlerini de götürür.
- **Eksiksiz.** Okuyucu modu, çevirmen, küçük pencerede video, duraklatılıp sürdürülen indirmeler, profiller, aynı sitede birden çok hesap için kapsayıcılar ve Chrome Web Store uzantıları.
- **Yapay zekâ ajanlarına açık.** Claude Code, Codex ve diğerleri, siz açtığınızda ve her siteye izin verdiğinizde kendi sekmelerinde çalışabilir.
- **23 dilde**, sağdan sola yazılanlar dahil.

**Edinin:** [macOS](#download) · [Windows](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) · [Windows, kurulumsuz](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) · [Linux](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb)<br>
macOS ve Windows şimdiden hazır. Linux önizleme olarak sunuluyor.

<a id="demo"></a>

## Tanıtım

### 1 · Başlangıç sayfası

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/start-windows.webp" alt="Windows. Arama, adres açma, açık bir sekmeye geçme ve komutlar için tek kutu; hemen altında yer imleriniz ve son sayfalar."></td>
<td width="46%"><img src="../../docs/assets/readme/start-macos.webp" alt="macOS. Aynı sayfa geceleyin, gezegenin üstünde yıldızlarla."></td>
</tr>
<tr>
<td><b>Windows.</b> Arama, adres açma, açık bir sekmeye geçme ve komutlar için tek kutu; hemen altında yer imleriniz ve son sayfalar.</td>
<td><b>macOS.</b> Aynı sayfa geceleyin, gezegenin üstünde yıldızlarla.</td>
</tr>
</table>

### 2 · Gezegen gibi sekmeler

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/tabs.webp" alt="Gezegen gibi sekmeler"></td>
<td>Öndeki sekme halkalı bir gezegendir. Sayfa yüklenirken halkada bir ay dolaşır. Hilal, bellek tasarrufu için uyuyan sekmeleri gösterir; bir grubun sekmeleri ise takımyıldız gibi birbirine bağlanır. Sekmeler yanda ya da isterseniz üstte durur. Her biri kaç megabayt kullandığını gösterir, alttaki çubuk da bunları sınırınıza göre toplar.</td>
</tr>
</table>

### 3 · Karbon ayak izi

<table>
<tr>
<td width="46%"><img src="../../docs/assets/readme/footprint.webp" alt="Karbon ayak izi"></td>
<td>Bugünü, son 30 günü ve hesabın nasıl yapıldığını görmek için yaprağa tıklayın. Veri tahmin edilmez, sayılır. CO₂ karşılığı ise <a href="https://sustainablewebdesign.org/estimating-digital-emissions/">Sustainable Web Design Model</a> yöntemine göre bir tahmindir: gigabayt başına yaklaşık 148 gram.</td>
</tr>
</table>

### 4 · Kendinize göre yapın

<table>
<tr>
<td width="54%"><img src="../../docs/assets/readme/dark-side.webp" alt="Koyu mod. Koyu modu olmayan siteler de koyulaşabilir."></td>
<td width="46%"><img src="../../docs/assets/readme/settings-windows.webp" alt="Altı duvar kâğıdı ya da kendi resminiz."></td>
</tr>
<tr>
<td><b>Koyu mod.</b> Koyu modu olmayan siteler de koyulaşabilir.</td>
<td><b>Altı duvar kâğıdı</b> ya da kendi resminiz.</td>
</tr>
</table>

### 5 · Sizin diliniz

<img src="../../docs/assets/readme/languages.webp" alt="Sizin diliniz" width="100%">

Gennium sisteminizin dilinde başlar ve dili istediğiniz an değiştirebilirsiniz. Çevirmen, sayfaları ve seçili metni dilinize çevirir.

<a id="why"></a>

## Neden Gennium

| | Gennium | Helium | Brave |
| --- | ---: | ---: | ---: |
| Uygulama boyutu | 19 MB | 328 MB | 641 MB |
| Açılma süresi | 0,35 s | 0,39 s | 0,41 s |
| Web sitesi yokken bellek | 84 MB | 353 MB | 198 MB |
| Beş web sitesiyle bellek, 1 dakika sonra | 934 MB | 909 MB | 842 MB |
| Beş web sitesiyle bellek, 5 dakika sonra | 456 MB | 860 MB | 800 MB |

30 ve 31 Aralık 2026’da, M5 Pro işlemcili ve 24 GB bellekli bir Mac’te üç turda ölçüldü. Tablo ortadaki değeri gösterir. Her tarayıcı boş bir profille tek başına çalıştı. [`mac/bench/ukur.py`](../../mac/bench/ukur.py)

<a id="download"></a>

## İndir

**Mac’te en kolay yol tek satırdır.** Terminal’e yapıştırın; Gennium, Apple’ın uyarısı olmadan açılır. Linux’ta da çalışır:

```sh
curl -fsSL https://github.com/mubaroqadb/Gennium/releases/latest/download/install.sh | sh
```

| Bilgisayarınız | Dosya | Gerekenler |
| --- | --- | --- |
| **Mac** | [`Gennium.dmg`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.dmg) | macOS 15.4 veya sonrası, Apple silicon veya Intel |
| **Windows** | [`Gennium.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.msi) | 64 bit Windows 10 veya 11 |
| **Windows, kurulumsuz** | [`Gennium-Portable.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable.zip) | Aynısı; her klasörden veya USB bellekten çalışır |
| **Windows, 32 bit** | [`Gennium-32bit.msi`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-32bit.msi), [`Gennium-Portable-32bit.zip`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-Portable-32bit.zip) | 32 bit Windows 10 |
| **Linux** (önizleme) | [`Gennium.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium.deb), [`Gennium-arm64.deb`](https://github.com/mubaroqadb/Gennium/releases/latest/download/Gennium-arm64.deb) | Ubuntu 24.04, Debian 13 veya sonrası: `sudo apt install ./Gennium.deb` |

Windows’ta PowerShell’de:

```powershell
irm https://github.com/mubaroqadb/Gennium/releases/latest/download/install.ps1 | iex
```

Betik, bilgisayarınıza uygun dosyayı indirir, imzasını denetler ve ancak ondan sonra yükler. Aynı satır Gennium’u günceller de.

<details>
<summary><b>Mac’te ilk açılış</b></summary>

Yukarıdaki satırla kurulduğunda Gennium doğrudan açılır. Disk görüntüsüyle bir adım daha gerekir. Disk görüntüsünü açın ve Gennium’u Uygulamalar klasörüne sürükleyin. İlk seferinde macOS, Gennium Apple’a kayıtlı olmadığı için geliştiriciyi denetleyemediğini söyler. Sistem Ayarları’nı, ardından Gizlilik ve Güvenlik’i açın, aşağı kaydırın ve Yine de Aç (Open Anyway) düğmesine tıklayın.

</details>

<details>
<summary><b>Windows’ta ilk açılış</b></summary>

Kurucuyu açın. Windows Gennium’u kurar, ardından Gennium kendiliğinden açılır. Windows mavi bir uyarı gösterirse Ek bilgi (More info), sonra Yine de çalıştır (Run anyway) seçeneğine tıklayın: kurucunun ücretli bir sertifikası yok. Windows 10 ayrıca Microsoft’un ücretsiz [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) bileşenini gerektirebilir.

</details>

<a id="how"></a>

## Nasıl çalışır

Pencereyi, sekmeleri, menüleri, ayarları ve başlangıç sayfasını, tüm sürümlerin paylaştığı Gennium’un kendi Rust kodu çizer. Web sayfalarını sistemin motoru gösterir: macOS’ta WebKit, Windows’ta Microsoft WebView2 (Chromium), Linux’ta WebKitGTK. Bu yüzden tarayıcının bir motor taşıması gerekmez.

<a id="development"></a>

## Geliştirme

[Rust](https://rustup.rs/) gerekir. Sonuçlar `dist/` klasörüne yazılır.

```sh
mac/build.sh --test --dmg    # macOS
linux/build.sh --test --deb  # Linux
```

```powershell
.\build.ps1 -Test            # Windows
```

Proje düzeni ve değişiklik kuralları [CONTRIBUTING.md](../../CONTRIBUTING.md) dosyasındadır.

<a id="faq"></a>

## Sık sorulanlar

<details>
<summary><b>Ücretsiz mi?</b></summary>

Evet, kaynak kodu da Apache License 2.0 ile açıktır.

</details>

<details>
<summary><b>Dosyaların güvenli olduğunu nereden bileceğim?</b></summary>

GitHub her dosyayı bu kaynak koddan, kendi makinelerinde ve herkesin gözü önünde derler; kodun hangi sürümünden geldiğini de kaydeder. Bunu herkes denetleyebilir: `gh attestation verify Gennium.dmg --repo mubaroqadb/Gennium`. Gennium ve tek satırlık yükleyici ayrıca, anahtarı GitHub’da bulunmayan bir imzayı denetler. Yani oradaki hesaba sızan biri bile başka bir dosya sokamaz.

</details>

<details>
<summary><b>Chrome uzantılarım çalışır mı?</b></summary>

Windows’ta Chromium motorunda çalışırlar. Mac’te WebKit içinde çalışırlar; çoğu çalışır, bazıları çalışmaz. Linux’ta henüz çalışmazlar.

</details>

<details>
<summary><b>Parolalarım ne olacak?</b></summary>

Windows’ta Gennium onları saklar ve CSV dosyasından içe aktarır. Mac’te uzantı olarak bir parola yöneticisi kullanın; ilk açılış Bitwarden, 1Password ve Dashlane önerir. Linux’ta şimdilik bir parola yöneticisinin uygulamasını kullanın.

</details>

<details>
<summary><b>Yeni sürümü nasıl alırım?</b></summary>

Gennium size haber verir. Windows’ta ve Mac’te yeni sürümü onayınızla kurar ve sekmelerinizle yeniden açılır. Linux’ta düğme indirme sayfasını açar.

</details>

<details>
<summary><b>Nasıl kaldırırım?</b></summary>

Windows’ta Ayarlar, Uygulamalar bölümünden. Mac’te Gennium’u Çöp Sepeti’ne sürükleyin.

</details>

<a id="privacy"></a>

## Gizlilik

Gennium kullanım verisi göndermez. Geçmiş, yer imleri, ayarlar ve karbon ayak izi toplamları bilgisayarınızda kalır. Diğer sunuculara yalnızca kullandıklarınız için bağlanır: açtığınız veya kaydettiğiniz siteler, arama motoru, çevirmen, uzantı mağazası, seçtiğiniz DNS ve yeni sürümler için GitHub.

Web motoru tehlikeli siteler hakkında uyarır. Windows’ta bu Microsoft Defender SmartScreen’dir: açtığınız siteleri ve indirdiğiniz dosyaları denetler, bunlarla ilgili verileri Microsoft’a gönderir ([gizlilik bildirimi](https://aka.ms/privacy)). Mac’te denetim Safari’nin denetimidir, Google ve Apple ile yapılır; adresin kendisi gönderilmez. Ayarlar’ın Gizlilik bölümünden kapatabilirsiniz. Linux’ta böyle bir denetim yoktur.

Windows’taki motor WebView2, Microsoft’a tanılama verileri de gönderir. Ne kadar gönderileceği Windows’ta Tanılama ve geri bildirim bölümünden ayarlanır. Bir sayfa çökerse Gennium raporu bilgisayarınızda tutar.

<a id="license"></a>

## Lisans

[Apache License 2.0](../../LICENSE). Başkalarına ait bölümler [THIRD-PARTY.md](../../THIRD-PARTY.md) dosyasında listelenir.
