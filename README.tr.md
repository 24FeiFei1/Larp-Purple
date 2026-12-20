![Larp-Purple Windows x64](docs/assets/banner.svg)

# Larp-Purple

Larp-Purple, uyumlu Xbox Series X|S oyunlarını Windows’ta çalıştırır. Destek ve performans oyuna ve bilgisayarınıza göre değişir. Yasal olarak edindiğiniz kendi oyun dosyalarınızı kullanın.

Larp-Purple, [larp-more-better](https://git.gtahub.st/larp-more-better/larp-more-better) ve CuddlyBlanket’in larp-frontier çalışmasına dayanan, bağımsız ve açık kaynaklı bir projedir.

[English](README.md) · [Proje web sitesi](https://24feifei1.github.io/Larp-Purple/) · [Windows indirmeleri](https://github.com/24FeiFei1/Larp-Purple/releases) · [Derleme ve test](BUILDING.md) · [Ölçümler](BENCHMARKS.md) · [Uyumluluk](COMPATIBILITY.md) · [Değişiklikler](CHANGELOG.md)

[![Kararlılık iş akışı](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml/badge.svg?branch=main)](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml)

## Windows kurulumu

1. [Sistem gereksinimlerine ve bilinen sorunlara](COMPATIBILITY.md) bakın. Mevcut önizleme temiz bir larp-more-better 0.7.0-hotfix2 kurulumu gerektirir.
2. Oyun kayıtlarınızı yedekleyin ve kurulumu ayrı bir klasöre kopyalayın.
3. Windows ZIP dosyasını indirin, SHA-256 değerini sürümün `SHA256SUMS.txt` dosyasından doğrulayın ve arşivi hazırladığınız klasöre açın.
4. `larp-launcher.exe` dosyasını açın. Oyunun .exe dosyasını veya `MicrosoftGame.config` dosyasını içeren klasörü seçin, bir grafik profili seçin ve **Play** düğmesine basın.

Geri dönmek için özgün kurulum klasörünü saklayın. Klasör farklı işlemci derlemeleri içeriyorsa standart derlemeyi `larp-launcher.exe --play --force-v3` ile başlatın. [Kurulum ve geri alma kılavuzu](docs/releases.md).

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
