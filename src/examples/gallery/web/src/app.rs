//! Örnek uygulamanın çerçevesi: üst çubuk, gezinme menüsü, sayfalar ve durum çubuğu.
//! The frame of the example app: the top bar, the navigation menu, the pages and the status bar.

use gallery_common::{Choices, GalleryTexts, LANGUAGES, ORGS, looks, themes};
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::shell::{Command, NavItem};
use turevia::theme::{Icon, Look, Tone};
use turevia::web::{
    AboutCard, AppFrame, Avatar, Badge, LanguageMenu, LookMenu, MenuButton, MenuItem, Notice,
    PageHeader, Segments, SettingRow, SettingsCard, Tabs, text, use_locale, use_notices,
};

use crate::{
    board, charts, crm, data, documents, flows, frame, help, loads, office, outside, parts, prices,
    profile, quote, rules, sample, steps, work,
};

/// Uygulamanın sayfaları; ilki adres boşken açılır.
/// The pages of the app; the first one opens when the address is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Özet panosu ve grafikler.
    /// The summary board and the charts.
    Overview,
    /// Düğmeler ve geri bildirim.
    /// Buttons and feedback.
    Parts,
    /// Form.
    /// The form.
    Form,
    /// Tablolar ve belgeler.
    /// Tables and documents.
    Data,
    /// Menüler, sekmeler ve paneller.
    /// Menus, tabs and panels.
    Frame,
    /// Yavaş ve kopuk bağlantıda görünenler.
    /// What is seen on a slow or lost connection.
    Loads,
    /// İş panosu, takvim ve akış.
    /// The task board, the calendar and the timeline.
    Work,
    /// Sohbet.
    /// The chat.
    Chat,
    /// E-posta.
    /// Email.
    Mail,
    /// Notlar.
    /// Notes.
    Notes,
    /// Belge akışları.
    /// The document flows.
    Flows,
    /// Belge ekleyip akış başlatma.
    /// Adding a document and starting a flow.
    NewFlow,
    /// Profil.
    /// The profile.
    Profile,
    /// Yardım.
    /// Help.
    Help,
    /// Bize yazın.
    /// Writing to us.
    WriteUs,
    /// Müşteriler, siparişleri ve özeti.
    /// The customers, their orders and the summary.
    Clients,
    /// Müşteri adayları.
    /// The leads.
    Leads,
    /// Fırsatlar.
    /// The deals.
    Deals,
    /// Satış teklifi.
    /// The sales quote.
    Quote,
    /// Müşteri görüşmeleri.
    /// The meetings with customers.
    Meetings,
    /// Kampanyalar.
    /// The campaigns.
    Campaigns,
    /// Ayarlar.
    /// Settings.
    Settings,
    /// Tanıtım sayfası.
    /// The welcome page.
    Welcome,
    /// Giriş.
    /// Signing in.
    SignIn,
    /// Kayıt.
    /// Signing up.
    SignUp,
    /// Parola yenileme.
    /// Resetting the password.
    Reset,
    /// Açılış ekranı.
    /// The splash screen.
    Splash,
}

impl Page {
    const ALL: [Self; 27] = [
        Self::Overview,
        Self::Parts,
        Self::Form,
        Self::Data,
        Self::Frame,
        Self::Loads,
        Self::Work,
        Self::Chat,
        Self::Mail,
        Self::Notes,
        Self::Flows,
        Self::NewFlow,
        Self::Profile,
        Self::Help,
        Self::WriteUs,
        Self::Clients,
        Self::Leads,
        Self::Deals,
        Self::Quote,
        Self::Meetings,
        Self::Campaigns,
        Self::Settings,
        Self::Welcome,
        Self::SignIn,
        Self::SignUp,
        Self::Reset,
        Self::Splash,
    ];

    const fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Parts => "parts",
            Self::Form => "form",
            Self::Data => "data",
            Self::Frame => "frame",
            Self::Loads => "loads",
            Self::Work => "work",
            Self::Chat => "chat",
            Self::Mail => "mail",
            Self::Notes => "notes",
            Self::Flows => "flows",
            Self::NewFlow => "new-flow",
            Self::Profile => "profile",
            Self::Help => "help",
            Self::WriteUs => "write-us",
            Self::Clients => "clients",
            Self::Leads => "leads",
            Self::Deals => "deals",
            Self::Quote => "quote",
            Self::Meetings => "meetings",
            Self::Campaigns => "campaigns",
            Self::Settings => "settings",
            Self::Welcome => "welcome",
            Self::SignIn => "sign-in",
            Self::SignUp => "sign-up",
            Self::Reset => "reset",
            Self::Splash => "splash",
        }
    }

    const fn icon(self) -> Icon {
        match self {
            Self::Settings => Icon::Settings,
            _ => Icon::Home,
        }
    }

    fn label(self, texts: &GalleryTexts, words: &Words) -> &'static str {
        match self {
            Self::Overview => texts.board,
            Self::Parts => texts.parts,
            Self::Form => texts.form,
            Self::Data => texts.data,
            Self::Frame => texts.frame,
            Self::Loads => texts.loads,
            Self::Work => texts.work,
            Self::Chat => texts.chat,
            Self::Mail => texts.mail,
            Self::Notes => words.notes,
            Self::Flows => texts.flows,
            Self::NewFlow => texts.new_flow,
            Self::Profile => texts.profile,
            Self::Help => texts.help,
            Self::WriteUs => texts.write_us,
            Self::Clients => texts.customers,
            Self::Leads => texts.leads,
            Self::Deals => texts.deals,
            Self::Quote => texts.quote,
            Self::Meetings => texts.meetings,
            Self::Campaigns => texts.campaigns,
            Self::Settings => words.settings,
            Self::Welcome => texts.welcome,
            Self::SignIn => words.sign_in,
            Self::SignUp => words.sign_up,
            Self::Reset => words.reset_password,
            Self::Splash => texts.splash,
        }
    }

    /// Adresteki `page=form` bölümünden okur.
    /// Reads from the `page=form` part of the address.
    #[must_use]
    pub fn read(query: &str) -> Self {
        let id = query.split('&').find_map(|part| part.strip_prefix("page="));
        let found = Self::ALL.into_iter().find(|page| Some(page.id()) == id);
        found.unwrap_or(Self::Overview)
    }

    /// Sayfanın, seçimleri de taşıyan adresi.
    /// The address of the page, which also carries the choices.
    #[must_use]
    pub fn address(self, choices: &Choices) -> String {
        format!("?page={}&{}", self.id(), choices.write())
    }
}

/// Örnek uygulamanın çizimi; ürün logosu yerine geçer.
/// The drawing of the example app; it stands in for a product logo.
pub fn logo() -> AnyView {
    view! {
        <svg
            viewBox="0 0 32 32"
            aria-hidden="true"
            inner_html="<rect width='32' height='32' rx='8' fill='var(--tv-accent)'/>\
                <path d='M9 11h14M16 11v11' fill='none' stroke='var(--tv-on-accent)' \
                stroke-width='3.5' stroke-linecap='round'/>"
        ></svg>
    }
    .into_any()
}

/// Seçimi değiştiren iş.
/// The work that changes the choices.
pub type Change = Callback<Choices>;

/// Dil ve görünüm düğmeleri; uygulamada da uygulamanın dışındaki sayfalarda da aynıdır.
/// The language and look buttons; the same in the app and on the pages outside it.
#[component]
pub fn ChoiceButtons(choices: RwSignal<Choices>, change: Change) -> impl IntoView {
    let set = move |edit: &dyn Fn(&mut Choices)| {
        let mut now = choices.get_untracked();
        edit(&mut now);
        change.run(now);
    };
    let languages = LANGUAGES.map(|(locale, name)| (locale, name.to_owned()));
    view! {
        <LanguageMenu
            languages=languages.to_vec()
            on_language=move |locale| set(&|now| now.locale = locale)
        />
        <LookMenu
            look=Signal::derive(move || choices.get().look)
            on_look=move |look| set(&|now| now.look = look)
            themes=Signal::derive(move || themes(&choices.get().locale))
            theme=Signal::derive(move || choices.get().theme)
            on_theme=move |theme| set(&|now| now.theme = theme)
        />
    }
}

/// Uygulamanın bütünü.
/// The whole app.
#[component]
pub fn App(
    page: RwSignal<Page>,
    choices: RwSignal<Choices>,
    change: Change,
    go: Callback<Page>,
) -> impl IntoView {
    let notices = use_notices();
    let places = move |pages: &[Page]| {
        let choices = choices.get();
        let (texts, words) = (
            GalleryTexts::of(&choices.locale),
            Words::of(&choices.locale),
        );
        let place = |page: &Page| NavItem::new(page.address(&choices), page.label(texts, words));
        pages.iter().map(place).collect::<Vec<_>>()
    };
    let items = Signal::derive(move || {
        let texts = GalleryTexts::of(&choices.get().locale);
        let parts = [
            Page::Parts,
            Page::Form,
            Page::Data,
            Page::Frame,
            Page::Loads,
        ];
        let screens = [
            Page::Work,
            Page::Chat,
            Page::Mail,
            Page::Notes,
            Page::Flows,
            Page::NewFlow,
            Page::Profile,
            Page::Help,
            Page::WriteUs,
            Page::Welcome,
            Page::SignIn,
            Page::SignUp,
            Page::Reset,
            Page::Splash,
        ];
        let relations = [
            Page::Clients,
            Page::Leads,
            Page::Deals,
            Page::Quote,
            Page::Meetings,
            Page::Campaigns,
        ];
        let mut items = places(&[Page::Overview]);
        items.push(NavItem::section(
            "components",
            texts.components,
            places(&parts),
        ));
        items.push(NavItem::section("screens", texts.screens, places(&screens)));
        items.push(NavItem::section("crm", texts.crm, places(&relations)));
        items
    });
    let pinned = Signal::derive(move || places(&[Page::Settings]));
    let icon = |id: String| match id.as_str() {
        "components" => Icon::Columns,
        "screens" => Icon::File,
        "crm" => Icon::User,
        id => Page::read(id.trim_start_matches('?')).icon(),
    };
    let commands = Signal::derive(move || {
        let looks = looks(&choices.get().locale);
        let words = Words::of(&choices.get().locale);
        let command =
            |(look, name): (Look, String)| Command::new(look.id(), name).group(words.look);
        looks.into_iter().map(command).collect::<Vec<_>>()
    });
    let run = move |id: String| {
        if let Some(look) = Look::from_id(&id) {
            change.run(Choices {
                look,
                ..choices.get_untracked()
            });
        }
    };
    let locale = use_locale();
    let person = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let texts = GalleryTexts::of(&locale.get());
        let profile = move || go.run(Page::Profile);
        let settings = move || go.run(Page::Settings);
        let out = move || go.run(Page::SignIn);
        vec![
            MenuItem::heading("Ada Brook").detail("ada@example.com"),
            MenuItem::new(texts.profile, profile)
                .icon(Icon::User)
                .separated(),
            MenuItem::new(words.settings, settings).icon(Icon::Settings),
            MenuItem::new(words.sign_out, out)
                .icon(Icon::SignOut)
                .separated(),
        ]
    });
    let tools = move || {
        view! {
            <ChoiceButtons choices change />
            <MenuButton
                label="Ada Brook"
                items=person
                face=|| view! { <Avatar name="Ada Brook" picture=gallery_common::person("Ada Brook").picture.unwrap_or_default() /> }
            />
        }
    };
    let refresh = move || {
        let locale = locale.get_untracked();
        notices.show(Notice::success(GalleryTexts::of(&locale).refreshed));
    };
    let status = move || {
        view! {
            <span dir="auto">{text(|t: &GalleryTexts| t.status_product)}</span>
            <button type="button" class="link" on:click=move |_| refresh()>
                {text(|w: &Words| w.refresh)}
            </button>
            <Badge label=text(|t: &GalleryTexts| t.connected) tone=Tone::Success />
        }
    };
    let store = flows::Store::new();
    let customers = data::Shown::new();
    let inside = move || match page.get() {
        Page::Parts => tabbed(
            "parts",
            |t| t.parts,
            vec![
                (|t| t.buttons, view! { <parts::Buttons /> }.into_any()),
                (|t| t.feedback, view! { <parts::Feedback /> }.into_any()),
                (|t| t.icons, view! { <parts::Icons /> }.into_any()),
                (|t| t.people, view! { <parts::PeopleParts /> }.into_any()),
            ],
        ),
        Page::Form => view! { <sample::SampleForm /> }.into_any(),
        Page::Data => tabbed_at(
            customers.tab,
            "data",
            |t| t.data,
            vec![
                (
                    |t| t.customers,
                    view! { <data::Customers all=customers.all table=customers.table /> }
                        .into_any(),
                ),
                (|t| t.prices, view! { <prices::Prices /> }.into_any()),
                (
                    |t| t.documents,
                    view! { <documents::Documents /> }.into_any(),
                ),
                (|t| t.large_list, view! { <data::LargeList /> }.into_any()),
                (
                    |t| t.stream_changes,
                    view! { <rules::ChangeHistory /> }.into_any(),
                ),
                (|t| t.org_settings, view! { <rules::OrgRules /> }.into_any()),
                (
                    |t| t.entry_steps,
                    view! { <steps::EntrySteps /> }.into_any(),
                ),
            ],
        ),
        Page::Frame => tabbed(
            "frame",
            |t| t.frame,
            vec![
                (|t| t.menus, view! { <frame::Menus /> }.into_any()),
                (|t| t.panels, view! { <frame::Panels /> }.into_any()),
            ],
        ),
        Page::Loads => view! { <loads::Loads /> }.into_any(),
        Page::Work => view! { <work::Work /> }.into_any(),
        Page::Chat => view! { <office::Chats /> }.into_any(),
        Page::Mail => view! { <office::Mails /> }.into_any(),
        Page::Notes => view! { <office::Notes /> }.into_any(),
        Page::Flows => view! { <flows::Flows store go /> }.into_any(),
        Page::NewFlow => view! { <flows::NewFlow store go /> }.into_any(),
        Page::Profile => view! { <profile::Profile go /> }.into_any(),
        Page::Help => view! { <help::Help go /> }.into_any(),
        Page::WriteUs => view! { <help::WriteUs /> }.into_any(),
        Page::Quote => view! { <quote::Quote /> }.into_any(),
        Page::Clients => {
            let orders = view! { <div class="client-orders"><crm::Orders /></div> }.into_any();
            let tabs = tabbed(
                "clients",
                |t| t.customers,
                vec![
                    (|t| t.customers, view! { <data::CustomerTabs /> }.into_any()),
                    (|t| t.order_list, orders),
                    (|t| t.crm_summary, view! { <crm::Summary /> }.into_any()),
                ],
            );
            view! { <div class="client-workspace">{tabs}</div> }.into_any()
        }
        Page::Leads => view! { <crm::Leads /> }.into_any(),
        Page::Deals => {
            let board = crm::deal_board();
            tabbed(
                "deals",
                |t| t.deals,
                vec![
                    (|t| t.cards, view! { <crm::DealCards board /> }.into_any()),
                    (|t| t.list, view! { <crm::DealList board /> }.into_any()),
                    (
                        |t| t.crm_summary,
                        view! { <crm::DealSummary board /> }.into_any(),
                    ),
                ],
            )
        }
        Page::Meetings => tabbed(
            "meetings",
            |t| t.meetings,
            vec![
                (|t| t.calendar, view! { <crm::Meetings /> }.into_any()),
                (|t| t.past, view! { <crm::Past /> }.into_any()),
            ],
        ),
        Page::Campaigns => tabbed(
            "campaigns",
            |t| t.campaigns,
            vec![
                (|t| t.list, view! { <crm::CampaignList /> }.into_any()),
                (|t| t.results, view! { <crm::Results /> }.into_any()),
            ],
        ),
        Page::Settings => view! { <Settings choices change /> }.into_any(),
        _ => tabbed(
            "overview",
            |t| t.board,
            vec![
                (|t| t.board_tab, view! { <board::Overview /> }.into_any()),
                (|t| t.charts, view! { <charts::Charts /> }.into_any()),
            ],
        ),
    };
    let title = Signal::derive(move || {
        let locale = locale.get();
        let label = page
            .get()
            .label(GalleryTexts::of(&locale), Words::of(&locale));
        label.to_owned()
    });
    // Müşteri tablosu açıkken seçili kaydın bilgileri ve listenin sonucu çerçevenin panellerindedir.
    // While the customer table is open, the information of the chosen record and the result of the
    // list are in the panes of the frame.
    let with_customers = move || page.get() == Page::Data && customers.tab.get() == 0;
    let org = RwSignal::new(0);
    let organizations = Signal::derive(move || {
        let rows = ORGS
            .into_iter()
            .enumerate()
            .map(|(at, name)| MenuItem::new(name, move || org.set(at)).checked(org.get() == at));
        rows.collect::<Vec<_>>()
    });
    let switcher = move || {
        let label = Signal::derive(move || ORGS[org.get()].to_owned());
        view! { <MenuButton label icon=Icon::Building items=organizations /> }
    };
    let app = move || {
        view! {
            <AppFrame
                name=text(|t: &GalleryTexts| t.title)
                logo
                items
                pinned
                icon
                current=Signal::derive(move || page.get().address(&choices.get()))
                on_go=move |id: String| go.run(Page::read(id.trim_start_matches('?')))
                commands
                on_command=run
                switcher
                tools
                status
                details=Signal::derive(move || with_customers().then(|| customers.details()))
                bottom=Signal::derive(move || with_customers().then(|| customers.result()))
                remember="turevia-gallery-menu"
            >
                <PageHeader title />
                <div class="stack">{inside}</div>
            </AppFrame>
        }
        .into_any()
    };
    let is_outside = Memo::new(move |_| {
        let page = page.get();
        matches!(
            page,
            Page::Welcome | Page::SignIn | Page::SignUp | Page::Reset | Page::Splash
        )
    });
    move || {
        if is_outside.get() {
            view! { <outside::Outside page choices change go /> }.into_any()
        } else {
            app()
        }
    }
}

/// Ayarlar sayfası: seçimler ve hakkında bölümü.
/// The settings page: the choices and the about part.
#[component]
fn Settings(choices: RwSignal<Choices>, change: Change) -> impl IntoView {
    let about = RwSignal::new(false);
    let tabs = Signal::derive(move || {
        let words = Words::of(&choices.get().locale);
        vec![
            (false, words.general.to_owned()),
            (true, words.about.to_owned()),
        ]
    });
    let languages = LANGUAGES
        .map(|(locale, name)| (locale, name.to_owned()))
        .to_vec();
    let general = move || {
        let languages = languages.clone();
        view! {
            <SettingsCard>
                <SettingRow
                    label=text(|w: &Words| w.look)
                    help=text(|t: &GalleryTexts| t.look_help)
                >
                    <Segments
                        name="look"
                        label=text(|w: &Words| w.look)
                        options=Signal::derive(move || looks(&choices.get().locale))
                        selected=Signal::derive(move || choices.get().look)
                        on_select=move |look| {
                            change.run(Choices { look, ..choices.get_untracked() });
                        }
                    />
                </SettingRow>
                <SettingRow
                    label=text(|w: &Words| w.theme)
                    help=text(|t: &GalleryTexts| t.theme_help)
                >
                    <Segments
                        name="theme"
                        label=text(|w: &Words| w.theme)
                        options=Signal::derive(move || themes(&choices.get().locale))
                        selected=Signal::derive(move || choices.get().theme)
                        on_select=move |theme| {
                            change.run(Choices { theme, ..choices.get_untracked() });
                        }
                    />
                </SettingRow>
                <SettingRow
                    label=text(|w: &Words| w.language)
                    help=text(|t: &GalleryTexts| t.language_help)
                >
                    <Segments
                        name="language"
                        label=text(|w: &Words| w.language)
                        options=languages
                        selected=Signal::derive(move || choices.get().locale)
                        on_select=move |locale| {
                            change.run(Choices { locale, ..choices.get_untracked() });
                        }
                    />
                </SettingRow>
            </SettingsCard>
        }
    };
    view! {
        <Tabs
            id="settings"
            label=text(|w: &Words| w.settings)
            options=tabs
            selected=about
            on_select=move |chosen| about.set(chosen)
        >
            {move || {
                if about.get() {
                    view! {
                        <AboutCard
                            name=text(|t: &GalleryTexts| t.title)
                            version=env!("CARGO_PKG_VERSION")
                            logo
                            copyright="© 2026 Atıf DAĞ"
                            licenses=vec![
                                (
                                    "Turevia, MIT".to_owned(),
                                    include_str!("../../../../../LICENSE-MIT").to_owned(),
                                ),
                            ]
                        />
                    }
                        .into_any()
                } else {
                    general().into_any()
                }
            }}
        </Tabs>
    }
}

type Name = fn(&GalleryTexts) -> &'static str;

/// Bölümleri sekmelere ayrılmış sayfa. Öteki sekmeler sayfada gizli kalır; yarım kalan değişiklik
/// ve seçim, sekme değişince kaybolmaz.
/// A page whose parts are divided into tabs. The other tabs stay hidden on the page; a half-done
/// change and a selection are not lost when the tab changes.
pub(super) fn tabbed(id: &'static str, label: Name, parts: Vec<(Name, AnyView)>) -> AnyView {
    tabbed_at(RwSignal::new(0), id, label, parts)
}

/// Açık sekmesi dışarıdan da bilinen sayfa.
/// A page whose open tab is known from outside too.
fn tabbed_at(
    tab: RwSignal<usize>,
    id: &'static str,
    label: Name,
    parts: Vec<(Name, AnyView)>,
) -> AnyView {
    let locale = use_locale();
    let (names, parts): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
    let options = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let names = names.iter().map(|name| name(texts).to_owned());
        names.enumerate().collect::<Vec<_>>()
    });
    let part = |(index, inside): (usize, AnyView)| {
        view! {
            <div class="stack" hidden=move || tab.get() != index>
                {inside}
            </div>
        }
    };
    let parts = parts.into_iter().enumerate().map(part).collect_view();
    view! {
        <Tabs id label=text(label) options selected=tab on_select=move |index| tab.set(index)>
            {parts}
        </Tabs>
    }
    .into_any()
}
