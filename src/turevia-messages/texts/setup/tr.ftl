# Sunucuyu kuran kişinin gördüğü cümleler.
# The sentences the person who installs the server sees.

failed = Uygulama açılamadı. Düzeltilecek ayarlar:
missing = { $name }: değer verilmemiş.
wrong = { $name }: “{ $found }” geçerli değil, { $expected } olmalı. Yeri: { $place }
wrong_secret = { $name }: gizli değer geçerli değil, { $expected } olmalı. Yeri: { $place }
secret_on_command_line = { $name }: gizli değer komut satırında verilmez, çünkü bilgisayarın öteki kullanıcıları görebilir. Ortamda veya dosyada verin.
unreadable = { $place } okunamadı: { $reason }
broken_file = { $place }, { $line }. satır okunamadı: { $reason }
unknown = { $name } adında bir ayar yok, yok sayıldı. Yeri: { $place }
command_line = komut satırı
environment = { $name } ortam değişkeni
file = { $name } dosyası
service = gizli bilgi hizmeti
expect_text = yazı
expect_range = { $least } ile { $most } arasında tam sayı
expect_yes_no = true veya false
expect_duration = 30s, 5m veya 2h gibi bir süre
expect_choice = şunlardan biri: { $choices }
sample_heading = Örnek ayar dosyası. Değiştirmek istediğiniz satırın başındaki işareti kaldırın.
sample_expected = Değeri: { $expected }.
sample_required = Zorunlu.
sample_secret = Gizli. Dosyaya yazmak yerine { $name } ortam değişkeniyle verin veya { $file } satırına değeri taşıyan dosyanın yerini yazın.
schema_old = Veritabanının sürümü { $found }, uygulama { $wanted } bekliyor. Uygulamayı durdurun ve tabloları güncelleyen komutu çalıştırın.
schema_new = Veritabanının sürümü { $found }, uygulama yalnız { $wanted } sürümünü tanıyor. Uygulamanın yeni sürümünü kurun.
schema_busy = Bu veritabanında başka bir güncelleme sürüyor. Hiçbir şey değiştirilmedi; öteki bitince yeniden deneyin.
schema_failed = Veritabanında { $version } sürümüne geçilemedi ve yapılanlar geri alındı: { $reason }
