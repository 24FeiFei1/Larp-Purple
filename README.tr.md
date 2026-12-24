![Larp-Purple Windows x64](docs/assets/banner.svg)

# Larp-Purple

[Larp-Purple 3D tanıtımı](https://24feifei1.github.io/Larp-Purple/tr/#media) · [Performans ölçümleri](BENCHMARKS.md)

[Larp-Purple arayüz turu (GIF)](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.1/launcher-tour.gif) · [Temiz Windows kurulum testi](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/release-smoke.yml)

Larp-Purple, uyumlu Xbox Series X|S oyunlarını Windows’ta çalıştırır. Destek ve performans oyuna ve bilgisayarınıza göre değişir. Yasal olarak edindiğiniz kendi oyun dosyalarınızı kullanın.

Larp-Purple bağımsız ve açık kaynaklı bir projedir. [Kaynak projeler ve katkılar](CREDITS.md).

[English](README.md) · [Proje web sitesi](https://24feifei1.github.io/Larp-Purple/) · [Windows indirmeleri](https://github.com/24FeiFei1/Larp-Purple/releases) · [Derleme ve test](BUILDING.md) · [Ölçümler](BENCHMARKS.md) · [Uyumluluk](COMPATIBILITY.md) · [Değişiklikler](CHANGELOG.md)

[![Kararlılık iş akışı](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml/badge.svg?branch=main)](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml)

Larp-Purple, Windows başlatıcısını, grafik ayarlarını ve shader tanılamasını bir araya getiriyor. Donanım ve FPS sonuçları için [hotfix2 karşılaştırmasına](BENCHMARKS.md#comparison-with-hotfix2) bakın.

## Windows kurulumu

En yeni Windows ZIP dosyasını [GitHub Releases](https://github.com/24FeiFei1/Larp-Purple/releases) sayfasından indirin. Oyun kayıtlarınızı yedekleyin ve ZIP dosyasının SHA-256 değerini sürümün `SHA256SUMS.txt` dosyasından doğrulayın.

- **Standalone ZIP**. Temp dışında bir klasöre çıkarıp larp-launcher.exe dosyasını açın. İlk Play sırasında eksikse Microsoft Direct3D 12 paketi NuGet üzerinden indirilir (34 MB). Elle kurulum için Setup.cmd kullanılabilir. NVIDIA DLSS ve Frame Generation için **Tools → Download Streamline** düğmesine basın (276 MB).
- **`-windows-x64.zip`**. Pakete uygun 0.7.0-hotfix2 temel kurulumunu ayrı bir klasöre kopyalayın ve ZIP dosyasını bu kopyaya açın. [Arşivdeki kurulum adımları](docs/releases.md#older-releases).

`larp-launcher.exe` dosyasını açın, oyunun .exe dosyasını veya `MicrosoftGame.config` dosyasını içeren klasörü seçin ve **Play** düğmesine basın. [Sistem gereksinimleri ve bilinen sorunlar](COMPATIBILITY.md) · [Kurulum ve geri alma kılavuzu](docs/releases.md).

## 0.8.2 kayıt ve pipeline konumları

ZIP dosyasını Temp dışında kalıcı bir klasöre çıkarın. Oyunu seçip **Tools → Save manager → Choose save location** düğmesine basın. Kayıtlar seçtiğiniz klasörde <code>data/oyun-kimliği/saves</code> altına kopyalanır. Eski kopya yerinde kalır. Hedefte kayıt varsa farklı bir klasör seçin veya **Import from folder** ile içe aktarın. Güncellemede lmb.toml dosyasını koruyun. Temiz kurulumda oyunu başlatmadan önce eski kayıt konumunu yeniden seçin.

**Back up before play** seçeneği açıksa oyun öncesinde değişen kayıtlar yedeklenir. Yedekler siz silene kadar tutulur. Geri yükleme öncesindeki ilerlemeniz ayrı bir yedek olarak korunur. **Open backups** ile klasörü açıp yedekleri başka bir diske kopyalayabilirsiniz.

**Tools → Shaders & pipelines** ekranında **Choose pipeline folder** ile ayrı bir konum seçebilir, **Open pipelines** ile klasörü açabilir ve **Reset to default** ile varsayılan yola dönebilirsiniz. Eski pipeline dosyaları yerinde kalır. Önbellek varsayılan olarak %LOCALAPPDATA%\\Larp-Purple altında tutulur. Önbelleği silerseniz shader’lar yeniden derlenir.

## Mimari

![Çalışma zamanı mimarisi](docs/assets/architecture.svg)

| Alan | Kaynak |
| --- | --- |
| Çalışma zamanı, yükleme ve GDK hizmetleri | [apps/larp](apps/larp), [larp-loader](crates/larp-loader), [larp-hle](crates/larp-hle) |
| Grafik, kaynak ömrü ve eşzamanlama | [larp-gpu](crates/larp-gpu) |
| Gölgelendirici çevirisi ve işlem hattı önbelleği | [larp-shader](crates/larp-shader), [larp-pipeline](crates/larp-pipeline) |
| Masaüstü başlatıcısı ve ayarlar | [launcher](launcher) |

## Sonuçlar ve bilinen sorunlar

Ryzen 5 5600G ve RTX 4060 ile yapılan 138 saniyelik bir testte, 1080p ve kare üretimi kapalıyken ortalama **27,43 FPS** ölçüldü. Test açılış ve dış mekân sahnelerini kapsadı. İlk saniyelerde başlatıcı kontrolleri de çalışıyordu. [Test ayarları ve sonuçları](BENCHMARKS.md).

Uzun oynanış, görüntü karşılaştırmaları ve daha geniş donanım matrisi henüz doğrulanmadı. Uzun kullanımda görülen cihaz kaybı araştırılıyor. Test edilen donanım ile bilinen sorunlar [uyumluluk sayfasında](COMPATIBILITY.md), kalan doğrulama adımları [yol haritasında](ROADMAP.md) yer alır.

## Sorun giderme

Sürümü veya commit'i, hata kodunu, donanımı, sürücüyü, profili, görüntü ayarlarını ve hatayı tekrar oluşturma adımlarını kaydedin. `bin\larp.exe zip-logs` ile yerel günlük arşivi oluşturun. Paylaşmadan önce kişisel bilgileri çıkarın ve aynı sorunun daha önce bildirilip bildirilmediğini kontrol edin. [Katkı rehberi](CONTRIBUTING.md) · [Sorun giderme](docs/troubleshooting-and-crashes.md) · [Özel güvenlik bildirimi](SECURITY.md).

## Lisans ve katkılar

Larp-Purple, [GPL-3.0-or-later](LICENSE) lisansıyla yayımlanır. Kullanma hakkına sahip olduğunuz oyun dosyalarını kullanın. Proje kendi kodunu ve lisans bildirimlerini dağıtır. [Özgün katkılar ve derleme geçmişi](CREDITS.md) · [Üçüncü taraf bildirimleri](packaging/frontier-launcher/THIRD-PARTY.txt).
