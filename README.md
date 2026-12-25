# VetAsistan
Türkçe veteriner bilimsel literatür araştırma aracı. iOS üzerinde native UIKit kontrolleriyle çalışır, Safari kısayolu değildir. Day ortak kaynak koduyla hazırlanmıştır.
## Kullanım
Kedi/köpek türünü seçin, klinik araştırma konusu veya İngilizce anahtar kelime girin. Europe PMC'den PubMed kayıtları ve özetleri gelir. PMID bağlantıları gerçek veri yanıtından oluşturulur. Yapay zekâ özeti isteğe bağlıdır; faturalandırması kapalı Google AI Studio Free Tier anahtarına ve açık onaya ihtiyaç duyar.
## Gizlilik
Hasta/sahip verisi girmeyin. Uygulama takip/analitik, reklam veya kişisel kayıt tutmaz. Arama terimleri Europe PMC'ye gider. İsteğe bağlı özet talebi soru ve yayın özetlerini Google'a gönderir. API anahtarı oturum belleğinde kalır ve sunucunun kimlik doğrulamasında kullanılır; kaynak kodda veya günlüklerde bulunmaz.
## Geliştirme
Rust ve Day CLI ile: cargo test, day lint, day build -t ios-uikit (macOS/Xcode ya da GitHub Actions). Cihaz üzerinde çalışması App Fair ve Apple incelemelerinin sonucuna bağlıdır.
## Lisans
GPL-2.0-or-later (LICENSE.txt). Day ve bağımlılıklar kendi lisansları altındadır.
