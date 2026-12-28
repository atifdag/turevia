# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş listeden silinir; yapılanın kaydı Git geçmişinde ve [CHANGELOG](../CHANGELOG.md) dosyasındadır. Geçerli kurallar [geliştirme belgelerindedir](devbook/README.md).

## 0.1.0

- [ ] **Temel:** Çalışma alanı, lisanslar, README, denetim betiği ve GitHub Actions. En riskli iki konu burada küçük birer denemeyle sınanır: Iced metin kutusunun ekran okuyucuya bağlanması ve uygulamanın Rust paketinin Android'den çağrılması. Deneme kodu depoya girmez. Görevleri: [Temel ve kurallar](plans/foundation-and-rules.md), 1–2 ve 9.
- [ ] **Kurallar:** Doğrulama ve hazır cümleler. Görevleri: [Temel ve kurallar](plans/foundation-and-rules.md), 3–9.
- [ ] **Form ve görünüm:** Form davranışı, renkler ve ölçüler.
- [ ] **Web:** Ekran parçaları ve örnek form.
- [ ] **Windows:** Ekran parçaları, ekran okuyucu bağı ve örnek form.
- [ ] **Android:** Köprü, ekran parçaları ve örnek form.
- [ ] **Yayın hazırlığı:** Üç dilde kitap, sürüm notları ve yayın provası.

Her adım çalışan ve denetimlerden geçen bir sonuçla biter. crates.io'da yayın ayrı bir onayla ve proje sahibinin hesabıyla yapılır. Yayından önce paket adlarının boş olduğu yeniden kontrol edilir.

Her aşamanın ayrıntılı görev planı `doc/plans/` klasöründedir. Sonraki aşamanın planı, önceki aşama bitince yazılır. Biten plan dosyası silinir.

## Geliştirirken verilecek kararlar

- Kütüphanelerin sürümleri ve en düşük Rust sürümü. En düşük sürümü bağımlılıkların istediği en yüksek sürüm belirler.
- Renklerin kendisi. Karşıtlık sınırına uyulur.
- Dosyaların paket içindeki dağılımı ve genel olmayan adlar.
- Test araçlarının seçimi.
