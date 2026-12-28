# Ekranlar her platforma ayrı yazılır

| Yol | Kazancı | Bedeli |
| --- | --- | --- |
| Her platforma kendi ekranı, ortak kurallar | Ekran bulunduğu sistemin alışkanlıklarına uyar. Bir ekran kütüphanesi değişirse yalnız o paket yeniden yazılır. | Her ekran parçası üç kez yazılır. Android ekranı Kotlin ile yazılır ve crates.io'dan kurulamaz. |
| Dioxus ile tek ekran kodu | Ekran bir kez, yalnız Rust ile yazılır. | Bütün platformlar tek kütüphaneye bağlanır. |
| İlk sürümde yalnız web ve Windows | Her şey Rust ile yazılır ve crates.io'dan kurulur. | Telefon vaadi ilk sürümde karşılanmaz. |

Birinci yol seçildi. İlk sürümde dört ekran parçası bulunduğu için ayrı yazmanın yükü küçüktür; asıl emek isteyen kurallar ve form davranışı ortaktır.
