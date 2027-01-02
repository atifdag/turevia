# Masaüstü parçaları

Masaüstü parçaları Iced ile yazılmıştır; Windows, macOS ve Linux'ta çalışır.

```toml
[dependencies]
iced = { version = "0.14", default-features = false, features = ["thread-pool"] }
turevia = { version = "0.1", features = ["desktop", "fonts", "gpu"] }
```

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use shop::ShopTexts;
use turevia::desktop::{self, Button, Reader, Ui};
use turevia::fonts;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Theme};

#[derive(Default)]
struct App {
    reader: Reader,
    saving: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Opened(Id),
    Reader,
    Tab(bool),
    Save,
    Closed,
}

fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
        .title(|_: &App, _| ShopTexts::of(&ui().locale).basket.to_owned())
        .theme(|_: &App, _| ui().iced())
        .subscription(App::listen);
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

impl App {
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            visible: false,
            ..window::Settings::default()
        });
        (Self::default(), open.map(Message::Opened))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                return self.reader.attach(id).chain(show);
            }
            Message::Tab(back) => return desktop::tab(back),
            Message::Save => self.saving = true,
            Message::Closed => return iced::exit(),
            Message::Reader => {}
        }
        Task::none()
    }

    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            desktop::tabs().map(Message::Tab),
            self.reader.requests().map(|()| Message::Reader),
            window::close_events().map(|_| Message::Closed),
        ])
    }

    fn view(&self, _window: Id) -> Element<'_, Message> {
        let ui = ui();
        let title = ShopTexts::of(&ui.locale).basket;
        let save = Button::new(&ui, Words::of(&ui.locale).save)
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            .busy(self.saving)
            .on_press(Message::Save);
        let content = ui.ground(false, ui.card(save));
        self.reader.screen(title, 1.0, content)
    }
}
```

- `Ui` temayı, koyu veya açık görünümü ve dili taşır; her parça onu alır. Dil, işletim sisteminin dilidir; o dil hazır değilse İngilizce kullanılır. Başka dil için `locale` alanını değiştirin.
- `Words` hazır sözleri arayüzün dilinde verir. Kendi yazılarınızı çeviri dosyasına koyun, etiketi koda tek dilde yazmayın. Örneklerdeki `ShopTexts` uygulamanın yazı takımıdır; [Dil, sayı ve tarih](locale.md#yazılar-ve-çeviriler) sayfasındaki gibi bir kez tanımlanır.
- Yazı tipini uygulama yükler. Kendi yazı tipinizi yüklüyorsanız temanın `font` alanına adını yazın. Yazı tipi vermeyen tema sistemin yazı tipiyle çizilir; Linux'ta onu `window_settings` okur, bu yüzden pencereyi bu ayarlarla açın.
- Hazır temalar yalnız varsayılandır. Kendi temanızı da `Ui::new` çağrısına verin; kullanıcı seçebilsin diye `look_menu` işlevine verdiğiniz listeye adıyla ekleyin. Temanın nasıl yazılacağı [Görünüm](appearance.md#temalar) sayfasındadır.

## Klavye ve ekran okuyucu

Iced, Tab ile gezinmeyi ve ekran okuyucuyu kendisi desteklemez. Yukarıdaki örnek ikisini de açar:

1. Pencereyi gizli açın, `Reader::attach` bitince gösterin. Windows'ta görünen pencere artık bağlanamaz.
2. Ekranın tamamını `Reader::screen` ile sarın. İkinci değer, Iced'e verdiğiniz `scale_factor` değeridir.
3. `Reader::requests` ve `tabs` aboneliklerini açın. `tabs` ile gelen değeri `tab` işlevine verin.

Her pencerenin kendi `Reader` değeri olur. Kendi çizdiğiniz öğeyi `Part` ile sarın: türünü ve adını ekran okuyucu okur, `keys` ona klavye odağı verir, `tip` ipucu ekler. Durumunu `selected`, `checked`, `expanded`, `value`, `level` ve `disabled` ile verin. Ekran okuyucunun veya diktenin yazdığını `on_write` ile alın; `TextBox`, `LongText` ve kod kutusu bunu kendisi alır.

## Düğme ve seçenek

```rust
use iced::Element;
use turevia::desktop::{Button, Segments, Ui};
use turevia::messages::Words;
use turevia::theme::{Icon, Look};

#[derive(Clone)]
enum Message {
    Look(Look),
    Delete,
}

fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    let names = [words.system, words.light, words.dark].map(str::to_owned);
    let options = Look::ALL.into_iter().zip(names);
    ui.row(vec![
        Segments::new(ui, words.look, options, &look, Message::Look).into(),
        Button::only_icon(ui, Icon::Delete, words.delete)
            .on_press(Message::Delete)
            .into(),
    ])
    .into()
}
```

| Tür | Kullanımı |
| --- | --- |
| `Primary` | Ekrandaki asıl iş. Bir ekranda bir tane olsun. |
| `Secondary` | İkinci iş; tür yazılmazsa bu kullanılır. |
| `Quiet` | “Vazgeç” ve “Ayrıntılar” gibi geri planda kalan iş. |
| `Danger` | Silme gibi geri dönüşü zor iş. |

- `on_press` verilmeyen düğme pasiftir.
- `busy` iş sürerken doğru olsun: düğme basışı yok sayar, dönen simge gösterir ve klavye odağını korur.
- `tip`, ipucunda görünen ve ekran okuyucuda okunan ek açıklamadır. Bilinmesi şart olan bilgiyi yalnız ipucuna yazmayın.
- `Segments` seçeneklerinden biri hep seçilidir. Ok tuşları seçimi değiştirir; sağdan sola dilde yönleri de değişir.

## Form

`FormView` bir [formu](form.md) pencerede gösterir. `field` alanın türüne uyan kutuyu çizer; etiketi, açıklamayı ve hatayı ona bağlar. Formu uygulamanız tutar; olayı `apply` ile forma işler, dönen görevi çalıştırır.

```rust
use iced::{Element, Task};
use shop::ShopTexts;
use turevia::desktop::{FormAnswer, FormEvent, FormView, Ui, add_files};
use turevia::form::{Field, Form, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;

fn join(locale: Locale) -> Form {
    Form::new(locale, [
        Field::email("email").required(),
        Field::date("birthday", Default::default()),
        Field::choice("city").required(),
    ])
}

fn view<'a>(ui: &Ui, form: &'a Form) -> Element<'a, FormEvent> {
    let texts = ShopTexts::of(&ui.locale);
    let cities = [("ankara", texts.ankara), ("izmir", texts.izmir)];
    let cities = cities.map(|(id, name)| (id.to_owned(), name.to_owned()));
    let view = FormView::new(ui, form, "join", |event| event);
    ui.column(vec![
        view.fields([
            view.field("email", Words::of(&ui.locale).email),
            view.field("birthday", texts.birthday),
            view.field("city", texts.city)
                .options(cities.to_vec())
                .widget(Widget::Search),
        ])
        .into(),
        view.submit(Words::of(&ui.locale).save),
    ])
    .into()
}

fn update(form: &mut Form, event: FormEvent) -> Task<FormEvent> {
    let (answer, task) = event.apply(form);
    match answer {
        Some(FormAnswer::Save(values)) => {
            let _email = values.text("email");
            form.finish(true);
        }
        Some(FormAnswer::Choose { name, .. }) => {
            let chosen = vec!["report.pdf".into()];
            let _added = add_files(form, name, chosen);
        }
        _ => {}
    }
    task
}
```

- `apply` sonunda size kalan işi verir: `Save` değerleri kaydedin, `Choose` dosya seçtirin, `Added` listeye giren dosyaları gönderin, `Retry` dosyayı yeniden deneyin.
- Dönen görevi çalıştırmazsanız odak hatalı alana gitmez.
- Kayıt sürerken form kilitlidir. Bitince `finish` ile sonucu bildirin.
- Arayüzün dili değişince `Form::change_locale` çağırın.
- `help` kutunun altındaki açıklama, `unit` yanındaki birimdir. Kendi hata kodlarınızın cümlesini `explain` ile verin.
- `fields` alanları genişliğe göre bir ile dört sütuna dizer. Bütün satırı kaplayacak alanı `wide` ile seçin. Asıl işin düğmesini en sona yazın.
- Aynı pencerede birden çok form varsa her birine ayrı kimlik verin; örnekte `join`.

Seçim alanının görünüşünü [`widget`](form.md#seçimler-ve-dosyalar) belirler.

### Dosyalar ve adımlar

- Dosya seçme penceresini uygulama açar. Seçilen yerleri `add_files` ile forma ekleyin; örnekte seçilmiş gibi tek dosya eklenir. Alana bırakılan dosyalar kendiliğinden eklenir ve `Added` ile gelir.
- İlerlemeyi `Form::set_file` ile bildirin.
- Adımlı formda `fields` içine yalnız o adımın alanlarını yazın, adımların adlarını `steps` ile gösterin. `submit` düğmesi son adıma kadar “İleri” yazar ve sonraki adıma geçer. `back` ilk adımda düğme vermez.
- `Ui::details`, etiketleri ve değerleri okunur biçimde sıralar.

Kutuları form olmadan da kullanabilirsiniz: `TextBox`, `PasswordBox`, `LongText`, `Checkbox`, `Radios`, `Checks`, `Select`, `SearchSelect`, `SearchChecks`, `Transfer`, `DateBox`, `Range`, `ColorBox` ve `FilePicker`. Etiketi, açıklamayı ve hatayı `Naming` ile verin. Etiket yanında zaten yazıyorsa `bare`, araç çubuğunda düğmelerle aynı boyda bir yazı veya seçim kutusu için `compact` kullanın. İkisinde de etiket yazılmaz, ekran okuyucuda okunur.

Yazı kutularına sağ tıklayınca kes, kopyala, yapıştır ve tümünü seç menüsü açılır; menü tuşu ve Shift+F10 da açar. Paroladan kesilmez ve kopyalanmaz. Kutuyu `ContextMenu` ile sararsanız kutunun üstünde onun kendi menüsü açılır.

Ekran okuyucu metin kutusunun adını, değerini ve hatasını okur; imlecin yerini ve seçili harfleri yalnız Windows ve Linux'ta okur.

## Geri bildirim

Biten işi bildirimle, sonucu ağır işi onay penceresiyle, süren sorunu uyarı şeridiyle gösterin.

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::desktop::{Button, Dialog, Notice, NoticeEvent, Notices, Ui};
use turevia::messages::Words;
use turevia::theme::ButtonKind;

#[derive(Default)]
struct Basket {
    notices: Notices<Message>,
    asking: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Ask(bool),
    Empty,
    Restore,
    Notice(NoticeEvent),
}

impl Basket {
    fn update(&mut self, ui: &Ui, message: Message) {
        match message {
            Message::Ask(asking) => self.asking = asking,
            Message::Empty => {
                self.asking = false;
                let undo = Words::of(&ui.locale).undo;
                let emptied = Notice::success(ShopTexts::of(&ui.locale).basket);
                self.notices.show(emptied.action(undo, Message::Restore));
            }
            Message::Restore => {}
            Message::Notice(event) => {
                if let Some(message) = self.notices.update(event) {
                    self.update(ui, message);
                }
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
        let page = Button::new(ui, words.delete).on_press(Message::Ask(true));
        let dialog = self.asking.then(|| {
            let delete = Button::new(ui, words.delete).kind(ButtonKind::Danger);
            let delete = delete.on_press(Message::Empty);
            Dialog::confirm(ui, texts.basket, texts.tax_included, delete, Message::Ask(false))
        });
        let page = ui.with_notices(page, &self.notices, Message::Notice);
        ui.with_dialog(page, dialog)
    }
}
```

- `with_notices` ve `with_dialog` pencerenin tamamını sarar; bildirim ve açık pencere yokken de çağırın. Pencere açıkken arkası kullanılamaz, kapanınca odak açan öğeye döner.
- `Notices` uygulamanızın durumunda durur. `update`, düğmesine basılan bildirimin iletisini verir. Bildirimin süresi ve sırası kendiliğinden ayarlanır; `Notice::error` ile gösterilen hata, kullanıcı kapatana kadar kalır.
- Bildirimler sağ altta durur. Yerini, dolu, çerçeveli veya yumuşak görünüşünü `notices.set_style(NoticeStyle::new(NoticePlace::Top, NoticeLook::Soft))` ile değiştirin. `without_close` çarpıyı kaldırır; kendiliğinden kapanmayan hatada çarpı yine durur.
- `Dialog::confirm` başlığında işi ve kaydı, düğmesinde işin adını yazın. İş sürerken düğmeye `busy` verin; pencere kapanmaz ve düğmeye yeniden basılamaz.
- `Dialog::new` her içeriği öne açılan pencerede gösterir. Kullanıcı kapatmak isteyince verdiğiniz ileti gelir; pencereyi siz kapatırsınız. Sütunlu içerik için `wide` çağırın, alttaki düğmeleri `Ui::actions` ile dizin.

| `Ui` işlevi | Ne zaman |
| --- | --- |
| `alert` | Sorun sürüyor ve sayfayı etkiliyor. Çözüm düğmesini `action` ile verin. |
| `progress` | Uzun iş. Yüzdesini bilmiyorsanız `None` verin, çizgi hareket eder. |
| `loading` | Kısa bekleme. 0,3 saniyeden kısa işte görünmez. |
| `skeleton` | Liste ilk kez yükleniyor. |
| `empty` | Gösterilecek kayıt yok. Yapılabilecek işin düğmesini verin. |
| `badge`, `active_badge` | Kaydın durumu: “Ödendi”, “Taslak”. Etkin kayıtta `active_badge` temanın ana rengiyle dolar. |
| `count_badge`, `dot_badge` | Bir öğenin köşesindeki sayı veya nokta. Tam adını verin: “3 okunmamış ileti”. |

## Grafik ve özet kartı

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Change, Chart, ChartKind, ColumnKind};
use turevia::desktop::{ChartView, Ui};
use turevia::locale::Currency;

#[derive(Debug, Clone)]
enum Message {}

fn sales(ui: &Ui) -> Element<'_, Message> {
    let texts = ShopTexts::of(&ui.locale);
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [Some(9_200_000), None]);
    let total = Currency::LIRA.format(21_500_000, ui.locale.numbers);
    let change = Change::between(18_400_000, 21_500_000, "2025");
    ui.column(vec![
        ui.summary("2026", &total, change.as_ref(), &[184, 190, 215]),
        ui.card(ChartView::new(ui, texts.sales, chart)),
    ])
    .into()
}
```

- Grafiğin türleri ve değerlerin yazımı [veri sayfasındaki](data.md#grafik-ve-özet-kartı) gibidir.
- Kullanıcı fareyle veya ok tuşlarıyla gezer; hangi değerin okunduğunu grafik kendisi tutar, ileti beklemeyin.
- Grafik bulunduğu yerin genişliğini kaplar. Yüksekliği belli bir kutuda `fill` çağırın, kutunun boyuna uzar.

## Özet panosu

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Board, Tile};
use turevia::desktop::{BoardView, Ui};

struct Overview {
    board: Board,
}

impl Overview {
    fn new() -> Self {
        Self {
            board: Board::new([
                Tile::new("sales", 0, 0, 8, 6).least(4, 4),
                Tile::new("orders", 8, 0, 4, 6),
                Tile::new("stock", 0, 6, 12, 4).hidden(),
            ]),
        }
    }

    fn update(&mut self, board: Board) {
        self.board = board;
    }

    fn view(&self, ui: &Ui) -> Element<'_, Board> {
        let texts = ShopTexts::of(&ui.locale);
        let title = move |id: &str| match id {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        };
        let own = *ui;
        let draw = move |id: &str| own.text(title(id)).into();
        BoardView::new(ui, texts.board, &self.board, title, draw, |board| board).into()
    }
}
```

- Kutuların yeri, boyu ve gizli başlayanlar [veri sayfasındaki](data.md#özet-panosu) gibidir. `Board` uygulamanızın durumunda durur; ileti yeni hâlini verir ve sürüklerken art arda gelir.
- Yerleşimi `Board::layout` ile yazıya çevirip uygulamanızın ayarlarında saklayın, açılışta `set_layout` ile geri verin.
- Kutudaki grafikte `fill` çağırın, kutunun boyuna uzar. Kutuya sığmayabilecek uzun içeriği `Ui::scroll` içine koyun.
- Dar pencerede kutular alt alta iner ve yalnız menüden taşınır; bunun için bir şey yapmanız gerekmez.

## Tablo ve filtre çubuğu

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Cell, Column, Row, Table};
use turevia::desktop::{Dialog, FilterBar, TableView, Ui};
use turevia::locale::Currency;
use turevia::messages::Words;
use turevia::theme::Icon;

struct Basket {
    table: Table,
    rows: Vec<Row>,
    deleting: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Table(Table),
    Ask(String),
    Keep,
    Delete,
}

impl Basket {
    fn new() -> Self {
        let name = Column::text("name");
        let price = Column::money("price", Currency::LIRA).filtered();
        Self {
            table: Table::new([name, price]),
            rows: vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])],
            deleting: None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Table(table) => self.table = table,
            Message::Ask(id) => self.deleting = Some(id),
            Message::Keep => self.deleting = None,
            Message::Delete => {
                let id = self.deleting.take();
                self.rows.retain(|row| Some(&row.id) != id.as_ref());
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let heading = move |column: &str| {
            if column == "price" { texts.price } else { texts.basket }.to_owned()
        };
        let delete = Words::of(&ui.locale).delete;
        let table = TableView::new(
            ui,
            texts.basket,
            &self.table,
            self.rows.as_slice(),
            heading,
            Message::Table,
        )
        .pickable()
        .action(Icon::Delete, delete, |id| Message::Ask(id.to_owned()));
        let page = ui.column(vec![
            FilterBar::new(ui, &self.table, heading, Message::Table).into(),
            table.into(),
        ]);
        let dialog = self.deleting.as_deref().map(|name| {
            Dialog::delete(ui, name, Message::Delete, Message::Keep)
        });
        ui.with_dialog(page, dialog)
    }
}
```

- Arama, süzme, sıralama ve sayfalar [veri sayfasındaki](data.md#tablo) gibidir. `Table` uygulamanızın durumunda durur; tablo da filtre çubuğu da onun yeni hâlini aynı iletiyle verir.
- Seçenek sütununun filtresi için `FilterBar` parçasına `options` verin.
- `action` satırın sonuna düğme koyar. `on_open` satırın adını düğme yapar, satıra çift tıklamak da aynı iletiyi gönderir. `on_move` satırların taşınmasını açar; tablo sıralıyken satır taşınmaz.
- `draw` bir hücreyi rozet olarak çizmenizi sağlar, `tool` üst şeridin sonuna “Ekle” gibi bir düğme koyar. Seçilenleri `Table::picked` verir.
- Kayıtlar sunucudan sayfa sayfa geliyorsa `total` ile hepsinin sayısını verin; satırlar yalnız açık sayfanın kayıtları olsun. `query` ile yeni sayfayı isteyin, beklerken `busy` verin.
- Sütun ayarlarını `Table::layout` ile yazıya çevirip uygulamanızın ayarlarında saklayın, açılışta `set_layout` ile geri verin.
- Silmeden önce `Dialog::delete` ile sorun; kaydın adını verin, cümleyi ve düğmeleri kütüphane yazar.

## Hesap tablosu

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Row, Sheet, SheetChanges, SheetColumn, SheetKind};
use turevia::desktop::{SheetView, Ui};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};

struct Prices {
    sheet: Sheet,
}

#[derive(Debug, Clone)]
enum Edited {
    Sheet(Sheet),
    Save(SheetChanges),
}

impl Prices {
    fn new() -> Self {
        let price = MoneyRule::new(Currency::LIRA).min(0);
        let columns = [
            SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("price", SheetKind::Money(price)),
        ];
        let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
        Self {
            sheet: Sheet::new(columns, rows).growing(),
        }
    }

    fn update(&mut self, edited: Edited) {
        match edited {
            Edited::Sheet(sheet) => self.sheet = sheet,
            Edited::Save(changes) => {
                println!("{}", changes.count());
                let rows = [Row::new("1", ["A-100".into(), 4_500.into()])];
                self.sheet.set_rows(rows);
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Edited> {
        let texts = ShopTexts::of(&ui.locale);
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        let (change, save) = (Edited::Sheet, Edited::Save);
        SheetView::new(ui, texts.basket, &self.sheet, heading, change, save).into()
    }
}
```

- Sütun türleri, `growing`, `required` ve `locked` [veri sayfasındaki](data.md#hesap-tablosu) gibidir. `Sheet` uygulamanızın durumunda durur; ileti yeni hâlini verir.
- `Edited::Save` eklenen, değişen ve silinen satırları birlikte getirir. Kaydettikten sonra kayıtları `Sheet::set_rows` ile yenileyin; kayıt sürerken `busy(true)` verin. Hatalı hücre varken bu ileti gelmez, kullanıcı o hücreye götürülür.
- Uzun tablo kendi içinde kayar ve başlıklar üstte kalır. Alanın yüksekliğini `height` ile değiştirin.
- Pencere kapanırken kaydedilmemiş satır olup olmadığını `Sheet::changes` ile sorun.
- `tool` üst şeride kendi düğmenizi koyar.

## Dışa aktarma

```rust
use shop::ShopTexts;
use std::io;
use std::path::PathBuf;

use iced::Element;
use turevia::data::{Row, Table};
use turevia::desktop::{Export, MenuButton, TableView, Ui};
use turevia::export::Report;
use turevia::locale::Locale;

#[derive(Debug, Clone)]
enum Stock {
    Table(Table),
    Export(Export),
}

fn heading(locale: &Locale) -> impl Fn(&str) -> String + 'static {
    let texts = ShopTexts::of(locale);
    move |column| if column == "price" { texts.price } else { texts.basket }.to_owned()
}

fn stock<'a>(ui: &Ui, table: &Table, rows: &'a [Row]) -> Element<'a, Stock> {
    let title = ShopTexts::of(&ui.locale).basket;
    TableView::new(ui, title, table, rows, heading(&ui.locale), Stock::Table)
        .tool(MenuButton::export(ui, Stock::Export))
        .into()
}

fn give(
    export: Export,
    table: &Table,
    rows: &[Row],
    locale: &Locale,
) -> io::Result<Option<PathBuf>> {
    let title = ShopTexts::of(locale).basket;
    let report = Report::of_table(title, table, rows, heading(locale), locale);
    export.give(&report, locale)
}
```

- Excel dosyası kullanıcının İndirilenler klasörüne yazılır; `give` dosyanın yerini verir. Yerini kullanıcıya bir bildirimle gösterin. Aynı adda dosya varsa ada sayı eklenir.
- PDF için rapor tarayıcıda açılır ve yazdırma penceresi gelir; kullanıcı orada “PDF olarak kaydet” seçer. `give` bu durumda `None` verir.
- Dosyayı başka yere yazmak istiyorsanız `Report::xlsx` ile içeriğini, `Report::file_name` ile adını alın.
- `export` özelliği `desktop` ile birlikte ayrıca açılır. Rapora nelerin girdiği [veri sayfasında](data.md#dışa-aktarma) yazar.

## Menü

Bir kayda ait birkaç iş varsa düğmeleri yan yana dizmek yerine menüde toplayın.

```rust
use iced::Element;
use turevia::desktop::{MenuButton, MenuItem, Ui};
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::Icon;

#[derive(Debug, Clone)]
enum Message {
    Edit,
    Delete,
}

fn actions<'a>(ui: &Ui, name: &str) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    let items = vec![
        MenuItem::new(words.edit).icon(Icon::Edit).on_press(Message::Edit),
        MenuItem::new(words.delete)
            .icon(Icon::Delete)
            .danger()
            .separated()
            .on_press(Message::Delete),
    ];
    let label = fill(words.options_of, &ui.locale, &[("name", name.into())]);
    MenuButton::only_icon(ui, Icon::More, label, items).into()
}
```

- İletisi olmayan satır görünür ama basılamaz. Kaydı silen satırı en alta koyup `danger` ve `separated` ile ayırın.
- Biri seçili olan satırlarda `checked`, tuşu da olan işte `shortcut` kullanın. Menünün açık olup olmadığını düğme kendisi tutar.

## Ağaç ve konum yolu

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Tree, TreeItem, path};
use turevia::desktop::{TreeView, Ui};

struct Files {
    items: Vec<TreeItem>,
    tree: Tree,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Tree),
    Go(String),
    Load(String),
}

impl Files {
    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(tree) => self.tree = tree,
            Message::Go(id) => self.tree.choose(&id, &self.items),
            Message::Load(id) => {
                let found = self.items.iter_mut().find(|item| item.id == id);
                found.map(|item| *item = TreeItem::branch(id.as_str(), item.label.clone(), []));
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let found = self.tree.chosen().and_then(|id| path(&self.items, id));
        let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
        let steps = found.iter().flatten().map(step).collect();
        let files = ShopTexts::of(&ui.locale).documents;
        let tree = TreeView::new(ui, files, self.items.clone(), &self.tree, Message::Tree)
            .on_load(|id| Message::Load(id.to_owned()))
            .max_height(320.0);
        ui.column(vec![
            ui.path(steps, |id| Message::Go(id.to_owned())),
            tree.into(),
        ])
        .into()
    }
}
```

- `Tree` uygulamanızın durumunda durur; açık dalları ve seçili satırı tutar. İleti yeni hâlini verir.
- `TreeItem::later` ile verdiğiniz dalın içeriği ilk açılışta `on_load` ile istenir. Yüklenince dalı `TreeItem::branch` ile değiştirin.
- Uzun ağaca `max_height` verin; satırlar ağacın içinde kayar ve klavyenin durduğu satır hep görünür. `icon` klasör ve dosya yerine başka simge verir.
- Konum yolu sığmayınca ortadaki adımları kendisi menüye alır.

## Uygulama çerçevesi

`AppFrame` pencereyi bölgelere ayırır; siz yerleri ve sayfayı verirsiniz.

| Bölge | Yeri | Ne gösterir | Nasıl verilir |
| --- | --- | --- | --- |
| Üst çubuk | Üst | Ad, komut araması, düğmeler ve pencere düğmeleri | `tool`, `switcher`, `window` |
| Gezinme paneli | Baş | Gidilecek yerler | `new`, `pinned`, `navigation` |
| Çalışma alanı | Orta | Sayfa | `new` |
| Ayrıntı paneli | Son | Seçili kaydın bilgileri | `details` |
| Alt panel | Çalışma alanının altı | Yapılan işin sonucu | `bottom` |
| Durum çubuğu | En alt | Bağlantı gibi kısa bilgiler | `status` |

```rust,no_run
use iced::Element;
use iced::window::Id;
use iced::Task;
use shop::ShopTexts;
use turevia::desktop::{AppFrame, MenuButton, MenuItem, Ui, WindowWork};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::{NavItem, Panel};
use turevia::theme::{Icon, Look, Theme};

struct Shop {
    ui: Ui,
    look: Look,
    page: String,
    navigation: Panel,
    window: Id,
    maximized: bool,
    glass: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Go(String),
    Navigation(Panel),
    Window(WindowWork),
    Language(Locale),
    Look(Look),
    Theme(Theme),
    SignOut,
}

impl Shop {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::Navigation(panel) => self.navigation = panel,
            Message::Window(work) => return work.run(self.window),
            Message::Language(locale) => self.ui.locale = locale,
            Message::Look(look) => self.look = look,
            Message::Theme(theme) => self.ui.theme = theme,
            Message::SignOut => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let texts = ShopTexts::of(&ui.locale);
        let items = vec![
            NavItem::new("home", texts.board_view),
            NavItem::section("sales", texts.sales, [
                NavItem::new("customers", texts.customers),
                NavItem::new("orders", texts.order_list),
            ]),
        ];
        let icon = |id: &str| match id {
            "home" => Icon::Home,
            "settings" => Icon::Settings,
            _ => Icon::Folder,
        };
        let languages = [(Locale::TURKISH, "Türkçe"), (Locale::ENGLISH, "English")];
        let themes = vec![(Theme::TUREVIA, "Turevia".to_owned())];
        let person = vec![MenuItem::new(words.sign_out).on_press(Message::SignOut)];
        let page = ui.page_header(texts.board_view, None, Vec::new());
        AppFrame::new(ui, texts.title, items, &self.page, icon, Message::Go, page)
            .pinned(vec![NavItem::new("settings", words.settings)])
            .tool(ui.language_menu(languages, Message::Language))
            .tool(ui.look_menu(self.look, Message::Look, themes, Message::Theme))
            .tool(MenuButton::person(ui, "Ada Brook", person))
            .status(vec![ui.on_glass(self.glass).muted(texts.connected).into()])
            .navigation(self.navigation, Message::Navigation)
            .window(self.maximized, Message::Window)
            .glass(self.glass)
            .into()
    }
}
```

- Pencereyi `window::open(desktop::window_settings())` ile açın. Başlığı çerçeve çizer: çubuğun boş yerinden taşınır, çift tıklayınca büyür, kenarından boyutlanır. macOS'te pencere düğmelerini sistem çizer.
- `window` için pencerenin kaplayıp kaplamadığını `window::is_maximized` ile boyutu her değiştiğinde okuyun. Kapatma düğmesi size `WindowWork::Close` gönderir; kaydedilmemiş iş varsa `run` çağırmadan önce sorun. Sistemden gelen kapatma isteğini `window::close_requests` ile dinleyip aynı iletiye bağlayın.
- Gezinme paneli, ayrıntı paneli ve alt panel aynı biçimde kullanılır. Üst çubuktaki düğmesi paneli gösterir ve gizler, panelin kendi düğmesi inceltir ve genişletir, kenarı boyutunu değiştirir. Kenar içeri çekilince panel önce incelir, sonra kapanır; çift tıklayınca ilk boyutuna döner. Kısayollar sırayla Ctrl+B, Ctrl+Alt+B ve Ctrl+J, komut araması Ctrl+K'dir; macOS'te Cmd basılır.
- Pencere 1120 pikselden darken ayrıntı paneli açıksa gezinme paneli ince durur. 896 pikselden darken iki yan panel sayfanın üstünde birer birer açılır. Pencere büyüyünce kullanıcının seçimi geri gelir.
- Komut aramasına menüdeki yerler kendiliğinden girer; kendi işlerinizi `commands` ile ekleyin.
- Açtığınız pencereyi `dialog` ile çerçeveye verin; çubuk ve menü de arkasında kalır. Üst üste açılanları sırayla verin.
- Kendi içinde kayan bir sayfa için `fixed` çağırın.
- `navigation`, `details` ve `bottom` bir `Panel`, değişince gönderilecek iletiyi ve panelin içini alır; boyutunu ve hâlini siz tutarsınız. İlk değerleri `Panel::NAVIGATION`, `Panel::DETAILS` ve `Panel::BOTTOM`'dur; kapalı başlatmak için `closed` çağırın. Panelin adını, düğmelerini, kısayolunu ve aramadaki satırını çerçeve koyar. Kullanıcının başlattığı iş bitince alt paneli siz açın.
- Her bölgenin değişmeyen bir kimliği vardır: `title-bar`, `navigation`, `workspace`, `details`, `bottom`, `status-bar`. Kimlik dilden bağımsızdır, ekran okuyucuya da bildirilir; otomatik denemede bölgeyi onunla bulun. Kodda karşılığı `turevia::shell::Region`'dır.
- Kurum, şube veya çalışma alanı gibi bir seçimi `switcher` ile adın yanına koyun: simgesi olan bir `MenuButton` verin. Yer daralınca yalnız simgesi kalır.

## Sekmeler, paneller ve öteki menüler

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::desktop::{Button, Collapse, ContextMenu, MenuItem, PanelView, SplitButton, Tabs, Ui};
use turevia::messages::Words;
use turevia::shell::{Panel, Shortcut};

struct Order {
    tab: usize,
    panel: Panel,
    address: String,
}

#[derive(Debug, Clone)]
enum Message {
    Tab(usize),
    Panel(Panel),
    Save,
    Copy,
}

fn order<'a>(ui: &Ui, order: &Order) -> Element<'a, Message> {
    let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
    let copy = || vec![MenuItem::new(words.copy).on_press(Message::Copy)];
    let save = Button::new(ui, words.save).on_press(Message::Save);
    let page = ui.column(vec![
        SplitButton::new(ui, save, copy()).into(),
        ContextMenu::new(ui, words.options, copy(), ui.text("A-1042")).into(),
        Collapse::new(ui, texts.customer_address, ui.text(order.address.clone())).open().into(),
    ]);
    let help = ui.text(texts.delivered);
    let page = PanelView::new(ui, words.details, order.panel, Message::Panel, page, help);
    let tabs = [(0, texts.orders.to_owned()), (1, texts.past.to_owned())];
    let page = Tabs::new(ui, texts.orders, tabs, &order.tab, Message::Tab, page);
    ui.with_shortcuts(page, [(Shortcut::command("S"), Message::Save)])
}
```

- Sekme içindeki ikinci sekme takımına `inner` verin. Sağ ve sol ok komşu sekmeyi açar.
- Sağ tık menüsü klavyede menü tuşuyla veya Shift+F10 ile, odaktaki öğenin üstünde açılır.
- Panelin kenarı sürüklenir; odaktayken oklarla yürür, Enter paneli kapatır, çift tıklama ilk boyutu geri getirir. Alttaki panel için `below` çağırın. Kullanıcının seçimini `Panel::layout` ile saklayabilirsiniz.
- Kısayollar üstte bir pencere açıkken çalışmaz.

## Giriş, açılış ve ayarlar

```rust
use iced::{Element, Task};
use shop::ShopTexts;
use turevia::desktop::{
    EntryScreen, FormAnswer, FormEvent, SignIn, SignInForm, SplashScreen, Ui,
};
use turevia::form::Form;

struct Enter {
    form: Form,
    wrong: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Form(FormEvent),
    Answer(bool),
    Forgot,
    Retry,
}

impl Enter {
    fn new(ui: &Ui) -> Self {
        let form = SignIn::form(ui.locale);
        Self { form, wrong: false }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Form(event) => {
                let (answer, work) = event.apply(&mut self.form);
                if let Some(FormAnswer::Save(values)) = answer {
                    let typed = SignIn::read(&values);
                    // typed.email, typed.password, typed.stay
                    return Task::done(Message::Answer(!typed.password.is_empty()));
                }
                return work.map(Message::Form);
            }
            Message::Answer(right) => {
                self.form.finish(right);
                self.wrong = !right;
            }
            Message::Forgot | Message::Retry => {}
        }
        Task::none()
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let card = SignInForm::new(ui, &self.form, Message::Form)
            .error(self.wrong.then(|| texts.sign_in_failed.to_owned()))
            .forgot(Message::Forgot);
        EntryScreen::new(ui, texts.title, card)
            .aside(texts.slogan, texts.slogan_detail)
            .into()
    }
}

fn starting<'a>(ui: &Ui, failed: bool) -> Element<'a, Message> {
    let texts = ShopTexts::of(&ui.locale);
    let screen = SplashScreen::new(ui, texts.title).progress(Some(40));
    if failed {
        screen.failed(texts.splash_failed, Message::Retry).into()
    } else {
        screen.into()
    }
}
```

- Boş ve hatalı alanı form kendisi söyler. Parolayı denetlemek ve oturumu açmak uygulamanızın işidir. Hata için e-postanın kayıtlı olup olmadığını belli etmeyen bir cümle yazın.
- `other` kurum hesabı gibi başka bir giriş yolu, `sign_up` kayıt düğmesi ekler. `aside` tanıtımı yalnız geniş pencerede görünür.
- Ayarlar sayfasını `Ui::settings_card` ve `Ui::setting` ile, hakkında bölümünü `Ui::about_card` ile kurun. Ayar seçilir seçilmez uygulanmalıdır.

## Hazır ekranlar

İş panosu, takvim, akış, onay akışı, sohbet, e-posta, notlar ve kayan kartlar, `screens` özelliğindeki [ortak davranışla](screens.md) çalışır. Kayıtları uygulamanız saklar; parçalar kullanıcının ne yaptığını bildirir. Kod düzenleyicisi, konsol ve günlük listesi yalnız masaüstündedir.

```rust
use shop::ShopTexts;
use std::collections::HashMap;

use iced::Element;
use turevia::desktop::{ChatView, CodeEditor, ConsoleView, LogView, TaskBoardView, Ui};
use turevia::screens::{Chat, Console, Language, Log, TaskBoard, TaskCard};

#[derive(Debug, Clone)]
enum Message {
    Board(TaskBoard),
    Read(String),
    Send(String, String),
    Retry(String, String),
    Code(String),
    Run(String),
}

struct Office {
    board: TaskBoard,
    cards: HashMap<String, TaskCard>,
    chats: Vec<Chat>,
    code: String,
    console: Console,
    log: Log,
}

impl Office {
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let title = move |column: &str| {
            if column == "done" { texts.column_done } else { texts.column_todo }.to_owned()
        };
        let card = |id: &str| self.cards.get(id).cloned().unwrap_or_default();
        ui.column(vec![
            TaskBoardView::new(ui, texts.work, &self.board, title, card, Message::Board).into(),
            ChatView::new(ui, &self.chats, Message::Read, Message::Send, Message::Retry).into(),
            CodeEditor::new(ui, texts.code, Language::Sql, &*self.code, Message::Code).into(),
            ConsoleView::new(ui, texts.console, &self.console, Message::Run).into(),
            LogView::new(ui, texts.server_log, &self.log).height(240.0).into(),
        ])
        .into()
    }
}
```

- `TaskBoardView` değişen panoyu verir. Kart sürüklenir, Ctrl veya Cmd ile oklarla taşınır, menüsünden başka sütuna gönderilir. `filter` yalnız koşula uyan kartları gösterir; `on_open` ve `on_add` basılan kartı ve ekleme isteğini bildirir.
- `AgendaView` ayın olaylarını, `Timeline` olan biteni gösterir. İkisinde de `today` verilmezse bilgisayarın günü kullanılır.
- `FlowEditor` değişen akışı verir. Yalnız göstermek için `locked(true)` kullanın.
- `ChatView`, `MailView` ve `NotesView` web'dekilerle aynı işleri bildirir. Sohbette Enter gönderir, Shift+Enter alt satıra geçer.
- `PeopleFilter` kişilerden seçtirir. `ui.people`, `ui.person` ve `ui.tags` kişileri ve etiketleri çizer; masaüstünde kişi resmi yerine baş harfler yazar.
- `CodeEditor` satır numarasını, renkleri, geri almayı (Ctrl+Z) ve aramayı (Ctrl+F) kendisi yapar. Tab koda yazılmaz, odağı ilerletir. SQL, JSON ve Rust renklenir; başka diller için `Language::Plain` verin.
- `ConsoleView` yazılan komutu verir. Komutu `Console::run` ile ekleyin, çıktısını `Console::write` ile yazın. Komut sürerken `running(true)` verin. Yukarı ve aşağı ok eski komutları getirir.
- `Log::new(1000)` en çok bin satır tutar, eskileri siler. Yalnız görünen satırlar çizildiği için uzun günlük ekranı yavaşlatmaz. Kullanıcı sondaysa liste yeni satırla kayar, yukarıdaysa yerinde kalır.

## Yerleşim

| `Ui` işlevi | Görevi |
| --- | --- |
| `row`, `column` | Öğeleri okuma yönünde dizer; sağdan sola dilde sıra ve hiza kendiliğinden döner. |
| `text`, `muted`, `strong_text`, `title` | Temanın yazı tipi ve rengiyle yazı |
| `card` | İlgili içeriği opak bir zeminde toplar. |
| `scroll` | Sığmayan içeriği kaydırır. Tab ile odaklanır, ok tuşlarıyla kayar; adı ekran okuyucuda okunur. |
| `separator` | Bölümleri çizgiyle ayırır. |
| `icon` | Tek başına simge çizer. Ekran okuyucuda okunmadığı için yanında yazı bulunsun. |
| `ground` | Pencerenin zemini; istenirse cam. |

## Ekran kartı ve dağıtım

`gpu` özelliği ekranı ekran kartına çizdirir. Program yalnız derlendiği sistemin sürücülerini taşır: Windows'ta Vulkan ve DirectX 12, macOS'te Metal, Linux'ta Vulkan ve OpenGL. Kart kullanılamazsa işlemci çizer. Iced'in kendi varsayılanlarını kapatın; açık kalırsa programa kullanılmayan sürücüler de girer. `gpu` seçilmezse Iced'in `wgpu` veya `tiny-skia` özelliğini kendiniz açın.

Bilgisayarda iki kart varsa güçlü olan seçilir. Pili korumak için programı `WGPU_POWER_PREF=low` ortam değişkeniyle, işlemciyle çizimi denemek için `ICED_BACKEND=tiny-skia` ile başlatın. İşlemciyle çizimde parçaların gölgesi olmaz.

Dağıtacağınız programı her sistemin kendisinde derleyin. Hızlı ve küçük bir çıktı için uygulamanızın `Cargo.toml` dosyasına bu profili ekleyin ve `cargo build --profile dist` komutunu çalıştırın; program `target/dist` klasöründedir.

```toml
[profile.dist]
inherits = "release"
lto = "thin"
strip = true
```

## Kullanıcının bilgisayar ayarları

`settings` yazı boyutunu ve hareketin azaltılıp azaltılmadığını okur. Yazı boyutunu Iced'in `scale_factor` ayarına, hareket bilgisini `Ui` içindeki `still` alanına verin. Ayarları pencere açılınca ve kullanıcı pencereye dönünce okuyun. macOS yazı boyutunu uygulamalara bildirmez.

Cam zemin için pencereyi `transparent: true` ve `blur: true` ile açın, `glass` işlevinden gelen değeri `ground` içine verin; `window_settings` pencereyi Windows'ta ve macOS'te böyle açar, `AppFrame` değeri kendi `glass` işleviyle alır. `glass` işlevini pencere açılınca, kullanıcı pencereye dönünce ve başka pencereye geçince çağırın; Windows arkada kalan pencerenin camını her seferinde düz renge çevirir. Cam Windows 11 ve macOS'te görünür; Linux'ta, Vulkan olmayan Windows'ta ve kullanıcı saydamlığı kapattıysa zemin opaktır. Linux'ta pencereyi saydam açmayın; ekran kartı kullanılamadığında X11 altında görünmez.

Camın ne kadar örteceğini tema belirler: ana yazı, arkadaki görüntü ne olursa olsun okunacak kadar. Kendi temanız da kendi değerini alır; değeri `Theme::glass_cover` verir. `AppFrame` içinde gezinme panelinin hafifçe saydam, çalışma alanının, ayrıntı panelinin ve alt panelin opak zemini vardır; durum çubuğu pencerenin camında durur. Cam yalnız ana yazı rengini güvenceye alır: durum çubuğundaki yazılar ve çerçevesiz bir sayfanın başlığı gibi doğrudan camda duran yazıları `ui.on_glass(glass)` ile yazın; ikincil yazı orada ana yazının rengini alır. Çerçevenin içindeki sayfada buna gerek yoktur.
