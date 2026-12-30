//! Formun kullanıcının gördüğü davranışı.
//! The behaviour of the form as the user sees it.

use turevia_form::{Field, FileState, Form, Slider, Submit, Value, Values};
use turevia_locale::{Currency, Date, Locale, Time};
use turevia_validation::{
    Code, CountRule, DateRule, DateTimeRule, FileRule, Input, MoneyRule, NumberRule, TextRule,
    TimeRule,
};

const TR: Locale = Locale::TURKISH;
const EN: Locale = Locale::ENGLISH;

fn code(form: &Form, name: &str) -> Option<Code> {
    form.error(name).map(|error| error.code)
}

fn values(form: &mut Form) -> Values {
    match form.submit() {
        Submit::Ready(values) => values,
        other => panic!("form gönderilemedi: {other:?}"),
    }
}

/// Neyi: hatanın kutudan çıkınca çıkması, düzeltilince gitmesi. Niçin: daha yazarken çıkan hata
/// kullanıcıyı boşuna uyarır. Nasıl: yarım e-posta yazılır, kutudan çıkılır, sonra tamamlanır.
/// What: an error appears on leaving the box and goes away once it is corrected. Why: an error
/// shown while still typing warns the user for nothing. How: half an email address is written, the
/// box is left, then the address is completed.
#[test]
fn an_error_appears_on_leaving_and_goes_away_while_typing() {
    let mut form = Form::new(TR, [Field::email("email").required()]);
    form.write("email", "ada@");
    assert_eq!(code(&form, "email"), None);
    form.leave("email");
    assert_eq!(code(&form, "email"), Some(Code::InvalidEmail));
    form.write("email", "ada@example.com");
    assert_eq!(code(&form, "email"), None);
}

/// Neyi: gönderirken bütün alanların denetlenmesi ve sonuç gelene kadar formun kilitlenmesi. Niçin:
/// ikinci basış aynı kaydı iki kez gönderir. Nasıl: eksik form, dolu form ve gönderilirken
/// değiştirilen form denenir; sonra sonuç bildirilir.
/// What: submitting checks every field and locks the form until the result comes. Why: a second
/// press would send the same record twice. How: an incomplete form, a filled one and one changed
/// while being sent are tried; then the result is given.
#[test]
fn submitting_checks_every_field_and_locks_the_form() {
    let mut form = Form::new(
        TR,
        [
            Field::text("name").required(),
            Field::checkbox("terms").required(),
        ],
    );
    assert_eq!(form.submit(), Submit::Wrong("name"));
    assert_eq!(code(&form, "terms"), Some(Code::Required));
    form.write("name", " Ada ");
    form.tick("terms", true);
    let read = values(&mut form);
    assert_eq!(read.text("name"), Some("Ada"));
    assert!(read.flag("terms"));

    assert_eq!(form.submit(), Submit::Busy);
    form.write("name", "Can");
    form.tick("terms", false);
    assert_eq!((form.text("name"), form.is_on("terms")), (" Ada ", true));

    form.finish(false);
    assert!(form.is_changed() && !form.is_sending());
    assert!(matches!(form.submit(), Submit::Ready(_)));
    form.finish(true);
    assert!(!form.is_changed());
    form.write("name", "Can");
    assert!(form.is_changed());
}

/// Neyi: sunucudan gelen hatanın alan değişene kadar durması. Niçin: kutudan çıkmak hatayı silseydi
/// kullanıcı aynı değeri yeniden gönderirdi. Nasıl: ilk adımdaki alan reddedilir, kutudan çıkılır,
/// sonra yazısı değiştirilir.
/// What: an error from the server stays until the field changes. Why: if leaving the box cleared
/// it, the user would send the same value again. How: a field of the first step is rejected, the
/// box is left, then its text is changed.
#[test]
fn an_error_from_the_server_stays_until_the_field_changes() {
    let mut form =
        Form::new(TR, [Field::text("name"), Field::text("city")]).steps([["name"], ["city"]]);
    form.write("name", "ada");
    assert_eq!(form.next_step(), Ok(()));
    let _ = values(&mut form);
    form.finish(false);
    form.reject("name", Code::Custom("name_taken"));
    assert_eq!(form.step(), 0);
    form.leave("name");
    assert_eq!(code(&form, "name"), Some(Code::Custom("name_taken")));
    assert_eq!(form.submit(), Submit::Wrong("name"));
    form.write("name", "ada2");
    assert_eq!(code(&form, "name"), None);
}

/// Neyi: dil değişince okunabilen sayının ve günün yeni yazıma geçmesi, okunamayanın hatasıyla
/// kalması. Niçin: “1.5” iki dilde başka sayıdır; kendiliğinden çevrilirse kullanıcının yazmadığı
/// değer kaydedilir. Nasıl: Türkçede üç alan doldurulur ve İngilizceye geçilir.
/// What: a new language rewrites the numbers and days that can be read and keeps the others with
/// their errors. Why: “1.5” is a different number in the two languages; turning it by itself would
/// save a value the user never wrote. How: three fields are filled in Turkish and the language is
/// changed to English.
#[test]
fn a_new_language_rewrites_what_can_be_read_and_keeps_the_other_errors() {
    let mut form = Form::new(
        TR,
        [
            Field::number("weight", NumberRule::new(2)),
            Field::number("height", NumberRule::new(2)),
            Field::date("day", DateRule::new()),
        ],
    );
    form.write("weight", "1234,5");
    form.write("height", "1.5");
    form.write("day", "5.1.2026");
    for name in ["weight", "height", "day"] {
        form.leave(name);
    }
    assert_eq!(code(&form, "height"), Some(Code::InvalidNumber));
    form.change_locale(EN);
    assert_eq!(form.text("weight"), "1,234.50");
    assert_eq!(form.text("day"), "01/05/2026");
    form.enter("height");
    form.leave("height");
    assert_eq!(form.text("height"), "1.5");
    assert_eq!(code(&form, "height"), Some(Code::InvalidNumber));
    assert_eq!(form.value("height"), None);
    form.write("height", "1.55");
    assert_eq!(form.value("height"), Some(Value::Number(155)));
}

/// Neyi: ilerlerken yalnız o adımın alanlarının denetlenmesi. Niçin: kullanıcı görmediği alan
/// yüzünden durdurulmaz. Nasıl: ilk adım boşken ve doluyken ilerlenir, geri dönülür ve gönderince
/// hatalı adıma gidildiğine bakılır.
/// What: moving on checks only the fields of that step. Why: the user is not stopped by a field not
/// seen yet. How: the first step is left while empty and while filled, then opened again, and
/// submitting must point to the wrong field.
#[test]
fn a_step_checks_only_its_own_fields() {
    let mut form = Form::new(
        TR,
        [
            Field::text("name").required(),
            Field::phone("phone").required(),
        ],
    )
    .steps([vec!["name"], vec!["phone"], vec![]]);
    assert_eq!(form.next_step(), Err("name"));
    assert_eq!(code(&form, "phone"), None);
    form.write("name", "Ada");
    assert_eq!(form.next_step(), Ok(()));
    form.back();
    assert_eq!((form.step(), form.text("name")), (0, "Ada"));
    form.write("name", "");
    assert_eq!(form.submit(), Submit::Wrong("name"));
}

/// Neyi: uygulamanın kendi kurallarının tek alana ve alanlar arasına bakması. Niçin: iki parolanın
/// aynı olması gibi kurallar hazır gelmez. Nasıl: parolalar baştaki boşlukla ayrılır; boşluğun
/// silinmediği de böyle görülür.
/// What: the rules of the application look at one field or at several. Why: a rule such as two
/// equal passwords does not come ready. How: the passwords differ by a leading space, which also
/// shows that the space is kept.
#[test]
fn rules_can_look_at_one_field_or_several() {
    let password = || TextRule::new().min(8);
    let mut form = Form::new(
        TR,
        [
            Field::password("password", password()).required(),
            Field::password("again", password()).required(),
            Field::number("even", NumberRule::new(0)).check(|value| match value {
                Value::Number(number) if number % 2 != 0 => Some(Code::Custom("odd")),
                _ => None,
            }),
        ],
    )
    .check("again", |values| {
        let same = values.text("password") == values.text("again");
        (!same).then_some(Code::Custom("not_same"))
    });
    form.write("password", " gizli söz");
    form.write("again", "gizli söz");
    form.write("even", "3");
    assert_eq!(form.submit(), Submit::Wrong("again"));
    assert_eq!(code(&form, "again"), Some(Code::Custom("not_same")));
    assert_eq!(code(&form, "even"), Some(Code::Custom("odd")));
    form.write("again", " gizli söz");
    form.write("even", "4");
    assert_eq!(values(&mut form).text("password"), Some(" gizli söz"));
}

/// Neyi: seçimlerin sayılması ve kaydırıcının sınırında durması. Niçin: eksik seçim veya sınır dışı
/// değer uygulamaya ulaşmamalıdır. Nasıl: iki gün istenirken biri seçilir, kaydırıcıya sınırın
/// üstünde değer verilir.
/// What: choices are counted and the slider stops at its end. Why: a missing choice or a value
/// outside the limits must not reach the application. How: one day is chosen where two are wanted
/// and the slider is given a value above its end.
#[test]
fn options_are_chosen_and_counted() {
    let mut form = Form::new(
        TR,
        [
            Field::choice("city").required(),
            Field::choices("days", CountRule::new().min(2)),
            Field::slider("volume", Slider::new(10, 100)),
        ],
    );
    form.choose("city", Some("ankara"));
    form.toggle("days", "mon");
    assert_eq!(code(&form, "days"), None);
    form.leave("days");
    assert_eq!(code(&form, "days"), Some(Code::TooFew));
    form.toggle("days", "tue");
    form.slide("volume", 500);
    assert!(form.is_chosen("city", "ankara") && form.is_chosen("days", "tue"));
    let read = values(&mut form);
    assert_eq!(read.choice("city"), Some("ankara"));
    assert_eq!(read.choices("days").unwrap(), ["mon", "tue"]);
    assert_eq!(read.number("volume"), Some(100));
}

/// Neyi: alınmayan dosyanın nedeninin yazılması ama formu durdurmaması. Niçin: dosya zaten
/// eklenmemiştir; kullanıcının düzelteceği bir şey yoktur. Nasıl: yanlış türde ve sayıca fazla
/// dosyalar eklenir, form gönderilir.
/// What: a refused file is explained but does not stop the form. Why: the file was never added, so
/// there is nothing for the user to correct. How: files of a wrong kind and too many files are
/// added and the form is submitted.
#[test]
fn a_refused_file_is_explained_but_does_not_stop_the_form() {
    let rule = FileRule::new().max_size(100).kinds(&["pdf"]);
    let mut form = Form::new(
        TR,
        [
            Field::files("papers", rule, CountRule::new().max(2)),
            Field::files("photo", FileRule::new(), CountRule::new().max(1)),
        ],
    );
    assert_eq!(form.add_file("papers", "a.exe", 1), None);
    assert_eq!(code(&form, "papers"), Some(Code::WrongFileType));
    let first = form.add_file("papers", "a.pdf", 100).unwrap();
    form.add_file("photo", "one.png", 1);
    let photo = form.add_file("photo", "two.png", 1).unwrap();
    assert_eq!(form.files("photo").len(), 1);

    let read = values(&mut form);
    assert_eq!(read.files("papers").unwrap()[0].name, "a.pdf");
    assert_eq!(code(&form, "papers"), None);
    form.set_file("photo", photo, FileState::Sending(40));
    assert_eq!(form.files("photo")[0].state, FileState::Sending(40));
    form.finish(false);

    form.add_file("papers", "b.pdf", 1);
    let third = form.add_file("papers", "c.pdf", 1).unwrap();
    assert_eq!(code(&form, "papers"), Some(Code::TooMany));
    form.remove_file("papers", third);
    form.remove_file("papers", first);
    assert_eq!(code(&form, "papers"), None);
}

/// Neyi: hazır değerlerin dile göre yazılması ve formu değişmiş saydırmaması. Niçin: açılır açılmaz
/// “kaydedilmedi” uyarısı çıkmamalıdır. Nasıl: tutar, gün, telefon ve şehir verilir; tutar kutusuna
/// girilip çıkılır.
/// What: known values are written for the language and do not make the form count as changed. Why:
/// a warning about unsaved work must not appear as soon as the form opens. How: an amount, a day, a
/// phone number and a city are given and the amount box is entered.
#[test]
fn known_values_are_written_for_the_language() {
    let mut form = Form::new(
        TR,
        [
            Field::money("price", MoneyRule::new(Currency::LIRA)),
            Field::date("day", DateRule::new()),
            Field::phone("phone"),
            Field::choice("city"),
        ],
    );
    form.set("price", 123_450);
    form.set("day", Date::new(2026, 12, 25).unwrap());
    form.set("phone", "+903120000000");
    form.set("city", "ankara");
    assert_eq!(form.text("price"), "1.234,50");
    assert_eq!(form.text("day"), "25.12.2026");
    assert_eq!(form.text("phone"), "+90 312 000 00 00");
    assert_eq!(form.chosen("city"), ["ankara"]);
    assert!(!form.is_changed());
    form.enter("price");
    assert_eq!(form.text("price"), "1234,50");
    assert!(!form.is_changed(), "yalnız yazımı değişti");
    form.clear("price");
    assert_eq!(form.value("price"), None);
}

/// Neyi: düzeltilen yazının imlecin yeriyle dönmesi. Niçin: nokta eklenince imleç geride kalırsa
/// sonraki rakam yanlış yere yazılır. Nasıl: günün ikinci rakamı yazılır, eklenen noktadan sonraki
/// yere bakılır.
/// What: the corrected text comes back with the place of its caret. Why: if the caret stayed behind
/// the added dot, the next digit would go to a wrong place. How: the second digit of the day is
/// written and the place after the added dot is looked at.
#[test]
fn the_corrected_text_comes_back_with_its_caret() {
    let mut form = Form::new(TR, [Field::date("day", DateRule::new())]);
    form.write("day", "2");
    let shown = form.edit("day", Input::at_end("25"));
    assert_eq!((shown.text.as_str(), shown.caret), ("25.", 3));
    assert_eq!(form.input("day"), shown);
}

/// Neyi: takvimden gün seçince saatin korunması, yoksa uydurulmaması. Niçin: kullanıcının seçmediği
/// saat kaydedilmemelidir. Nasıl: saat yokken ve varken gün seçilir.
/// What: a day from the calendar keeps the time and does not invent one. Why: a time that the user
/// did not choose must not be saved. How: a day is chosen without a time and then with one.
#[test]
fn a_day_from_the_calendar_keeps_the_time_and_does_not_invent_one() {
    let mut form = Form::new(TR, [Field::date_time("at", DateTimeRule::new())]);
    form.pick_day("at", Date::new(2026, 12, 25).unwrap());
    assert_eq!(form.text("at"), "25.12.2026 ");
    form.write("at", "25.12.2026 14:30");
    let next = Date::new(2026, 12, 26).unwrap();
    form.pick_day("at", next);
    assert_eq!(form.text("at"), "26.12.2026 14:30");
    assert_eq!(form.day("at"), Some(next));
}

/// Neyi: listeden seçilen saatin güne eklenmesi. Niçin: günü olmayan saat, tarih ve saat isteyen
/// alanda anlamsızdır. Nasıl: saat önce günsüz, sonra günle, sonra yalnız saat isteyen alanda
/// seçilir.
/// What: a time from the list is joined to the chosen day. Why: a time without a day means nothing
/// in a field that wants both. How: the time is chosen without a day, with a day, and in a field
/// that wants only a time.
#[test]
fn a_time_from_the_list_is_joined_to_the_chosen_day() {
    let rules = [
        Field::date_time("at", DateTimeRule::new()),
        Field::time("wake", TimeRule::new()),
    ];
    let mut form = Form::new(TR, rules);
    let (day, time) = (Date::new(2026, 12, 25).unwrap(), Time::new(9, 15).unwrap());
    form.pick_time("at", time);
    assert_eq!(form.text("at"), "", "gün seçilmeden saat yazılmaz");
    form.pick_day("at", day);
    assert_eq!((form.day("at"), form.time("at")), (Some(day), None));
    form.pick_time("at", time);
    assert_eq!(form.text("at"), "25.12.2026 09:15");
    form.pick_time("wake", time);
    assert_eq!(
        (form.text("wake"), form.time("wake")),
        ("09:15", Some(time))
    );
}

/// Neyi: formun günlük çıktısında yazılan değerlerin bulunmaması. Niçin: günlükler başkalarının da
/// okuduğu dosyalardır. Nasıl: her türden alan doldurulur ve çıktıda bu değerler aranır.
/// What: the log output of a form does not hold the values written in it. Why: logs are files that
/// others read too. How: a field of every kind is filled and the values are looked for in the
/// output.
#[test]
fn personal_information_is_not_written_to_logs() {
    let any = FileRule::new();
    let mut form = Form::new(
        TR,
        [
            Field::text("name"),
            Field::choice("city"),
            Field::files("papers", any, CountRule::new()),
            Field::number("salary", NumberRule::new(0)),
            Field::choices("groups", CountRule::new()),
            Field::slider("age", Slider::new(0, 99)),
        ],
    );
    form.write("name", "Ada");
    form.choose("city", Some("ankara"));
    form.toggle("groups", "sendika");
    form.add_file("papers", "rapor.pdf", 1);
    form.set("salary", 98_765);
    form.slide("age", 73);
    let read = values(&mut form);
    let log = format!("{form:?} {read:?} {:?}", form.value("salary"));
    for secret in ["Ada", "ankara", "sendika", "rapor", "98765", "73"] {
        assert!(!log.contains(secret), "{secret}: {log}");
    }
}

/// Neyi: tanımlanmamış alana yazılınca adının söylenmesi. Niçin: harf hatası sessizce geçerse
/// geliştirici değerin neden kaybolduğunu bulamaz. Nasıl: benzer ama yanlış bir ada yazılır.
/// What: writing to an unknown field reports its name. Why: if a misspelling passed silently, the
/// developer could not find why the value is lost. How: a similar but wrong name is written to.
#[test]
#[should_panic(expected = "formda `mail` alanı yok")]
fn an_unknown_field_is_reported_by_name() {
    Form::new(TR, [Field::email("email")]).write("mail", "a");
}
