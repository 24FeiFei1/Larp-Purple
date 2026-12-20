# Larp-Purple ana geliştirme planı

20 Aralık 2026 · [Kaynak depo](https://github.com/24FeiFei1/Larp-Purple) · [Üst depo](https://git.gtahub.st/larp-more-better/larp-more-better)

## Karar sırası

Amaç, aynı sahne ve aynı görsel iş yükünde olabildiğince yüksek gerçek FPS ve kararlılık. Öncelik sırası veri güvenliği ve çökmeler, görüntü doğruluğu, gerçek render hızı, bellek, kare süreleri, uyumluluk, kullanıcı deneyimi ve en son tasarım.

- İlk adım ayrı kararlılık commit’i. Ana sürümde `eac3579`, ilk çalışma ağacında `567f656`. Tanılama derlemesi ayrıca düzeltildi. Bu commit’leri koru.
- Son talimat önceki özel profil isteklerini geçersiz kılar. RTX 4060 / Zen 3 veya Purple Series X için ayrı grafik profili ekleme. Mevcut profillerin kalite değerlerini ve kullanıcı tercihlerini koru. Güvenli iyileştirmeleri çalışma zamanında bütün profillere uygula. Deneyleri ayrı dalda ve kapatılabilir tut.
- Zen 3 derlemesi bir CPU deneyi. Standart x86-64-v3 yolunu koru. Yalnızca aynı koşullarda ölçülmüş faydası bulunan ve ISA denetimlerinden geçen işlemci varyantlarını dağıt.
- Launcher tasarımı, README, marka ve görsel üretimi performans ve kararlılık aşamasından sonraya bırakıldı. Mevcut işlevleri koru. Önceki parlak mor tasarım ve pazarlama talimatlarının yerini sade tasarım aldı.

## Görüntü ve davranış sözleşmesi

Series X temelinde doku çözünürlüğü, filtreleme, mip seviyeleri, geometri, LOD, görüş mesafesi, RT, GI, AO, gölgeler, yansımalar, hacimsel ışık, hava, su, saç, kürk ve parçacıkları koru. Trafik, NPC, animasyon, fizik, simülasyon, görevler, kayıt, ses ve senkronizasyon değişmeyecek. DLSS, FSR, XeSS ve GDK uyumluluğunu koru.

Gizli kalite düşürme, dinamik çözünürlük hilesi, daha düşük upscaling modu, shader veya pass atlama, görünür nesne silme, sahte sistem çağrısı başarısı ve üretilen kareleri gerçek FPS sayma yasak. Bellek yetmiyorsa kapasite sorununu raporla. TDR, Defender, sürücü ve sistem güvenliğini test için değiştirme.

## Ölçüm hedefleri

Referans Ryzen 5 5600G (Zen 3, 6C/12T, 16 MiB L3), RTX 4060 8 GB, 16 GB DDR4-3600, Windows 11 x64, D3D12, 3440×1440 180 Hz ekran. Ekran modu ile render çıktısını ayrı kaydet. Ana test 1920×1080, Series X, DLSS Quality, Frame Generation kapalı. Hedef ortalama en az 60 gerçek FPS, 1% low en az 50 FPS, kare bütçesi 16,67 ms. Native 1080p ayrı seri.

| GPU | Gerçek FPS hedefi |
| --- | ---: |
| RTX 2060 6 GB | 30+ |
| RTX 3050 6 / 8 GB | 30–45 / 40–60 |
| RTX 3060 12 GB | 45–60 |
| RTX 4060 8 GB | 60+ |
| RTX 4070 12 GB | 80+ |
| RTX 4090 24 GB | 120+ |

Bu tablo yalnızca hedefleri gösterir. Diğer test matrisi RTX 3060 8 GB, Turing, Ampere, Ada, Blackwell, RDNA 2/3/4, Intel Arc, Zen 2/3/4/5, Intel Core ve 16/32/64 GB sistemleri kapsar. Fiziksel test olmadan destek veya hız iddiası verme.

## Kaynak haritası ve mühendislik işleri

| Sorumluluk | Kod ve inceleme |
| --- | --- |
| Giriş ve yükleme | `apps/larp`, `crates/larp-loader`, `larp-recomp`, `larp-game`. Doğrudan x86-64 yürütme, PE bağlama, ayar sözleşmeleri ve hata geri dönüşleri. |
| HLE | `crates/larp-hle`. API yönlendirme, TLS, I/O, DirectStorage, açma, girdi, ses, exception ve kilit sırası. |
| GPU | `crates/larp-gpu`. Komut listesi ve allocator ömrü, fence, geçiş ve alias bariyerleri, descriptor, PSO, asenkron yürütme, upload/readback, RT, draw/dispatch state ve GPU kuyrukları. |
| Shader ve depolama | `crates/larp-shader`, `larp-pipeline`, GPU shader ve PSO önbellekleri. GFX10 → IR → DXIL, anahtarlar, doğrulama, tekrar kullanım ve paralel çeviri. |
| Yapılandırma | `launcher/apps/larp-launcher`, `launcher/crates/larp-settings`, `lmb.toml`, Cargo profilleri ve paketleme. Mevcut dosya adlarını ve kayıt yollarını uyumluluk için koru. |

1. **Kararlılık.** Panic, beklenmeyen durum geçişi, taşma, bounds, hizalama, null, unsafe, use-after-free, yarış, deadlock, event/handle sızıntısı, ayırma ve PSO hatalarını denetle. REMOVED/HUNG/RESET durumunda DRED breadcrumbs, page fault, son komutlar, kaynak ömrü ve son başarılı kareyi ilişkilendir. Üretilebilen her hataya test ekle. Aynı cihaz kaybında sonsuz tekrar yapma.
2. **Performans.** Önce darboğazı ölç. Bariyer birleştirme, batching, descriptor kopyaları, redundant state, güvenli allocator/list tekrar kullanımı, PCIe aktarımı, async compute, occupancy, RT ve GPU beklemelerini tek tek değerlendir. Windows NVIDIA yolunu koru. AMD ve Wine istisnalarını platforma sınırla.
3. **Shader.** DCE, sabit katlama ve yayılımı, CSE, dallar, döngüler, dalga işlemleri, komut sıralama, register pressure/spill, deduplikasyon ve kalıcı cache için ayrı deneyler yap. Derleyici süresi ile GPU yürütme maliyetini ayır. Hassasiyeti koru. Unfused v_mac/v_mad için Mul + Add kullan. Wave32 ve wave64 doğrulaması yap. Yeni shader modüllerini kaynak listesine ekle. Yerel Windows PSO anahtarlarında adaptör, sürücü ve PIX ayrımını koru.
4. **Bellek.** WDDM bütçesi, residency, transient aliasing, upload/staging havuzları, duplicate resource, parçalanma, cache eviction, RAM/commit, pagefile ve derleme eşzamanlılığını ölç. Özellikle 6–8 GB VRAM ve 16 GB RAM üzerinde gereksiz kopyaları ve geçici tahsisleri kaldır. GPU tamamlanmadan geri dönüşüm yapma.
5. **CPU ve uyarlama.** Fiziksel/mantıksal çekirdekler, SIMD ve OS desteği, GPU üreticisi/mimarisi, sürücü, bellek baskısı, cache durumu ve ölçülmüş darboğazlarla karar ver. Varsayılan güvenli yol ve kullanıcı override’ları öncelikli. CPU locality, false sharing, atomikler, mutex, migration, worker sayısı, SIMD, Thin/Fat LTO, codegen units ve gerekirse PGO ölç. Etkin seçenekleri ve kapatma yolunu göster. Donanım modeline göre grafik değişikliği yapma.

## Doğrulama kapıları

- Her önemli değişiklikten önce üst sürüm ve mevcut HEAD ile baseline al. Sonra derle, regresyon testlerini çalıştır, aynı sahne/kamera ile tekrar ölç ve görsel karşılaştırma yap. Başarılı adımları ayrı ayrı commit ve push et. Regresyonu geri al. Ölçümü eksik çalışmayı deneysel işaretle.
- Aynı sürücü, donanım, kayıt kopyası, profil, çözünürlük, upscaler, sahne ve kamera kullan. Native ve DLSS Quality × sıcak ve soğuk önbellek için mümkünse üçer koşu. Kullanıcı önbelleğini silme. Mevcut pipeline’ları kimlik ve uyumluluk denetimleriyle kopya üzerinden kullan. Frame Generation kapalı olsun. Üretilen kareleri ayrı raporla.
- Kare bazında ortalama, 1%/0.1% low, P95/P99, CPU/GPU, render thread, submission ve queue beklemeleri, çekirdek yükü, VRAM kullanımı/bütçesi, RAM, commit, page fault, PCIe, disk I/O, shader süresi, PSO/cache hit, stutter ve input latency kaydet. Yüzdesel farkı eşleştirilmiş örneklerden hesapla. Özet loglardan tek kare yüzdelikleri türetme.
- Uygunsa PIX, Nsight, Tracy, PresentMon, ETW/WPA veya GPUView kullan. Debug Layer, GPU validation ve DRED maliyetini FPS koşularından ayır. Statik analiz, sentetik test, gerçek oyun ve donanım doğrulamasını ayrı raporla.
- Şehir, kalabalık, araç, görev geçişleri, gece, yağmur, su ve iç mekânda karşılaştır. Eksik gölge, ışık, doku, pop-in, flicker, geometri, RT, yansıma, animasyon, fizik ve ses sorunlarını incele. SSIM/PSNR yardımcı ölçütlerdir. HDR ve temporal farkları gözle de değerlendir.
- Oynanış aşamaları 15 dakika smoke, 1 saat normal, 4 saat stres, 8 saat uzun test. Bellek eğilimi, çökmeler, kayıt bütünlüğü ve kayıp kareleri raporla. Geçilmemiş kapıları açık tut. Gereken kullanıcı müdahalesini belirt.

## Yayın, lisans ve güvenlik

GitHub deposu [24FeiFei1/Larp-Purple](https://github.com/24FeiFei1/Larp-Purple) herkese açık kalır. Fork bağını ve geçmişi koru. Üst depoyla iki yönlü karşılaştır. Güvenli düzeltmeleri taşı. Küçük commit’ler, deney dalları, doğrulanmış main ve test kapsamına uygun ön sürüm kullan. Çalışan derlemeleri Releases üzerinden yayımla. Kaynak, çalıştırılabilir dosyalar, launcher, SHA-256, build metadata, sürüm notu, test donanımı, bilinen sorunlar, geri dönüş ve lisansı birlikte sun.

GPL-3.0-or-later, telif bildirimleri, özgün krediler ve bağımlılık lisanslarını koru. İzinli yerel girdileri kullan. Oyun dosyası, sızıntı, anahtar, DRM veya erişim kontrolü aşma aracı, yetkisiz DLL/SDK, kullanıcı kaydı, kişisel günlük ve token yayımlama. İkili dosyaları Git geçmişine ekleme. Kullanıcı onayı olmadan telemetri veya rapor gönderme.

CI için Rust format, Clippy, bağımlılık denetimi, birim/entegrasyon/regresyon, x64 ve CPU deney derlemesi, paketleme, özet ve metadata denetimleri ekle. GPU testlerini uygun cihazda ayrı çalıştır. Mevcut ve yeni hataları ayır. AGENTS.md içindeki hijyen, cache sınıfları, issue/PR araması ve test kurallarına uy.

## Sonraki aşama · ürün ve belgeler

Performans ve kararlılık çalışmaları sonrasında masaüstü uygulamasını yeniden tasarla. İşlevleri koru. Mat antrasit, düz yüzeyler, ince ayırıcılar, kompakt navigasyon, ölçülü tipografi, doğal boşluk, özgün monokrom SVG ikonlar ve yalnız seçili öğelerde mor vurgu kullan. Neon, mor gradient zemin, cam efekti, dekoratif altıgenler, dev başlık, slogan, gereksiz yuvarlak kart, emoji, sahte istatistik ve jenerik dashboard kullanma. Yeniden renklendirmeyle yetinme. Uygulamayı derle, çalıştır, ekran görüntülerini incele. Dahili benchmark, canlı kare süresi, VRAM/RAM, darboğaz, shader cache, güvenli sıfırlama ve yerel rapor araçlarını tamamla.

İngilizce README ve README.tr.md, kurulum, derleme, testler, karşılaştırma, mimari, gereksinimler, bilinen sorunlar, sorun giderme, yasal kullanım ve krediler. Gerçek GitHub göstergeleri kullan. CONTRIBUTING, SECURITY, CHANGELOG, ROADMAP, BUILDING, BENCHMARKS, COMPATIBILITY, CODE_OF_CONDUCT, issue/PR şablonlarını tamamla. Hata raporunda donanım, RAM, sürücü, OS, sürüm, profil, hata kodu, repro ve temizlenmiş log iste.

Aynı sade dille docs/assets altında logo, banner, architecture, shader-pipeline, memory-engine, adaptive-engine, stability-core, performance, hardware-support, roadmap ve social-preview SVG’leri ile 1280×640 PNG hazırla. Harici takip veya script kullanma. Gerçek ölçümlerden grafik üret. Taslakları tamamlanmış teknoloji olarak sunma. GitHub açıklaması, konular ve yetki varsa sosyal önizlemeyi güncelle.
