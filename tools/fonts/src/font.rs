//! Yazı tipi dosyasının içinde yapılan işler: harfleri ayıklamak, çizimi çevirmek, rakamları
//! eşitlemek, adını ve ölçülerini yazmak.
//! The work done inside a font file: picking the letters, converting the drawings, leveling the
//! digits, writing its name and sizes.

use std::collections::BTreeMap;

use fontoxide::cu2qu::pens::Cu2QuPen;
use fontoxide::pens::Pen;
use fontoxide::subset::{Item, Options, Subsetter};
use fontoxide::ttlib::ot::types::LookupSubTable;
use fontoxide::ttlib::pens::TtGlyphPen;
use fontoxide::ttlib::scale_upem::scale_upem;
use fontoxide::ttlib::tables::cmap::{CharMap, DEFAULT_CMAP_PREFERENCES};
use fontoxide::ttlib::tables::glyf::{ComponentPlacement, FLAG_OVERLAP_SIMPLE, Number, translate};
use fontoxide::ttlib::tables::maxp::MaxpV1;
use fontoxide::ttlib::tables::{
    Cmap, Fvar, Glyf, Gsub, Head, Hhea, Hmtx, Loca, Maxp, Name, Os2, Post,
};
use fontoxide::ttlib::{Font, GlyphSet, ReadOptions, Tag};
use fontoxide::varlib::instancer::{AxisTriple, InstancerOptions, instantiate_variable_font};

use crate::letters::{DIGITS, missing};
use crate::source::Family;
use crate::{Result, Style};

const VERSION: &str = "1.000";
/// Dosyaya yazılan sabit saat; üretildiği an dosyayı değiştirmez.
/// The fixed time written into the file; the moment of building does not change the file.
const CLOCK: u64 = 3_800_000_000;
const EM: u16 = 2000;
/// Bütün ailelerde aynıdır; tema değişince satırlar kaymaz.
/// It is the same in all families; lines do not shift when the theme changes.
const ASCENT: i16 = 1920;
const DESCENT: i16 = 600;

/// Karakterler ve çizimlerinin sırası.
/// The characters and the order of their drawings.
pub fn characters(font: &mut Font) -> Result<CharMap> {
    Ok(font
        .get_best_cmap(&DEFAULT_CMAP_PREFERENCES)?
        .unwrap_or_default())
}

/// Bir yazım kuralının harf değişim tabloları.
/// The letter replacement tables of a writing rule.
fn rule_tables(rules: &Gsub, tag: [u8; 4]) -> impl Iterator<Item = &LookupSubTable> {
    let features = rules
        .feature_list
        .iter()
        .flat_map(|list| &list.feature_record);
    let named = features.filter(move |record| record.feature_tag == tag);
    let indexes = named
        .filter_map(|record| record.feature.as_ref())
        .flat_map(|feature| &feature.lookup_list_index);
    indexes
        .filter_map(|&index| {
            rules
                .lookup_list
                .as_ref()?
                .lookup
                .get(usize::from(index))?
                .as_ref()
        })
        .flat_map(|lookup| lookup.sub_table.iter().flatten())
        .map(|table| &**table)
}

/// Bir yazım kuralının bire bir harf değişimleri.
/// The one-to-one letter replacements of a writing rule.
fn substitutions(font: &mut Font, tag: [u8; 4]) -> Result<BTreeMap<u32, u32>> {
    let mut found = BTreeMap::new();
    if let Some(rules) = font.get::<Gsub>()? {
        for table in rule_tables(rules, tag) {
            if let LookupSubTable::SingleSubst(single) = table {
                found.extend(&single.mapping);
            }
        }
    }
    Ok(found)
}

/// Okuma boyu seçilebilen kaynakta kullanılan boy, punto.
/// The size used in a source whose reading size can be chosen, in points.
const TEXT_SIZE: f64 = 12.0;

/// Kaynağın istenen kalınlıktaki, yalnız verilen karakterleri taşıyan hâli.
/// The source at the wanted weight, with only the given characters.
pub fn load(data: Vec<u8>, weight: u16, codes: &[u32], rules: &[&str]) -> Result<Font> {
    let mut font = Font::read(data, ReadOptions::default())?;
    if let Some(variations) = font.get::<Fvar>()? {
        let mut place: BTreeMap<_, _> = variations
            .axes
            .iter()
            .map(|axis| {
                (
                    axis.tag().to_string(),
                    Some(AxisTriple::pin(axis.default_value)),
                )
            })
            .collect();
        // Harfler arayüz yazısının boyuna göre çizilir; büyük yazıya göre çizilenin ince çizgileri
        // küçükken tırtıklı görünür.
        // The letters are drawn for the size of interface text; the thin lines of those drawn for
        // large text look jagged when small.
        if let Some(size) = place.get_mut("opsz") {
            *size = Some(AxisTriple::pin(TEXT_SIZE));
        }
        place.insert("wght".to_owned(), Some(AxisTriple::pin(f64::from(weight))));
        instantiate_variable_font(&mut font, &place, &InstancerOptions::default())?;
    }

    let tabular = substitutions(&mut font, *b"tnum")?;
    for table in &mut font.require::<Cmap>()?.tables {
        for code in DIGITS.concat().chars().map(u32::from) {
            if let Some(&digit) = table.cmap.get(&code).and_then(|digit| tabular.get(digit)) {
                table.cmap_mut().insert(code, digit);
            }
        }
    }

    let mut options = Options {
        glyph_names: true,
        notdef_outline: true,
        hinting: false,
        layout_features: rules
            .iter()
            .map(|&rule| Item::Str(rule.to_owned()))
            .collect(),
        ..Options::default()
    };
    let unused = ["STAT", "MVAR", "HVAR", "avar", "DSIG", "meta"];
    options
        .drop_tables
        .extend(unused.map(|table| Item::Str(table.to_owned())));
    let mut subsetter = Subsetter::new(options);
    subsetter.populate(&[], &[], codes, "");
    subsetter.subset(&mut font)?;
    if font.contains(Tag::new(b"CFF ")) {
        to_truetype(&mut font)?;
    }
    scale_upem(&mut font, EM)?;
    Ok(font)
}

/// Üçüncü dereceden eğrili çizimleri TTF'in eğrilerine çevirir.
/// Turns drawings with cubic curves into the curves of TTF.
fn to_truetype(font: &mut Font) -> Result {
    let order = font.glyph_order()?;
    let tolerance = f64::from(font.require::<Head>()?.units_per_em) / 2000.0;
    let mut table = Glyf::default();
    let drawings = GlyphSet::new(font)?;
    for (id, name) in (0..).zip(order.names()) {
        let mut pen = TtGlyphPen::new(None);
        drawings.draw(name, &mut Cu2QuPen::new(&mut pen, tolerance, true))?;
        table.glyphs.insert(id, pen.glyph(&order)?);
    }
    drop(drawings);
    let metrics = font.require::<Hmtx>()?;
    for id in 0..u32::try_from(order.len())? {
        table.recalc_glyph_bounds(id, &order)?;
        let (width, _) = metrics.get(id).ok_or("genişliği olmayan harf")?;
        metrics.set(id, (width, i16::try_from(table.glyphs[&id].x_min)?));
    }
    font.remove(Tag::new(b"CFF "));
    font.insert(Box::new(Loca::default()));
    font.insert(Box::new(table));

    let sizes = font.require::<Maxp>()?;
    sizes.table_version = 0x0001_0000;
    sizes.v1 = MaxpV1 {
        max_zones: 1,
        ..MaxpV1::default()
    };
    let names = font.require::<Post>()?;
    names.format_type = 2.0;
    names.extra_names = Some(Vec::new());
    names.mapping = Some(BTreeMap::new());
    font.sfnt_version = Tag::new(&[0, 1, 0, 0]);
    Ok(())
}

/// ₺ işaretini rakamların genişliğinde ve yüksekliğinde çizer.
/// Draws the ₺ sign with the width and height of the digits.
pub fn add_lira(font: &mut Font, style: Style) -> Result {
    let zero = *characters(font)?.get(&u32::from('0')).ok_or("0 yok")?;
    let (advance, _) = font.require::<Hmtx>()?.get(zero).ok_or("0 yok")?;
    let width = f64::from(advance);
    let height = i32::try_from(font.require::<Glyf>()?.glyphs[&zero].y_max)?.into();
    let (stem, bar) = match style {
        Style::Regular => (0.15, 0.093),
        Style::SemiBold => (0.25, 0.145),
    };
    let (stem, bar) = (stem * width, bar * height);
    let (left, right) = (0.27 * width, 0.95 * width);
    let arm = 0.45 * height;

    let mut pen = TtGlyphPen::new(None);
    // Dik gövde ve sağa, yukarı kıvrılan alt kol.
    // The upright stem and the lower arm that curves right and up.
    pen.move_to((left, height))?;
    pen.line_to((left + stem, height))?;
    pen.line_to((left + stem, bar))?;
    pen.q_curve_to(&[(right - stem, bar)], Some((right - stem, arm)))?;
    pen.line_to((right, arm))?;
    pen.q_curve_to(&[(right, 0.0)], Some((left + stem, 0.0)))?;
    pen.line_to((left, 0.0))?;
    pen.close_path()?;
    for y in [0.36 * height, 0.36 * height + 1.85 * bar] {
        pen.move_to((0.04 * width, y + bar))?;
        pen.line_to((0.72 * width, y + bar + 0.21 * height))?;
        pen.line_to((0.72 * width, y + 0.21 * height))?;
        pen.line_to((0.04 * width, y))?;
        pen.close_path()?;
    }

    let mut names = font.glyph_order()?.names().to_vec();
    let id = u32::try_from(names.len())?;
    names.push("uni20BA".to_owned());
    font.set_glyph_order(names);
    let order = font.glyph_order()?;
    let mut sign = pen.glyph(&order)?;
    // Parçalar üst üste biner.
    // The parts overlap.
    sign.flags[0] |= FLAG_OVERLAP_SIMPLE;
    let drawings = font.require::<Glyf>()?;
    drawings.glyphs.insert(id, sign);
    drawings.recalc_glyph_bounds(id, &order)?;
    let side = i16::try_from(drawings.glyphs[&id].x_min)?;
    font.require::<Hmtx>()?.set(id, (advance, side));
    for table in &mut font.require::<Cmap>()?.tables {
        if table.is_unicode() {
            table.cmap_mut().insert(u32::from('₺'), id);
        }
    }
    Ok(())
}

/// Genişliği farklı rakamları en genişinin genişliğinde ortalar.
/// Centers digits of different width in the width of the widest.
pub fn level_digits(font: &mut Font) -> Result {
    let letters = characters(font)?;
    let order = font.glyph_order()?;
    let mut metrics = font.require::<Hmtx>()?.clone();
    let drawings = font.require::<Glyf>()?;
    for digits in DIGITS {
        let digits: Vec<(u32, u16)> = digits
            .chars()
            .filter_map(|digit| letters.get(&u32::from(digit)).copied())
            .filter_map(|id| Some((id, metrics.get(id)?.0)))
            .collect();
        let widest = digits.iter().map(|(_, width)| *width).max().unwrap_or(0);
        for (id, width) in digits {
            let shift = (widest - width) / 2;
            let glyph = drawings.glyphs.get_mut(&id).ok_or("çizimi olmayan rakam")?;
            glyph.data = None;
            if glyph.is_composite() {
                for component in &mut glyph.components {
                    if let ComponentPlacement::Offset { x, .. } = &mut component.placement {
                        *x = moved(*x, shift);
                    }
                }
            } else {
                translate(&mut glyph.coordinates, (f64::from(shift), 0.0));
            }
            drawings.recalc_glyph_bounds(id, &order)?;
            metrics.set(id, (widest, i16::try_from(drawings.glyphs[&id].x_min)?));
        }
    }
    font.insert(Box::new(metrics));
    Ok(())
}

fn moved(place: Number, shift: u16) -> Number {
    match place {
        Number::Int(place) => Number::Int(place + i64::from(shift)),
        Number::Float(place) => Number::Float(place + f64::from(shift)),
    }
}

/// Aile adını, kalınlığı, lisansı ve satır yüksekliğini yazar.
/// Writes the family name, the weight, the license and the line height.
pub fn describe(font: &mut Font, family: &Family, style: Style, notice: &str) -> Result {
    let (name, weight) = (family.name, style.name());
    let plain = match style {
        Style::Regular => name.to_owned(),
        Style::SemiBold => format!("{name} {weight}"),
    };
    let texts = [
        (0, notice.to_owned()),
        (1, plain),
        (2, "Regular".to_owned()),
        (3, format!("{name}-{weight};{VERSION}")),
        (4, format!("{name} {weight}")),
        (5, format!("Version {VERSION}")),
        (6, format!("{}-{weight}", family.file_name())),
        (
            10,
            "Modified by the Turevia project; this is not the original version of the source fonts."
                .to_owned(),
        ),
        (13, format!("{}. The full text comes with the font.", family.license)),
        (16, name.to_owned()),
        (17, weight.to_owned()),
    ];
    let names = font.require::<Name>()?;
    names.names.clear();
    for (number, text) in texts {
        names.set_name(text, number, 3, 1, 0x409);
    }

    let drawings = font.require::<Glyf>()?.glyphs.values();
    let (top, bottom) = drawings.filter(|glyph| glyph.number_of_contours != 0).fold(
        (i64::from(ASCENT), i64::from(DESCENT)),
        |(top, bottom), glyph| (top.max(glyph.y_max), bottom.max(-glyph.y_min)),
    );

    let system = font.require::<Os2>()?;
    system.version = system.version.max(4);
    system.us_weight_class = style.weight();
    system.fs_type = 0;
    system.fs_selection = 0x40 | 1 << 7;
    system.s_typo_ascender = ASCENT;
    system.s_typo_descender = -DESCENT;
    system.s_typo_line_gap = 0;
    system.us_win_ascent = u16::try_from(top)?;
    system.us_win_descent = u16::try_from(bottom)?;
    let lines = font.require::<Hhea>()?;
    lines.ascent = ASCENT;
    lines.descent = -DESCENT;
    lines.line_gap = 0;
    let head = font.require::<Head>()?;
    head.mac_style = 0;
    head.created = CLOCK;
    head.modified = CLOCK;
    font.recalc_timestamp = false;
    Ok(())
}

/// Dosyanın yazılmasına engel olan eksikler.
/// What is missing and keeps the file from being written.
pub fn problems(font: &mut Font) -> Result<Vec<String>> {
    let letters = characters(font)?;
    let mut problems = missing(|letter| letters.contains_key(&u32::from(letter)));
    let metrics = font.require::<Hmtx>()?;
    for digits in DIGITS {
        let mut widths = digits
            .chars()
            .filter_map(|digit| metrics.get(*letters.get(&u32::from(digit))?))
            .map(|(width, _)| width);
        let first = widths.next();
        if widths.any(|width| Some(width) != first) {
            problems.push(format!("rakamların genişliği farklı: {digits}"));
        }
    }
    let rules = font.require::<Gsub>()?;
    for form in ["init", "medi", "fina"] {
        let tag = form.as_bytes().try_into()?;
        if rule_tables(rules, tag).next().is_none() {
            problems.push(format!("Arapça harflerin {form} biçimi yok"));
        }
    }
    Ok(problems)
}
