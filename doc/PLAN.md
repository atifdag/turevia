# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## Iced 0.15

Iced 0.15 yayımlanınca başlar; 0.15 henüz geliştirme sürümüdür.

- [ ] `iced`, `iced_test` ve `resvg` birlikte yükseltilir. Iced 0.14, SVG çizimi için `rustybuzz` paketini getirir; paketin bakımı bitmiştir ([RUSTSEC-2026-0206](https://rustsec.org/advisories/RUSTSEC-2026-0206.html)). Bilinen bir güvenlik açığı yoktur. `resvg` 0.48'den başlayarak yerine bakımı süren `harfrust` paketini kullanır.
- [ ] Yükseltmeden sonra `cargo tree -i rustybuzz` ve `cargo tree -i ttf-parser` ile iki paketin kalıp kalmadığına bakılır. `ttf-parser` paketinin de bakımı bitmiştir ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)); Iced 0.15'in onu bırakıp bırakmadığı bilinmiyor.
