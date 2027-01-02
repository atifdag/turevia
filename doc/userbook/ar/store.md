# التفضيلات والمسودات

تعود لغة المستخدم ومظهره وترتيب الجداول واللوحات والنموذج الذي لم يكتمل عند الفتح التالي. تُحفظ السجلات بأسماء قصيرة في مكان حفظ. أنت تقرر ما يُحفظ؛ فالترتيب أو النموذج الذي لا تعطيه اسمًا لا يُحفظ.

## مكان الحفظ

| المنصة | مكان الحفظ الجاهز |
| --- | --- |
| الويب | التخزين الدائم في المتصفح (`BrowserStore`) |
| سطح المكتب | ملف لكل سجل في مجلد إعدادات المستخدم (`FileStore`) |
| Android | مخزن إعدادات التطبيق (`TureviaPhoneStore`) |
| iPhone | مخزن إعدادات التطبيق (`TureviaPhoneStore`) |

إذا تعذر الحفظ فلا يتوقف التطبيق؛ يبقى الاختيار حتى إغلاق التطبيق ثم يعود الافتراضي عند الفتح التالي. وتُهمل اللغة أو السمة التي لم تعد تقدمها.

## الويب

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form, Values};
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Theme};
use turevia::web::{
    Actions, Button, FormField, FormView, LookMenu, ThemeRoot, browser_locale, use_preferences,
};

#[component]
fn App() -> impl IntoView {
    // يبدأ بالاختيار المحفوظ، ويُحفظ تلقائيًا عندما يغيّره المستخدم.
    let chosen = use_preferences([Theme::PLAIN, Theme::SPRING]);
    let form = RwSignal::new(Form::new(Locale::ARABIC, [Field::text("name").required()]));
    // إذا نجح الحفظ تُحذف المسودة تلقائيًا.
    let save = move |_: Values| form.update(|form| form.finish(true));
    // أسماء السمات كما سيراها المستخدم.
    let themes = vec![
        (Theme::PLAIN, "بسيط".to_owned()),
        (Theme::SPRING, "الربيع".to_owned()),
    ];
    view! {
        <ThemeRoot
            theme=Signal::derive(move || chosen.get().theme)
            look=Signal::derive(move || chosen.get().look)
            // إذا لم تُختر لغة تُستخدم لغة المتصفح.
            locale=Signal::derive(move || chosen.get().locale_or(browser_locale()))
        >
            // المظهر المختار من القائمة يذهب إلى الشاشة وإلى مكان الحفظ معًا.
            <LookMenu
                look=Signal::derive(move || chosen.get().look)
                on_look=move |look| chosen.update(|now| now.look = look)
                themes
                theme=Signal::derive(move || chosen.get().theme)
                on_theme=move |theme| chosen.update(|now| now.theme = theme)
            />
            // `draft` هو الاسم الذي يُحفظ به النموذج؛ ويُسأل المستخدم عن النموذج غير المكتمل في المرة التالية.
            <FormView id="order" form draft="order" on_submit=save>
                <FormField name="name" label="الاسم" />
                <Actions>
                    <Button label="حفظ" kind=ButtonKind::Primary submit=true />
                </Actions>
            </FormView>
        </ThemeRoot>
    }
}
```

- للجدول واللوحة والقائمة أعطِ الخاصية `remember` اسمًا قصيرًا: `<TableView remember="customers" … />`.
- إذا كان الخادم يرسم الصفحة فإنها تأتي أولًا بالمظهر الافتراضي، ثم يُطبَّق الاختيار المحفوظ عندما تصبح الصفحة جاهزة.

## سطح المكتب

```rust
use iced::Task;
use turevia::data::Table;
use turevia::desktop::{FileStore, FormEvent};
use turevia::form::Form;
use turevia::shell::{Preferences, Store};
use turevia::theme::Theme;

struct App {
    store: FileStore,
    chosen: Preferences,
    table: Table,
    form: Form,
}

impl App {
    fn open(mut table: Table, mut form: Form) -> Self {
        // يُنشأ مجلد باسم `my-app` في مجلد إعدادات المستخدم. لا تغيّر هذا الاسم لاحقًا.
        let store = FileStore::new("my-app");
        // يُعاد ترتيب الجدول المحفوظ؛ وإذا لم يوجد سجل يبقى الجدول كما هو.
        if let Some(layout) = store.read("customers") {
            table.set_layout(&layout);
        }
        // تُعرض المسودة المتبقية على النموذج، ولا تُكتب في الحقول قبل أن يقرر المستخدم.
        form.offer_draft(store.read_draft("order").as_deref());
        // اللغة والسمة والمظهر المحفوظة؛ اكتبها بواسطة `write` عندما يغيّرها المستخدم.
        let chosen = Preferences::read(&store, &Theme::ALL);
        Self { store, chosen, table, form }
    }

    // يُستدعى بعد كل حدث؛ والسجل الذي لم يتغير لا يُكتب من جديد.
    fn keep(&self) {
        self.chosen.write(&self.store);
        self.store.write("customers", Some(&self.table.layout()));
        // مسودة النموذج المحفوظ فارغة، فيُحذف السجل.
        self.store.write_draft("order", self.form.draft().as_deref());
    }

    fn on_form(&mut self, event: FormEvent) -> Task<FormEvent> {
        let (_answer, task) = event.apply(&mut self.form);
        self.keep();
        task
    }
}
```

- يضع `FormView::draft` على الشاشة الشريط الذي يخبر بالمسودة، وتصل أزراره مع `FormEvent`.
- لدى `Board` و`Panel` الاستدعاءان نفسهما `layout` و`set_layout`.

## Android

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.rememberTureviaPreferences
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Shop(texts: ShopTexts) {
    // يبدأ باللغة والسمة والمظهر المحفوظة، وتُحفظ تلقائيًا عند تغييرها.
    val chosen = rememberTureviaPreferences()
    Turevia(chosen) {
        // القيمة الأولى هي الاسم الذي تُحفظ به الأعمدة وحجم الصفحة.
        val table = rememberTureviaTable("basket", ::basketTable)
        TureviaTableView(texts.basket, table)
        // يُحفظ النموذج غير المكتمل باسم `join` ويُسأل عنه في المرة التالية.
        val form = rememberTureviaForm("join", ::joinForm)
        TureviaFormView(form, onSave = { form.finish(true) }) {
            TureviaFields { TureviaField("email", texts.email) }
        }
    }
}
```

- يكفي أن تكتب `chosen.theme = …` في قائمة الإعدادات؛ فتتغير الشاشة ويُحفظ الاختيار. ويعيد `chosen.language = null` لغة الهاتف.
- قد ينسخ Android مخزن الإعدادات إلى النسخة الاحتياطية السحابية للمستخدم. إذا لم ترد المسودات في النسخة فاستثنِ الملف `turevia.xml` في قواعد النسخ الاحتياطي لتطبيقك.

## iPhone

```swift
import SwiftUI
import Turevia

struct Shop: View {
    // يبدأ باللغة والسمة والمظهر المحفوظة، وتُحفظ تلقائيًا عند تغييرها.
    @State private var chosen = TureviaPreferences()
    // القيمة الأولى هي الاسم الذي تُحفظ به الأعمدة وحجم الصفحة.
    @State private var table = TureviaTable(name: "basket") { basketTable(language: $0) }
    // يُحفظ النموذج غير المكتمل باسم `join` ويُسأل عنه في المرة التالية.
    @State private var form = TureviaForm(draft: "join") { joinForm(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaRoot(chosen) {
            TureviaTableView(texts.basket, table: table)
            TureviaFormView(form, onSave: { form.finish(true) }) {
                TureviaField("email", label: texts.email)
            }
        }
    }
}
```

- يكفي أن تكتب `chosen.theme = …` في قائمة الإعدادات؛ فتتغير الشاشة ويُحفظ الاختيار. ويعيد `chosen.language = nil` لغة الهاتف.

## ما الذي تحويه المسودة

- تُكتب الحقول التي غيّرها المستخدم والخطوة التي وصل إليها فقط.
- لا تُكتب أبدًا كلمة المرور ولا الرمز لمرة واحدة ولا رقم البطاقة ولا الملفات. ولاستثناء حقل آخر استخدم `Field::private`؛ وننصح به لرقم الهوية والراتب والمعلومات الصحية.
- إذا وُجدت مسودة يقول النموذج «لديك إدخال لم يكتمل.» ويضغط المستخدم **متابعة** أو **البدء من جديد**. وما يكتبه قبل أن يقرر لا يحل محل المسودة القديمة.
- تُحذف المسودة عند حفظ النموذج، وتبقى إذا فشل الحفظ.
- في نموذج يعدّل سجلًا سمِّ المسودة باسم السجل: `customer-42`. وإلا سُئل المستخدم عن مسودة عميل عند عميل آخر.
- احذف كل المسودات عندما يسجل المستخدم خروجه؛ فقد يستخدم شخص آخر الجهاز نفسه. يفعل ذلك `remove_drafts`، و`removeDrafts` على الهواتف.

## مكان الحفظ الخاص بك

لكتابة التفضيلات في حساب المستخدم أعطِ مكان حفظ خاصًا بك. تعود الاستدعاءات دون انتظار؛ فخذ السجلات من الخادم عند بدء البرنامج واحتفظ بها، وأرسل التغيير في الخلفية.

```rust
use std::collections::BTreeMap;
use std::sync::Mutex;

use turevia::shell::Store;

struct AccountStore {
    // السجلات المأخوذة من الخادم.
    records: Mutex<BTreeMap<String, String>>,
}

impl Store for AccountStore {
    fn read(&self, name: &str) -> Option<String> {
        self.records.lock().ok()?.get(name).cloned()
    }

    fn write(&self, name: &str, text: Option<&str>) {
        // يتغير السجل الموجود أولًا، ولا تنتظر الشاشة الخادم.
        let Ok(mut records) = self.records.lock() else { return };
        match text {
            Some(text) => records.insert(name.to_owned(), text.to_owned()),
            None => records.remove(name),
        };
        // أرسل التغيير إلى الخادم في الخلفية هنا.
    }

    fn names(&self) -> Vec<String> {
        let records = self.records.lock();
        records.map_or_else(|_| Vec::new(), |records| records.keys().cloned().collect())
    }
}
```

على الويب أعطِ هذا المكان بواسطة `provide_store` في المكوّن الأبعد خارجًا. ويأخذه Android بواسطة `rememberTureviaPreferences(store = …)` وiPhone بواسطة `TureviaPreferences(store: …)`؛ وهناك تكتب النوع `TureviaStore`.
