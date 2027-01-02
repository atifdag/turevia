use std::error::Error;
use std::fmt::{Debug, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::SystemTime;

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::Interest;
use tracing::{Event, Metadata, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer;
use tracing_subscriber::registry::{LookupSpan, Scope};

use crate::mask::{HIDDEN, Masks};
use crate::worker::Message;
use crate::{Context, Levels, Line};

/// Tek bir değerin en uzun yazımı; yanlışlıkla yazdırılan bir dosya diski doldurmasın.\
/// The longest form of a single value, so that a file printed by mistake does not fill the disk.
const LONGEST: usize = 16 * 1024;

/// Kendiliğinden taşınan bilgiler.\
/// The details carried by themselves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Known {
    Request,
    User,
    Tenant,
    Module,
}

impl Known {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "request" => Self::Request,
            "user" => Self::User,
            "tenant" => Self::Tenant,
            "module" => Self::Module,
            _ => return None,
        })
    }

    fn place(self, context: &mut Context) -> &mut Option<String> {
        match self {
            Self::Request => &mut context.request,
            Self::User => &mut context.user,
            Self::Tenant => &mut context.tenant,
            Self::Module => &mut context.module,
        }
    }
}

/// Bir işin başında verilen bilgiler.\
/// The details given at the start of a piece of work.
#[derive(Default)]
struct Given {
    context: Context,
    fields: Vec<(String, String)>,
}

/// En içteki işten dışa doğru bilgiyi arar.\
/// Looks for the detail from the innermost work outwards.
pub(crate) fn context_of<'a, S: LookupSpan<'a>>(
    scope: Scope<'a, S>,
    known: Known,
) -> Option<String> {
    for span in scope {
        let mut extensions = span.extensions_mut();
        if let Some(given) = extensions.get_mut::<Given>()
            && let Some(value) = known.place(&mut given.context)
        {
            return Some(value.clone());
        }
    }
    None
}

/// `tracing` satırlarını toplayıp yazan işe veren parça.\
/// The part that collects the `tracing` lines and hands them to the writer.
pub(crate) struct Collect {
    pub(crate) levels: Arc<RwLock<Levels>>,
    pub(crate) masks: Masks,
    pub(crate) send: SyncSender<Message>,
    pub(crate) lost: Arc<AtomicU64>,
}

impl Collect {
    fn allows(&self, metadata: &Metadata<'_>) -> bool {
        // İsteğin bilgisini taşıyan iş, düzeyi ne olursa olsun tutulur.
        // Work that carries the details of a request is kept whatever its level is.
        let carries = || {
            metadata
                .fields()
                .iter()
                .any(|field| Known::of(field.name()).is_some())
        };
        let levels = self.levels.read().unwrap_or_else(PoisonError::into_inner);
        levels.allows(metadata) || (metadata.is_span() && carries())
    }

    fn read(&self, record: impl FnOnce(&mut dyn Visit)) -> Reading<'_> {
        let mut reading = Reading {
            masks: &self.masks,
            text: String::new(),
            given: Given::default(),
        };
        record(&mut reading);
        reading
    }
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Collect {
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.allows(metadata) {
            Interest::always()
        } else {
            Interest::never()
        }
    }

    fn enabled(&self, metadata: &Metadata<'_>, _: layer::Context<'_, S>) -> bool {
        self.allows(metadata)
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        let levels = self.levels.read().unwrap_or_else(PoisonError::into_inner);
        Some(levels.most())
    }

    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, all: layer::Context<'_, S>) {
        if let Some(span) = all.span(id) {
            let reading = self.read(|visit| attributes.record(visit));
            span.extensions_mut().insert(reading.given);
        }
    }

    fn on_record(&self, id: &Id, record: &Record<'_>, all: layer::Context<'_, S>) {
        let Some(span) = all.span(id) else { return };
        let new = self.read(|visit| record.record(visit)).given;
        let mut extensions = span.extensions_mut();
        let Some(given) = extensions.get_mut::<Given>() else {
            return;
        };
        let mut context = new.context;
        for known in [Known::Request, Known::User, Known::Tenant, Known::Module] {
            if let Some(value) = known.place(&mut context).take() {
                *known.place(&mut given.context) = Some(value);
            }
        }
        for (name, value) in new.fields {
            given.fields.retain(|(own, _)| *own != name);
            given.fields.push((name, value));
        }
    }

    fn on_event(&self, event: &Event<'_>, all: layer::Context<'_, S>) {
        let reading = self.read(|visit| event.record(visit));
        let mut given = reading.given;
        for span in all.event_scope(event).into_iter().flatten() {
            let mut extensions = span.extensions_mut();
            let Some(outer) = extensions.get_mut::<Given>() else {
                continue;
            };
            // İçteki değer geçerlidir; dıştaki yalnız eksik olanı tamamlar.
            // The inner value is used; the outer one only fills in what is missing.
            for known in [Known::Request, Known::User, Known::Tenant, Known::Module] {
                let place = known.place(&mut given.context);
                if place.is_none() {
                    place.clone_from(known.place(&mut outer.context));
                }
            }
            for (name, value) in &outer.fields {
                if given.fields.iter().all(|(own, _)| own != name) {
                    given.fields.push((name.clone(), value.clone()));
                }
            }
        }
        let metadata = event.metadata();
        let line = Line {
            time: SystemTime::now(),
            level: *metadata.level(),
            path: metadata.target().to_owned(),
            context: given.context,
            text: reading.text,
            fields: given.fields,
        };
        // Yer yoksa iş bekletilmez; kaç satırın yazılamadığı sonra söylenir.
        // If there is no room the work is not kept waiting; how many lines were lost is told later.
        if self.send.try_send(Message::Line(line)).is_err() {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
}

struct Reading<'a> {
    masks: &'a Masks,
    text: String,
    given: Given,
}

impl Reading<'_> {
    fn take(&mut self, name: &str, value: &str) {
        // Gizli değer bir kez bile kopyalanmaz.
        // A secret value is not copied even once.
        let value = if self.masks.hides(name) {
            HIDDEN.to_owned()
        } else {
            self.masks.clean(short(value))
        };
        if name == "message" {
            self.text = value;
        } else if let Some(known) = Known::of(name) {
            *known.place(&mut self.given.context) = Some(value);
        } else {
            self.given.fields.push((name.to_owned(), value));
        }
    }
}

fn short(text: &str) -> &str {
    if text.len() <= LONGEST {
        return text;
    }
    let end = (0..=LONGEST).rev().find(|at| text.is_char_boundary(*at));
    &text[..end.unwrap_or(0)]
}

impl Visit for Reading<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.take(field.name(), value);
    }

    fn record_error(&mut self, field: &Field, value: &(dyn Error + 'static)) {
        let mut text = value.to_string();
        let mut next = value.source();
        while let Some(source) = next {
            let _ = write!(text, ": {source}");
            next = source.source();
        }
        self.take(field.name(), &text);
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.take(field.name(), &format!("{value:?}"));
    }
}
