![Larp-Purple Windows x64](docs/assets/banner.svg)

# Larp-Purple

Larp-Purple, Xbox Series GDK oyunları için Windows x64 uyumluluk katmanıdır. Uyumlu x86-64 oyun kodunu yükler, GDK hizmetlerini Windows'a eşler, grafik komutlarını ve gölgelendiricileri Direct3D 12 için çevirir. CuddlyBlanket'in larp-frontier projesi üzerine geliştirilen [larp-more-better](https://git.gtahub.st/larp-more-better/larp-more-better) projesinin bir çatallamasıdır.

[English](README.md) · [Windows önizleme](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1) · [SHA-256](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.0-purple.1/SHA256SUMS.txt) · [Derleme ve test](BUILDING.md) · [Ölçümler](BENCHMARKS.md) · [Uyumluluk](COMPATIBILITY.md) · [Değişiklikler](CHANGELOG.md)

[![Kararlılık iş akışı](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml/badge.svg?branch=main)](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml)

## Windows kurulumu

1. Temiz bir larp-more-better 0.7.0-hotfix2 dağıtımı ve yasal olarak edinilmiş bir oyun dizini hazırlayın. [Donanım gereksinimlerini ve uyumluluk durumunu](COMPATIBILITY.md) kontrol edin.
2. Oyun kayıtlarınızı yedekleyin ve temel kurulumu ayrı bir test dizinine kopyalayın.
3. Windows önizleme paketini indirin ve ZIP dosyasının SHA-256 değerini yayımlanan değerle karşılaştırın. Paketi test kopyasına açın ve geri dönüş için özgün kurulumu saklayın.
4. `larp-launcher.exe` uygulamasını açın. `MicrosoftGame.config` veya oyun yürütülebilir dosyasını içeren dizini ve mevcut bir profili seçip **Play** düğmesine basın.

Önizleme paketi, temel dağıtımın çalışma zamanı kitaplıklarını ve sürüm bilgilerini kullanır. Temel dizinde başka CPU varyantları varsa standart x86-64-v3 ikili dosyasını seçmek için `larp-launcher.exe --play --force-v3` komutunu kullanın. Kayıtları geri kopyalamadan önce sürüm notlarını inceleyin. [Kurulum, paket içeriği ve geri dönüş](docs/releases.md).

## Mimari

![Çalışma zamanı mimarisi](docs/assets/architecture.svg)

| Alan | Kaynak |
| --- | --- |
| Çalışma zamanı, yükleme ve GDK hizmetleri | [apps/larp](apps/larp), [larp-loader](crates/larp-loader), [larp-hle](crates/larp-hle) |
| Grafik, kaynak ömrü ve eşzamanlama | [larp-gpu](crates/larp-gpu) |
| Gölgelendirici çevirisi ve işlem hattı önbelleği | [larp-shader](crates/larp-shader), [larp-pipeline](crates/larp-pipeline) |
| Masaüstü başlatıcısı ve ayarlar | [launcher](launcher) |

## Sonuçlar ve bilinen sorunlar

Önizleme, GPU kaynak ömrü ve fence denetimlerini düzeltir ve işlem hattı önbelleğindeki geçici kopyaları azaltır. Ryzen 5 5600G üzerinde yapılan bir önbellek kaydı aktarım testinde medyan süre 6,048 ms'den 3,008 ms'ye düştü. [Ölçüm yöntemi ve çalışma zamanı sonuçları](BENCHMARKS.md).

Uzun oynanış, görüntü karşılaştırmaları ve daha geniş donanım matrisi henüz doğrulanmadı. Uzun kullanımda görülen cihaz kaybı araştırılıyor. Test edilen donanım ile bilinen sorunlar [uyumluluk sayfasında](COMPATIBILITY.md), kalan doğrulama adımları [yol haritasında](ROADMAP.md) yer alır.

## Sorun giderme

Sürümü veya commit'i, hata kodunu, donanımı, sürücüyü, profili, görüntü ayarlarını ve hatayı tekrar oluşturma adımlarını kaydedin. `bin\larp.exe zip-logs` ile yerel günlük arşivi oluşturun. Paylaşmadan önce kişisel bilgileri çıkarın ve aynı sorunun daha önce bildirilip bildirilmediğini kontrol edin. [Katkı rehberi](CONTRIBUTING.md) · [Sorun giderme](docs/troubleshooting-and-crashes.md) · [Özel güvenlik bildirimi](SECURITY.md).

## Lisans ve katkılar

Larp-Purple, [GPL-3.0-or-later](LICENSE) lisansıyla yayımlanır. Kullanma hakkına sahip olduğunuz oyun dosyalarını kullanın. Proje kendi kodunu ve lisans bildirimlerini dağıtır. [Özgün katkılar ve derleme geçmişi](CREDITS.md) · [Üçüncü taraf bildirimleri](packaging/frontier-launcher/THIRD-PARTY.txt).
