# Ekranlar her platforma ayrı yazılır

| Yol | Kazancı | Bedeli |
| --- | --- | --- |
| Her platforma kendi ekranı, ortak kurallar ve davranış | Ekran bulunduğu sistemin alışkanlıklarına uyar. Bir ekran kütüphanesi değişirse yalnız o paket yeniden yazılır. | Her parça dört kez çizilir: web, masaüstü, Android ve iPhone. Telefon ekranları Kotlin ve Swift ile yazılır ve crates.io'dan kurulamaz. |
| Dioxus ile tek ekran kodu | Ekran bir kez, yalnız Rust ile yazılır. | Bütün platformlar tek kütüphaneye bağlanır. |
| Yalnız web ve masaüstü | Her şey Rust ile yazılır ve crates.io'dan kurulur. | Telefon kapsam dışında kalır. |

Birinci yol seçildi. Bedeli büyüktür; bunu azaltmak için ekranda karar verilmez. Seçme, sıralama, taşıma, takvim ve grafik hesabı ortak paketlerdedir ve bir kez sınanır. Windows, macOS ve Linux aynı masaüstü kodunu, sunucu ve tarayıcı aynı web kodunu kullanır.
