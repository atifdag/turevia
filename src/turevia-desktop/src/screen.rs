use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use accesskit::{ActionRequest, TreeUpdate};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::futures::channel::mpsc::{UnboundedSender, unbounded};
use iced::window::{self, Id};
use iced::{Element, Event, Length, Rectangle, Size, Subscription, Task, Theme, Vector, mouse};

use crate::reader::{answer, read_here};
use crate::shade::shade_for;
use crate::system::link;

/// Bir pencerenin ekran okuyucuyla bağı. Kopyaları aynı bağı gösterir.\
/// The link between a window and the screen reader. Its copies point to the same link.
///
/// 1. Pencere gizli açılır, gösterilmeden önce [`Reader::attach`] çalıştırılır.\
///    The window opens hidden, and [`Reader::attach`] runs before it is shown.
/// 2. Ekranın tamamı [`Reader::screen`] ile sarılır.\
///    The whole screen is wrapped with [`Reader::screen`].
/// 3. [`Reader::requests`] dinlenir. Gelen haberde iş yoktur; ekran okuyucunun isteği, haberin
///    ardından çizilen ekranda yerine gelir.\
///    [`Reader::requests`] is listened to. The news itself carries no work; the screen reader's
///    request is carried out in the screen drawn after it.
///
/// Ekran okuyucu çalışmıyorsa hiçbir şey toplanmaz.\
/// Nothing is collected if no screen reader is running.
#[derive(Debug, Clone, Default)]
pub struct Reader(Arc<Shared>);

/// Pencerenin ve sistemin birlikte kullandığı bilgiler.\
/// Information shared by the window and the system.
#[derive(Debug, Default)]
pub(crate) struct Shared {
    listening: AtomicBool,
    /// Ekran ölçeği, `f32` bitleriyle; 0 bilinmediğini gösterir.\
    /// The screen scale, as `f32` bits; 0 means it is not known.
    scale: AtomicU32,
    requests: Mutex<Vec<ActionRequest>>,
    /// İsteğin ardından ekranın yeniden kurulacağı çizim sayısı.\
    /// The number of drawings after a request for which the screen is built again.
    settling: AtomicU8,
    wake: Mutex<Option<UnboundedSender<()>>>,
    /// Sisteme en son verilen ekran; değişmeyen ekran yeniden verilmez.\
    /// The last screen given to the system; a screen that has not changed is not given again.
    last: Mutex<Option<TreeUpdate>>,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub(crate) fn listen(&self, on: bool) {
        *lock(&self.last) = None;
        self.listening.store(on, Ordering::Relaxed);
        self.wake();
    }

    pub(crate) fn ask(&self, request: ActionRequest) {
        lock(&self.requests).push(request);
        self.wake();
    }

    fn wake(&self) {
        if let Some(sender) = &*lock(&self.wake) {
            // Dinleyen kalmadıysa ekran da yoktur.
            // If nobody is listening any more, there is no screen either.
            let _ = sender.unbounded_send(());
        }
    }

    fn scale(&self) -> f32 {
        let scale = f32::from_bits(self.scale.load(Ordering::Relaxed));
        if scale > 0.0 { scale } else { 1.0 }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        link::close(std::ptr::from_ref(self) as usize);
    }
}

impl Hash for Reader {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

impl Reader {
    fn key(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }

    /// Pencereyi ekran okuyucuya bağlar. Windows'ta görünen pencere artık bağlanamaz.\
    /// Connects the window to the screen reader. On Windows a visible window can no longer be
    /// connected.
    pub fn attach<T: Send + 'static>(&self, window: Id) -> Task<T> {
        let (scale, reader) = (self.clone(), self.clone());
        window::scale_factor(window)
            .map(move |factor| scale.0.scale.store(factor.to_bits(), Ordering::Relaxed))
            .chain(window::run(window, move |window| {
                link::open(reader.key(), window, &reader.0);
            }))
            .discard()
    }

    /// Ekran okuyucu bir şey istediğinde haber verir.\
    /// Tells when the screen reader asks for something.
    pub fn requests(&self) -> Subscription<()> {
        Subscription::run_with(self.clone(), |reader| {
            let (sender, receiver) = unbounded();
            *lock(&reader.0.wake) = Some(sender);
            // İstek, dinlemeye başlamadan önce gelmiş olabilir.
            // The request may have come before listening started.
            reader.0.wake();
            receiver
        })
    }

    /// Ekranın tamamını sarar. `title` pencerenin adı, `scale` Iced'e verilen `scale_factor`
    /// değeridir.\
    /// Wraps the whole screen. `title` is the name of the window, `scale` is the `scale_factor`
    /// value given to Iced.
    pub fn screen<'a, Message: 'a>(
        &self,
        title: impl Into<String>,
        scale: f32,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        Element::new(Screen {
            content: content.into(),
            reader: self.clone(),
            title: title.into(),
            scale,
        })
    }
}

struct Screen<'a, Message> {
    content: Element<'a, Message>,
    reader: Reader,
    title: String,
    scale: f32,
}

impl<Message> Screen<'_, Message> {
    /// İşi içerikte ve onun üstünde açılan yüzeylerde çalıştırır.\
    /// Runs the operation in the content and in the surfaces open above it.
    fn walk(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, operation);
        if let Some(open) = content.overlay(tree, layout, renderer, viewport, Vector::ZERO) {
            let mut open = overlay::Nested::new(open);
            let node = open.layout(renderer, viewport.size());
            open.operate(Layout::new(&node), renderer, operation);
        }
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Screen<'_, Message> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let reader = self.reader.clone();
        let mut draws = false;
        match event {
            Event::Window(window::Event::RedrawRequested(_)) => draws = true,
            Event::Window(window::Event::Focused) => link::focus(reader.key(), true),
            Event::Window(window::Event::Unfocused) => link::focus(reader.key(), false),
            Event::Window(window::Event::Rescaled(scale)) => {
                reader.0.scale.store(scale.to_bits(), Ordering::Relaxed);
            }
            _ => {}
        }
        if draws {
            let requests = std::mem::take(&mut *lock(&reader.0.requests));
            for request in &requests {
                answer(request, viewport.size(), |operation| {
                    self.walk(tree, layout, renderer, viewport, operation);
                });
                // Üstte açılan yüzey isteği bir sonraki çizimde görür.
                // A surface open above sees the request in the next drawing.
                shell.request_redraw();
            }
            // Iced, çizim sırasında kendi durumunu değiştiren parçayı yeniden kurmaz; açılan menü
            // görünmez. Uygulamaya giden haber ekranı yeniden kurdurur: biri bu çizimden, biri
            // üstteki yüzeyin çiziminden sonra.
            // Iced does not rebuild a part that changes its own state while drawing; a menu that
            // opens is not seen. The news sent to the app has the screen built again: once after
            // this drawing and once after that of the surface above.
            if !requests.is_empty() {
                reader.0.settling.store(2, Ordering::Relaxed);
            }
            let left = reader.0.settling.load(Ordering::Relaxed);
            if left > 0 {
                reader.0.settling.store(left - 1, Ordering::Relaxed);
                reader.0.wake();
            }
        }
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        // Pencere genişleyince dar düzenden çıkan çerçeve gibi, çizim sırasında değişen parça da
        // yeniden kurdurulur; yoksa başka bir olay gelene kadar eski hâliyle kalır.
        // A part that changes while drawing, such as a frame that leaves its narrow layout when the
        // window gets wider, is built again too; otherwise it stays as it was until another event.
        if draws && shell.are_widgets_invalid() {
            reader.0.wake();
        }
        // Yeri değişecek ekran okunmaz; dizilince bu olay yeniden gelir.
        // A screen whose layout is about to change is not read; this event comes again once it is
        // laid out.
        if !draws || !reader.0.listening.load(Ordering::Relaxed) || shell.is_layout_invalid() {
            return;
        }
        let title = self.title.clone();
        let scale = self.scale * reader.0.scale();
        let screen = read_here(&title, viewport.size(), scale, |operation| {
            self.walk(tree, layout, renderer, viewport, operation);
        });
        let mut last = lock(&reader.0.last);
        if last.as_ref() != Some(&screen) {
            *last = Some(screen.clone());
            // Sistem bu çağrının içinden ekranı yeniden isteyebilir.
            // The system may ask for the screen again from inside this call.
            drop(last);
            link::publish(reader.key(), screen);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        shade_for(renderer);
        let content = self.content.as_widget();
        content.draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let content = self.content.as_widget_mut();
        content.overlay(tree, layout, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opener::Opener;
    use crate::{AppFrame, Button, Ui};
    use accesskit::{Action, TreeId};
    use iced::advanced::clipboard;
    use iced::advanced::renderer::Headless;
    use iced::{Font, Pixels};
    use iced_test::runtime::{UserInterface, user_interface};
    use std::time::Instant;
    use turevia_theme::Icon;

    fn draw(reader: &Reader) -> Vec<u8> {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(14.0),
            Some("tiny-skia"),
        ))
        .expect("çizici");
        let look = Ui::new(turevia_theme::Theme::TUREVIA, false);
        let button = Button::new(&look, "Kaydet").on_press(7);
        let screen = reader.screen("Deneme", 2.0, button);
        let cache = user_interface::Cache::default();
        let mut ui = UserInterface::build(screen, Size::new(400.0, 300.0), cache, &mut renderer);
        let mut messages = Vec::new();
        let _ = ui.update(
            &[Event::Window(
                window::Event::RedrawRequested(Instant::now()),
            )],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        messages
    }

    /// Neyi: ekranın yalnız ekran okuyucu dinlerken okunması. Niçin: her çizimde bütün ekranı
    /// okumak okuyucu kullanmayanlar için boşuna iştir. Nasıl: ekran dinleyen yokken ve varken
    /// çizilir, sonra okuyucudan bir basış istenir.
    /// What: the screen is read only while a screen reader listens. Why: reading the whole screen
    /// at every drawing is wasted work for those who use none. How: the screen is drawn without and
    /// with a listener, then a press is asked for by the reader.
    #[test]
    fn the_screen_is_read_only_while_a_reader_listens() {
        let reader = Reader::default();
        draw(&reader);
        assert!(lock(&reader.0.last).is_none());

        reader.0.listen(true);
        assert!(draw(&reader).is_empty());
        let screen = lock(&reader.0.last).clone().expect("ekran");
        let names: Vec<_> = screen.nodes.iter().map(|(_, node)| node.label()).collect();
        assert_eq!(names, [Some("Deneme"), Some("Kaydet")]);

        reader.0.ask(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: screen.nodes[1].0,
            data: None,
        });
        assert_eq!(draw(&reader), [7]);
        assert!(draw(&reader).is_empty());
    }

    /// Neyi: basıştan sonra ekranın yeniden kurdurulması. Niçin: Iced çizim sırasında açılan
    /// menüyü kendisi göstermez, ekran okuyucu kullanan menünün açıldığını bilemez. Nasıl: bir
    /// basış istenir, ardından gelen çizimlerin uygulamaya kaç haber yolladığı sayılır.
    /// What: the screen is built again after a press. Why: Iced does not show a menu opened while
    /// drawing by itself, and those who use a screen reader cannot know that it opened. How: a
    /// press is asked for, then the news the following drawings send to the app is counted.
    #[test]
    fn the_screen_is_built_again_after_a_press() {
        let reader = Reader::default();
        reader.0.listen(true);
        draw(&reader);
        let screen = lock(&reader.0.last).clone().expect("ekran");
        let (sender, mut news) = unbounded();
        *lock(&reader.0.wake) = Some(sender);
        draw(&reader);
        assert!(news.try_recv().is_err());

        reader.0.ask(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: screen.nodes[1].0,
            data: None,
        });
        assert!(news.try_recv().is_ok());
        for heard in [true, true, false] {
            draw(&reader);
            assert_eq!(news.try_recv().is_ok(), heard);
        }
    }

    /// Neyi: işlemciyle çizilen ekranda gölge olmaması. Niçin: gölge değişen yerle sınırlanmadığı
    /// için menüde gezdikçe birikiyor ve menü kararıyordu. Nasıl: çerçeve işlemciyle çizilir;
    /// çubuğun hemen altındaki nokta ile sayfanın yanındaki boşluğun rengi aynıdır.
    /// What: a screen drawn by the processor has no shadows. Why: the shadow is not kept within the
    /// place that changed, so it piled up while walking the menu and the menu got darker. How: a
    /// frame is drawn by the processor; the point just under the bar has the same color as the
    /// gap beside the page.
    #[test]
    fn the_processor_draws_no_shadow() {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(14.0),
            Some("tiny-skia"),
        ))
        .expect("çizici");
        let look = Ui::new(turevia_theme::Theme::TUREVIA, false);
        let page = look.text("Sayfa");
        let frame = AppFrame::new(&look, "Deneme", Vec::new(), "", |_| Icon::Home, |_| 0, page);
        let screen = Reader::default().screen("Deneme", 1.0, frame);
        let cache = user_interface::Cache::default();
        let size = Size::new(1200.0, 600.0);
        let mut ui = UserInterface::build(screen, size, cache, &mut renderer);
        let style = renderer::Style::default();
        ui.draw(
            &mut renderer,
            &Theme::Light,
            &style,
            mouse::Cursor::Unavailable,
        );
        let drawn = renderer.screenshot(Size::new(1200, 600), 1.0, iced::Color::WHITE);
        let color = |x: usize, y: usize| &drawn[(y * 1200 + x) * 4..][..4];
        assert_eq!(color(1100, 66), color(1197, 400));
    }

    /// Neyi: çizim sırasında kendi durumunu değiştiren parçanın ekranı yeniden kurdurması. Niçin:
    /// yazı ölçeği küçülünce veya pencere büyüyünce çubuk dar düzende kalıyor, düğmeler basılan
    /// yerden kayıyordu. Nasıl: dar pencerede çerçeve çizilir; darlığın fark edildiği ilk çizimden
    /// haber gelir, ekran kurulduktan sonraki çizimden gelmez.
    /// What: a part that changes its own state while drawing has the screen built again. Why: when
    /// the text scale got smaller or the window larger, the bar stayed in its narrow layout and the
    /// buttons moved away from where they were pressed. How: a frame is drawn in a narrow window;
    /// news comes from the first drawing, where the narrowness is noticed, and not from the drawing
    /// after the screen is built.
    #[test]
    fn the_screen_is_built_again_when_the_frame_gets_narrow() {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(14.0),
            Some("tiny-skia"),
        ))
        .expect("çizici");
        let reader = Reader::default();
        let (sender, mut news) = unbounded();
        *lock(&reader.0.wake) = Some(sender);
        let look = Ui::new(turevia_theme::Theme::TUREVIA, false);
        let mut cache = user_interface::Cache::default();
        for heard in [true, false] {
            let page = look.text("Sayfa");
            let frame = AppFrame::new(&look, "Deneme", Vec::new(), "", |_| Icon::Home, |_| 0, page);
            let screen = reader.screen("Deneme", 1.0, frame);
            let mut ui =
                UserInterface::build(screen, Size::new(500.0, 600.0), cache, &mut renderer);
            let _ = ui.update(
                &[Event::Window(
                    window::Event::RedrawRequested(Instant::now()),
                )],
                mouse::Cursor::Unavailable,
                &mut renderer,
                &mut clipboard::Null,
                &mut Vec::<u8>::new(),
            );
            cache = ui.into_cache();
            assert_eq!(news.try_recv().is_ok(), heard);
        }
    }

    /// Neyi: ekran okuyucuyla açılan pencerenin odağı alması. Niçin: ekran yeniden kurulmadan gelen
    /// çizimde odak, daha olmayan pencereye verilip boşa düşerse pencere açılmadan kapanır. Nasıl:
    /// açan düğmeye okuyucudan basılır, ekran kurulmadan iki kez, kurulduktan sonra bir kez daha
    /// çizilir; odağın pencerede olduğuna bakılır. Düğmenin açık ipucu odakla birlikte kapanır; eski
    /// yerleşimle çizilen ekran burada çökerdi.
    /// What: a window opened with a screen reader takes the focus. Why: if the focus is given to a
    /// window that is not there yet, in a drawing that comes before the screen is built again, it
    /// is lost and the window closes before it opens. How: the button that opens it is pressed by
    /// the reader, the screen is drawn twice without being built and once more after it is built,
    /// and the focus is seen to be on the window. The open tip of the button closes together with
    /// the focus; a screen drawn with the old layout crashed here.
    #[test]
    fn a_window_opened_by_a_reader_takes_the_focus() {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(14.0),
            Some("tiny-skia"),
        ))
        .expect("çizici");
        let reader = Reader::default();
        reader.0.listen(true);
        let look = Ui::new(turevia_theme::Theme::TUREVIA, false);
        let mut cache = user_interface::Cache::default();
        let mut draw = |times: usize| {
            let inside = move || look.text("İçerik").into();
            let opener = Opener::<u8>::new(&look, Some(Icon::Sort), "Sırala", inside);
            let screen = reader.screen("Deneme", 1.0, opener);
            let size = Size::new(400.0, 300.0);
            let kept = std::mem::take(&mut cache);
            let mut ui = UserInterface::build(screen, size, kept, &mut renderer);
            for _ in 0..times {
                let _ = ui.update(
                    &[Event::Window(
                        window::Event::RedrawRequested(Instant::now()),
                    )],
                    mouse::Cursor::Unavailable,
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut Vec::new(),
                );
                let (theme, style) = (Theme::Dark, renderer::Style::default());
                ui.draw(&mut renderer, &theme, &style, mouse::Cursor::Unavailable);
            }
            cache = ui.into_cache();
            lock(&reader.0.last).clone().expect("ekran")
        };
        let role = |screen: &accesskit::TreeUpdate| {
            let mut nodes = screen.nodes.iter();
            let focus = nodes.find(|(id, _)| *id == screen.focus);
            focus.expect("odak").1.role()
        };
        let screen = draw(1);
        for action in [Action::Focus, Action::Click] {
            reader.0.ask(ActionRequest {
                action,
                target_tree: TreeId::ROOT,
                target_node: screen.nodes[1].0,
                data: None,
            });
            draw(2);
        }
        assert_eq!(role(&draw(2)), accesskit::Role::Dialog);
    }
}
