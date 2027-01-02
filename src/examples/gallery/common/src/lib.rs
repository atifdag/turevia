//! Örnek uygulamanın bütün platformlarda ortak bölümü: kullanıcının seçimleri ve üç dilde yazılar.
//! The part of the example app shared by every platform: the user's choices and the texts in three
//! languages.

mod charts;
mod crm;
mod data;
mod form;
mod help;
mod office;
mod prices;
mod quote;
mod record;
mod rules;
mod steps;
mod work;

pub use charts::*;
pub use crm::*;
pub use data::*;
pub use form::*;
pub use help::*;
pub use office::*;
pub use prices::*;
pub use quote::*;
pub use record::*;
pub use rules::*;
pub use steps::*;
pub use work::*;

pub use turevia_audit::History;
pub use turevia_settings::{Changes, Current};

use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_shell::{NoticeLook, NoticePlace, Preferences, Store};
use turevia_theme::{Look, Theme};

/// Uygulamayı kullanan kurumlar. Adlar uydurmadır.
/// The organizations that use the app. The names are made up.
pub const ORGS: [&str; 3] = ["Brook Holding", "Kıyı Lojistik", "Çınar Tekstil"];

/// Seçilebilen diller ve kendi dillerindeki adları.
/// The languages to choose from and their names in their own language.
pub const LANGUAGES: [(Locale, &str); 3] = [
    (Locale::TURKISH, "Türkçe"),
    (Locale::ENGLISH, "English"),
    (Locale::ARABIC, "العربية"),
];

/// Kullanıcının dili, teması ve görünümü.
/// The user's language, theme and look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choices {
    /// Dil.
    /// Language.
    pub locale: Locale,
    /// Tema.
    /// Theme.
    pub theme: Theme,
    /// Açık, koyu veya sistemin seçimi.
    /// Light, dark or the system's choice.
    pub look: Look,
}

impl Choices {
    /// `lang=ar&theme=spring&look=dark` yazısından okur; tanınmayan değer yok sayılır.
    /// Dil yazılmamışsa ortamın dili olan `locale` kullanılır.
    /// Reads from `lang=ar&theme=spring&look=dark`; an unknown value is ignored. If no language is
    /// given, `locale`, the language of the environment, is used.
    #[must_use]
    pub fn read(text: &str, locale: Locale) -> Self {
        let mut choices = Self {
            locale,
            theme: Theme::PLAIN,
            look: Look::System,
        };
        for (key, value) in text.split('&').filter_map(|part| part.split_once('=')) {
            match key {
                "lang" => {
                    if let Some((locale, _)) = LANGUAGES.iter().find(|(one, _)| one.id == value) {
                        choices.locale = *locale;
                    }
                }
                "theme" => {
                    if let Some(theme) = Theme::ALL.into_iter().find(|one| one.id == value) {
                        choices.theme = theme;
                    }
                }
                "look" => choices.look = Look::from_id(value).unwrap_or(choices.look),
                _ => {}
            }
        }
        choices
    }

    /// `read` ile okunan yazı.
    /// The text that `read` reads.
    #[must_use]
    pub fn write(&self) -> String {
        let (lang, theme, look) = (self.locale.id, self.theme.id, self.look.id());
        format!("lang={lang}&theme={theme}&look={look}")
    }

    /// Saklanan seçimleri geri yükler; kullanıcı dil seçmediyse eldeki dil kalır.
    /// Loads back the kept choices; if the user chose no language, the one at hand stays.
    #[must_use]
    pub fn kept(self, store: &dyn Store) -> Self {
        let kept = Preferences::read(store, &Theme::ALL);
        Self {
            locale: kept.locale_or(self.locale),
            theme: kept.theme,
            look: kept.look,
        }
    }

    /// Yeni seçimleri saklar. Dil yalnız değiştirildiyse yazılır; böylece seçmeyen kullanıcı
    /// cihazının dilini izler.
    /// Keeps the new choices. The language is written only if it was changed, so a user who chose
    /// none follows the language of the device.
    pub fn keep(&self, before: &Self, store: &dyn Store) {
        let mut kept = Preferences::read(store, &Theme::ALL);
        if self.locale != before.locale {
            kept.locale = Some(self.locale);
        }
        (kept.theme, kept.look) = (self.theme, self.look);
        kept.write(store);
    }
}

turevia_locale::texts! {
    /// Örnek uygulamanın yazıları.
    /// Texts of the example app.
    #[allow(missing_docs)]
    pub struct GalleryTexts {
        title,
        buttons,
        details_tip,
        disabled,
        pressed,
        wait,
        icons,
        people,
        about,
        form,
        step_work,
        step_send,
        phone,
        phone_help,
        identity,
        password_help,
        password_again,
        passwords_differ,
        birthday,
        city,
        contact,
        meeting,
        wake,
        wage,
        iban,
        years,
        level,
        days,
        languages,
        teams,
        color,
        papers_help,
        news,
        terms,
        saved,
        summary,
        team_design,
        team_sales,
        team_software,
        feedback,
        notice_saved,
        notice_failed,
        notice_later,
        notice_space,
        notice_place,
        place_top_left,
        place_top,
        place_top_right,
        place_bottom_left,
        place_bottom,
        place_bottom_right,
        notice_look,
        look_filled,
        look_outlined,
        look_soft,
        notice_closable,
        offline,
        delete_title,
        delete_text,
        deleted,
        restored,
        edit_title,
        exporting,
        connecting,
        paid,
        pending,
        late,
        draft,
        unread,
        try_crash,
        no_messages_help,
        customers,
        customer_list,
        customer_groups,
        customer_addresses,
        customer_contacts,
        customer_address,
        add_customer,
        name_taken,
        orders,
        total,
        joined,
        state,
        active,
        passive,
        ankara,
        bursa,
        edirne,
        izmir,
        konya,
        mersin,
        edit_customer,
        discard_title,
        discard_text,
        charts,
        than_last_month,
        sales,
        complaints,
        last_year,
        this_year,
        requests,
        support,
        invoice,
        setup,
        other,
        visits,
        website,
        temperature,
        income,
        returns,
        documents,
        large_list,
        backups,
        file_name,
        folder,
        board,
        prices,
        product,
        price,
        stock,
        unit,
        on_sale,
        piece,
        box_unit,
        tea,
        tray,
        kettle,
        parts,
        data,
        frame,
        components,
        screens,
        welcome,
        splash,
        splash_failed,
        refreshed,
        status_product,
        connected,
        look_help,
        theme_help,
        language_help,
        slogan,
        slogan_detail,
        sign_in_failed,
        company_account,
        free_days,
        features,
        demo,
        try_free,
        feature_form,
        feature_data,
        feature_look,
        menus,
        right_click,
        more_about,
        panels,
        work_result,
        panel_help,
        pick_customer_details,
        exported,
        work,
        cards,
        calendar,
        stream,
        chat,
        mail,
        persons,
        cards_slide,
        column_todo,
        column_doing,
        column_done,
        legal,
        computing,
        task_offer,
        task_contract,
        task_server,
        task_training,
        event_fair,
        event_leave,
        event_meeting,
        event_visit,
        event_call,
        sales_team,
        say_time,
        say_slides,
        say_ready,
        say_order,
        say_thanks,
        mail_offer,
        mail_offer_text,
        note_week,
        note_server_text,
        loads,
        load_speed,
        load_speed_help,
        load_fast,
        load_slow,
        load_lost,
        load_table,
        load_page,
        load_work,
        load_failed,
        load_first,
        load_customer,
        load_stream,
        load_report,
        load_report_start,
        load_report_count,
        load_report_failed,
        load_report_done,
        load_connection,
        load_connection_help,
        load_connect,
        load_connected,
        board_tab,
        panel_page,
        list,
        owner,
        due,
        board_view,
        priority,
        task,
        task_number,
        add_task,
        edit_task,
        task_count,
        assignees,
        column_review,
        comments,
        write_comment,
        task_prices,
        task_report,
        task_site,
        task_invoice,
        task_backup,
        label_finance,
        work_draft,
        work_ask,
        work_check,
        work_share,
        comment_ready,
        comment_fine,
        did_approve,
        did_attach,
        did_comment,
        did_change,
        did_join,
        did_fail,
        stream_changes,
        profile,
        profile_job,
        profile_since,
        profile_about,
        profile_company_name,
        profile_zone,
        profile_zone_name,
        profile_skills,
        skill_deal,
        skill_slides,
        skill_plan,
        write_message,
        follow,
        unfollow,
        followers,
        following,
        posts,
        post_new,
        post_share,
        post_shared,
        post_like,
        post_unlike,
        post_walk,
        post_walk_picture,
        post_fair,
        post_come,
        post_again,
        post_nice,
        crm,
        crm_summary,
        leads,
        deals,
        meetings,
        campaigns,
        company,
        source,
        advice,
        lead_open,
        lead_won,
        lead_lost,
        make_won,
        make_lost,
        reopen,
        lead_moved,
        deal,
        stage,
        stage_first,
        stage_offer,
        stage_talk,
        stage_won,
        open_deals,
        open_total,
        won_total,
        stage_totals,
        deal_hotel,
        deal_move,
        deal_kitchen,
        deal_office,
        deal_care,
        deal_tea,
        deal_lesson,
        order_number,
        order_date,
        on_road,
        delivered,
        past,
        event_show,
        campaign,
        channel,
        sms,
        sent,
        opened,
        open_rate,
        planned,
        results,
        new_customers,
        campaign_sale,
        campaign_back,
        campaign_news,
        campaign_fair,
        did_call,
        did_visit,
        did_sign,
        order_total,
        order_chart,
        order_list,
        flows,
        new_flow,
        flow_paper,
        flow_file,
        flow_file_help,
        flow_title,
        flow_ready,
        flow_offer,
        flow_contract,
        flow_invoice,
        flow_author,
        flow_waits,
        flow_approved,
        flow_returned,
        flow_begin,
        flow_again,
        flow_empty_step,
        flow_begun,
        approve,
        reject,
        reject_title,
        reject_reason,
        reject_help,
        paper_care,
        paper_move,
        paper_bill,
        paper_lesson,
        paper_reason,
        did_start,
        did_pass,
        did_return,
        paper_past,
        tools,
        code,
        console,
        console_help,
        console_unknown,
        server_log,
        add_line,
        log_start,
        log_read,
        log_slow,
        log_failed,
        help,
        quote,
        write_us,
        first_steps,
        first_steps_customer,
        first_steps_customer_text,
        first_steps_prices,
        first_steps_prices_text,
        first_steps_quote,
        first_steps_quote_text,
        open_page,
        help_records,
        help_account,
        ask_undo,
        ask_undo_answer,
        ask_export,
        ask_export_answer,
        ask_language,
        ask_language_answer,
        ask_password,
        ask_password_answer,
        ask_dark,
        ask_dark_answer,
        help_none,
        help_more,
        help_more_text,
        topic,
        topic_question,
        topic_problem,
        topic_idea,
        message,
        agree,
        message_sent,
        quantity,
        subtotal,
        tax,
        grand_total,
        no_lines,
        quote_line,
        basket,
        tax_included,
        items,
        org_settings,
        entry_steps,
        rule_due,
        rule_due_help,
        rule_currency,
        rule_prefix,
        rule_prefix_help,
        rule_remind,
        rule_remind_help,
        rule_password,
    }
    "tr" = "texts/tr.ftl",
    "en" = "texts/en.ftl",
    "ar" = "texts/ar.ftl",
}

/// Temaların adları, `Theme::ALL` sırasıyla.
/// Names of the themes, in the order of `Theme::ALL`.
#[must_use]
pub fn themes(locale: &Locale) -> Vec<(Theme, String)> {
    let words = Words::of(locale);
    let names = [
        words.plain,
        "Turevia",
        words.spring,
        words.summer,
        words.autumn,
        words.winter,
    ];
    Theme::ALL
        .into_iter()
        .zip(names.map(str::to_owned))
        .collect()
}

/// Görünümlerin adları, `Look::ALL` sırasıyla.
/// Names of the looks, in the order of `Look::ALL`.
#[must_use]
pub fn looks(locale: &Locale) -> Vec<(Look, String)> {
    let words = Words::of(locale);
    let names = [words.system, words.light, words.dark];
    Look::ALL
        .into_iter()
        .zip(names.map(str::to_owned))
        .collect()
}

/// Bildirimlerin yerlerinin adları.
/// Names of the places of the notices.
#[must_use]
pub fn notice_places(locale: &Locale) -> Vec<(NoticePlace, String)> {
    let texts = GalleryTexts::of(locale);
    let names = [
        texts.place_top_left,
        texts.place_top,
        texts.place_top_right,
        texts.place_bottom_left,
        texts.place_bottom,
        texts.place_bottom_right,
    ];
    let names = names.map(str::to_owned);
    NoticePlace::ALL.into_iter().zip(names).collect()
}

/// Bildirimin görünüşlerinin adları.
/// Names of the looks of a notice.
#[must_use]
pub fn notice_looks(locale: &Locale) -> Vec<(NoticeLook, String)> {
    let texts = GalleryTexts::of(locale);
    let names = [texts.look_filled, texts.look_outlined, texts.look_soft];
    let names = names.map(str::to_owned);
    NoticeLook::ALL.into_iter().zip(names).collect()
}

/// Uydurma kişiler: adı ve tutarı, iki kesir basamağıyla.
/// Made-up people: name and amount, with two decimal places.
pub const PEOPLE: [(&str, i64); 4] = [
    ("Işık Yağmur", 123_450),
    ("Ada Brook", 98_700),
    ("محمد علي", 4_500),
    ("Çağrı Öz", 1_000_000),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: adresteki dil, tema ve görünümün geri okunması. Niçin: adresi herkes yazabilir;
    /// tanınmayan değer sayfaya girmemelidir. Nasıl: geçerli seçim yazılıp okunur, sonra içinde
    /// HTML olan bozuk bir adres verilir.
    /// What: the language, the theme and the look are read back from the address. Why: anybody can
    /// write an address, and an unknown value must not enter the page. How: a valid choice is
    /// written and read, then a broken address with HTML in it is given.
    #[test]
    fn choices_are_read_back_and_unknown_ones_are_ignored() {
        let read = |text: &str| Choices::read(text, Locale::ENGLISH);
        let choices = read("lang=ar&theme=autumn&look=dark");
        assert_eq!(choices.locale, Locale::ARABIC);
        assert_eq!(read(&choices.write()), choices);
        assert_eq!(read("lang=xx&theme=\"><b>&look"), read(""));
    }
}
