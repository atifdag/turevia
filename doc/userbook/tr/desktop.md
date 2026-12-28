# Masaüstü parçaları

Masaüstü parçaları Iced ile yazılmıştır; Windows, macOS ve Linux'ta çalışır.

```toml
[dependencies]
iced = "0.14"
turevia = { git = "https://github.com/atifdag/turevia", features = ["desktop", "fonts"] }
```

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use turevia::desktop::{self, Button, Reader, Ui};
use turevia::fonts;
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Icon, Theme};

struct Texts {
    title: &'static str,
    save: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts { title: "Kayıt", save: "Kaydet" },
        "ar" => Texts { title: "التسجيل", save: "حفظ" },
        _ => Texts { title: "Record", save: "Save" },
    }
}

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
        .title(|_: &App, _| texts(ui().locale).title.to_owned())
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
        let texts = texts(ui.locale);
        let save = Button::new(&ui, texts.save)
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            .busy(self.saving)
            .on_press(Message::Save);
        let content = ui.ground(false, ui.card(save));
        self.reader.screen(texts.title, 1.0, content)
    }
}
```

- `Ui` temayı, koyu veya açık görünümü ve dili taşır; her parça onu alır. Dil, işletim sisteminin dilidir; o dil hazır değilse İngilizce kullanılır. Başka dil için `locale` alanını değiştirin.
- `Kaydet` gibi etiketleri uygulama verir, kütüphane çevirmez. Yazılarınızı örnekteki gibi seçili dilden alın; böylece etiketler de arayüzün dilinde görünür.
- Yazı tipini uygulama yükler. Kendi yazı tipinizi yüklüyorsanız temanın `font` alanına adını yazın.

## Klavye ve ekran okuyucu

Iced, Tab ile gezinmeyi ve ekran okuyucuyu kendisi desteklemez. Yukarıdaki örnek ikisini de açar:

1. Pencereyi gizli açın, `Reader::attach` bitince gösterin. Windows'ta görünen pencere artık bağlanamaz.
2. Ekranın tamamını `Reader::screen` ile sarın. İkinci değer, Iced'e verdiğiniz `scale_factor` değeridir.
3. `Reader::requests` ve `tabs` aboneliklerini açın. `tabs` ile gelen değeri `tab` işlevine verin.

Her pencerenin kendi `Reader` değeri olur. Kendi çizdiğiniz öğeyi `Part` ile sarın: türünü ve adını ekran okuyucu okur, `keys` ona klavye odağı verir, `tip` ipucu ekler.

## Düğme ve seçenek

```rust
use iced::Element;
use turevia::desktop::{Button, Segments, Ui};
use turevia::locale::Locale;
use turevia::theme::{Icon, Look};

struct Texts {
    look: &'static str,
    looks: [&'static str; 3],
    delete: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts {
            look: "Görünüm",
            looks: ["Sistem", "Açık", "Koyu"],
            delete: "Sil",
        },
        "ar" => Texts {
            look: "المظهر",
            looks: ["النظام", "فاتح", "داكن"],
            delete: "حذف",
        },
        _ => Texts {
            look: "Look",
            looks: ["System", "Light", "Dark"],
            delete: "Delete",
        },
    }
}

#[derive(Clone)]
enum Message {
    Look(Look),
    Delete,
}

fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let texts = texts(ui.locale);
    let options = Look::ALL.into_iter().zip(texts.looks.map(str::to_owned));
    ui.row(vec![
        Segments::new(ui, texts.look, options, &look, Message::Look).into(),
        Button::only_icon(ui, Icon::Delete, texts.delete)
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

## Kullanıcının bilgisayar ayarları

`settings` yazı boyutunu ve hareketin azaltılıp azaltılmadığını okur. Yazı boyutunu Iced'in `scale_factor` ayarına, hareket bilgisini `Ui` içindeki `still` alanına verin. Ayarları pencere açılınca ve kullanıcı pencereye dönünce okuyun. macOS yazı boyutunu uygulamalara bildirmez.

Cam zemin için pencereyi `transparent: true` ve `blur: true` ile açın, `glass` işlevinden gelen değeri `ground` içine verin. Cam Windows 11 ve macOS'te görünür; Linux'ta ve kullanıcı saydamlığı kapattıysa zemin opaktır.
