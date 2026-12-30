//! A ligação com o sistema de janelas: winit, softbuffer, área de transferência e o diálogo de pasta.

use std::cell::Cell;
use std::future::Future;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::pin::pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::JoinHandle;

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as Physical, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Icon, Window, WindowId};

use super::canvas::Canvas;
use super::clipboard::{Clipboard, System};
use super::fonts::Fonts;
use super::input::{Input, Key, Request};
use super::model::{Checked, Model, Outcome};
use super::view::{self, Layout, Screen};
use crate::{deteccao, icone, jogos, nucleo};

enum Message {
    Finished(Outcome),
    /// A pasta escolhida; None se a pessoa desistiu ou não há diálogo.
    Folder(u32, Option<PathBuf>, bool),
    Pasted(String),
    /// Qual versão da tradução está instalada.
    Checked(Checked),
    /// Uma fonte do sistema acabou de ser lida.
    Font,
}

struct Surface {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
}

/// A gravação em andamento. Quem a segura espera por ela ao ser solto, inclusive num pânico da janela: o
/// processo não pode acabar no meio da troca dos arquivos.
#[derive(Default)]
pub struct Writing(Option<JoinHandle<()>>);

impl Writing {
    pub fn start(&mut self, work: impl FnOnce() + Send + 'static) {
        self.0 = Some(std::thread::spawn(work));
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if let Some(thread) = self.0.take() {
            let _ = thread.join();
        }
    }
}

struct App {
    writing: Writing,
    /// Vira verdadeiro quando a janela aparece: daí em diante um erro não é falta de sessão gráfica.
    opened: Rc<Cell<bool>>,
    model: Model,
    input: Input,
    fonts: Fonts,
    proxy: EventLoopProxy<Message>,
    surface: Option<Surface>,
    layout: Option<Layout>,
    clipboard: Option<Clipboard>,
    modifiers: ModifiersState,
    active: bool,
    closing: bool,
    /// O tamanho natural pedido por último: só se pede de novo quando o conteúdo muda.
    asked: (i32, i32),
}

struct Unpark(std::thread::Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Espera o diálogo de pasta fora da linha de execução da janela.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}

/// Sem zenity, um diálogo que volta na hora é o de quem não tem portal.
fn has_zenity() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join("zenity").is_file()))
}

impl App {
    fn browse(&mut self) {
        let Some(surface) = &self.surface else { return };
        let title = format!("Pasta do {}", self.model.current().title);
        let folder = self.model.field.folder();
        let Some(ticket) = self.model.browse() else {
            return;
        };
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_title(title)
            .set_parent(&*surface.window);
        if folder.is_dir() {
            dialog = dialog.set_directory(folder);
        }
        let future = dialog.pick_folder();
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let started = std::time::Instant::now();
            let chosen = block_on(future).map(|handle| handle.path().to_path_buf());
            let missing = chosen.is_none()
                && cfg!(target_os = "linux")
                && started.elapsed().as_millis() < 700
                && !has_zenity();
            let _ = proxy.send_event(Message::Folder(ticket, chosen, missing));
        });
    }

    fn request(&mut self, request: Request) {
        match request {
            Request::Nothing => {}
            Request::Browse => self.browse(),
            Request::Start(action) => {
                if let Some(job) = self.model.start(action) {
                    let proxy = self.proxy.clone();
                    self.writing.start(move || {
                        let _ = proxy.send_event(Message::Finished(job.run()));
                    });
                }
            }
            Request::Copy(text) => {
                if let Some(clipboard) = &self.clipboard {
                    clipboard.copy(text);
                }
            }
            Request::Paste => {
                if let Some(clipboard) = &self.clipboard {
                    clipboard.paste();
                }
            }
        }
    }

    /// Refaz as posições e ajusta a janela se o conteúdo mudou de tamanho.
    fn arrange(&mut self) {
        let Some(surface) = &self.surface else { return };
        // montar a tradução leva tempo: a conferência roda fora da linha da janela
        if let Some(check) = self.model.take_check() {
            let proxy = self.proxy.clone();
            std::thread::spawn(move || {
                let _ = proxy.send_event(Message::Checked(check.run()));
            });
        }
        let window = surface.window.clone();
        let scale = window.scale_factor() as f32;
        let screen = window
            .current_monitor()
            .map_or(i32::MAX / 2, |m| m.size().height as i32);
        let natural = view::layout(&self.model, &mut self.fonts, scale, None, screen);
        let natural = (natural.width, natural.height);
        let size = window.inner_size();
        let mut size = (size.width as i32, size.height as i32);
        if natural != self.asked {
            self.asked = natural;
            let wanted = PhysicalSize::new(natural.0 as u32, natural.1 as u32);
            window.set_min_inner_size(Some(wanted));
            if let Some(now) = window.request_inner_size(wanted) {
                size = (now.width as i32, now.height as i32);
            }
        }
        // o desenho acompanha a janela; em ladrilhos ela pode ser menor que o pedido, e aí quebra ou rola
        let layout = view::layout(&self.model, &mut self.fonts, scale, Some(size), screen);
        self.model.scroll = self.model.scroll.clamp(0, layout.scroll_max);
        self.model.pan = layout.clamp_pan(self.model.pan);
        self.layout = Some(layout);
        window.set_cursor(if self.model.busy {
            CursorIcon::Wait
        } else {
            CursorIcon::Default
        });
        window.request_redraw();
    }

    fn draw(&mut self) {
        let (Some(surface), Some(layout)) = (&mut self.surface, &self.layout) else {
            return;
        };
        let size = surface.window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        if surface.surface.resize(width, height).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.surface.buffer_mut() else {
            return;
        };
        let screen = Screen {
            active: self.active,
            pressed: self.input.pressed(&self.model, layout),
        };
        let (w, h) = (size.width as i32, size.height as i32);
        let mut canvas = Canvas::new(&mut buffer, w, h, layout.scale);
        canvas.fill(super::canvas::Rect::new(0, 0, w, h), super::canvas::FACE);
        canvas.pan(self.model.pan.0, self.model.pan.1);
        view::draw(&mut canvas, &mut self.fonts, &self.model, layout, &screen);
        let _ = buffer.present();
    }

    fn key(&mut self, event: &winit::event::KeyEvent) {
        let Some(layout) = &self.layout else { return };
        let (shift, ctrl) = (self.modifiers.shift_key(), self.modifiers.control_key());
        let key = match &event.logical_key {
            Physical::Named(named) => match named {
                NamedKey::Tab => Key::Tab,
                NamedKey::Enter => Key::Enter,
                NamedKey::Space => Key::Space,
                NamedKey::Escape => Key::Escape,
                NamedKey::ContextMenu => Key::Menu,
                NamedKey::ArrowUp => Key::Up,
                NamedKey::ArrowDown => Key::Down,
                NamedKey::ArrowLeft => Key::Left,
                NamedKey::ArrowRight => Key::Right,
                NamedKey::Home => Key::Home,
                NamedKey::End => Key::End,
                NamedKey::PageUp => Key::PageUp,
                NamedKey::PageDown => Key::PageDown,
                NamedKey::Backspace => Key::Backspace,
                NamedKey::Delete => Key::Delete,
                _ => return,
            },
            // AltGr chega como Ctrl+Alt: o que ele digita é texto
            Physical::Character(c) if ctrl && !self.modifiers.alt_key() => {
                Key::Ctrl(c.chars().next().unwrap_or_default().to_ascii_lowercase())
            }
            _ => match &event.text {
                Some(text) => Key::Text(text.to_string()),
                None => return,
            },
        };
        let request = self.input.key(&mut self.model, layout, key, shift, ctrl);
        self.request(request);
    }
}

impl ApplicationHandler<Message> for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.surface.is_some() {
            return;
        }
        let scale = events
            .primary_monitor()
            .or_else(|| events.available_monitors().next())
            .map_or(1.0, |m| m.scale_factor() as f32);
        let natural = view::layout(&self.model, &mut self.fonts, scale, None, i32::MAX / 2);
        let icon = Icon::from_rgba(icone::rgba(32), 32, 32).ok();
        let attributes = Window::default_attributes()
            .with_title(format!("Traduções pt-BR {}", super::VERSION))
            .with_inner_size(PhysicalSize::new(
                natural.width as u32,
                natural.height as u32,
            ))
            .with_window_icon(icon)
            .with_visible(false);
        // Wayland usa isto para achar o ícone e o nome no painel
        #[cfg(target_os = "linux")]
        let attributes = winit::platform::wayland::WindowAttributesExtWayland::with_name(
            attributes,
            "traducoes-ptbr",
            "traducoes-ptbr",
        );
        let window = Rc::new(
            events
                .create_window(attributes)
                .expect("não consegui criar a janela"),
        );
        let context =
            softbuffer::Context::new(window.clone()).expect("não consegui desenhar na tela");
        let surface = softbuffer::Surface::new(&context, window.clone())
            .expect("não consegui desenhar na tela");
        // centralizada; em tela baixa encosta no alto, para os botões não caírem para fora
        if let Some(monitor) = window.current_monitor() {
            let (screen, size) = (monitor.size(), window.outer_size());
            let top = if (screen.height as f32) < 1000.0 * window.scale_factor() as f32 {
                0
            } else {
                screen.height / 10
            };
            let left = screen.width.saturating_sub(size.width) / 2;
            window.set_outer_position(winit::dpi::PhysicalPosition::new(
                monitor.position().x + left as i32,
                monitor.position().y + top as i32,
            ));
        }
        window.set_visible(true);
        self.opened.set(true);
        // aberta já: no Wayland ela precisa ver o teclado e o mouse desde o começo para poder copiar
        let (display, proxy) = (events.owned_display_handle(), self.proxy.clone());
        self.clipboard = Some(Clipboard::start(
            move || System::open(display),
            move |text| {
                let _ = proxy.send_event(Message::Pasted(text));
            },
        ));
        self.surface = Some(Surface { window, surface });
        self.arrange();
    }

    fn user_event(&mut self, events: &ActiveEventLoop, message: Message) {
        match message {
            Message::Font => {}
            Message::Checked(checked) => self.model.checked(checked),
            Message::Pasted(text) => self.input.paste(&mut self.model, &text),
            Message::Finished(outcome) => {
                self.model.finish(outcome);
                if self.closing {
                    events.exit();
                }
            }
            Message::Folder(ticket, chosen, missing) => {
                self.model.dialog_answer(ticket, chosen, missing)
            }
        }
        self.arrange();
    }

    /// A área de transferência fecha antes da janela e da conexão com a tela.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.clipboard = None;
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                // no meio da gravação, fecha depois de terminar
                if self.model.busy {
                    self.closing = true;
                } else {
                    events.exit();
                }
                return;
            }
            WindowEvent::RedrawRequested => {
                self.draw();
                return;
            }
            WindowEvent::Focused(active) => {
                self.active = active;
                if active {
                    self.model.look_again();
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::CursorMoved { position, .. } => {
                let Some(layout) = &self.layout else { return };
                self.input.motion(
                    &mut self.model,
                    layout,
                    &mut self.fonts,
                    position.x as i32,
                    position.y as i32,
                );
                let (x, y) = self.input.at(&self.model);
                if let Some(surface) = &self.surface {
                    let over_text = layout.entry.contains(x, y) || layout.text.contains(x, y);
                    surface.window.set_cursor(match () {
                        () if self.model.busy => CursorIcon::Wait,
                        () if over_text && self.model.popup.is_none() => CursorIcon::Text,
                        () => CursorIcon::Default,
                    });
                    surface.window.request_redraw();
                }
                // arrastar pode ter mudado a rolagem; as posições continuam as mesmas
                return;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let Some(layout) = &self.layout else { return };
                match delta {
                    MouseScrollDelta::LineDelta(_, lines) => {
                        self.input.wheel(&mut self.model, layout, lines)
                    }
                    MouseScrollDelta::PixelDelta(pixels) => {
                        self.input.touch(&mut self.model, layout, pixels.y as f32)
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let Some(layout) = &self.layout else { return };
                let request = match (button, state) {
                    (MouseButton::Left, ElementState::Pressed) => {
                        self.input.press(&mut self.model, layout, &mut self.fonts)
                    }
                    (MouseButton::Left, ElementState::Released) => {
                        self.input.release(&self.model, layout)
                    }
                    (MouseButton::Right, ElementState::Pressed) => {
                        self.input.right_click(&mut self.model, layout);
                        Request::Nothing
                    }
                    _ => Request::Nothing,
                };
                self.request(request);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.key(&event)
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {}
            _ => return,
        }
        self.arrange();
    }
}

/// O modelo com os jogos de verdade.
pub fn real_model() -> Model {
    Model::new(
        Arc::new(|| jogos::all().into_iter().collect()),
        Box::new(|game| deteccao::find(game, &deteccao::steam_roots())),
        None,
        Arc::new(nucleo::game_running),
    )
}

fn open(model: Model, opened: Rc<Cell<bool>>) -> Result<(), String> {
    let events = EventLoop::<Message>::with_user_event()
        .build()
        .map_err(|error| error.to_string())?;
    let mut app = App {
        writing: Writing::default(),
        opened,
        model,
        input: Input::default(),
        fonts: {
            let mut fonts = Fonts::default();
            let proxy = events.create_proxy();
            fonts.on_arrival(Box::new(move || {
                let _ = proxy.send_event(Message::Font);
            }));
            fonts
        },
        proxy: events.create_proxy(),
        surface: None,
        layout: None,
        clipboard: None,
        modifiers: ModifiersState::empty(),
        active: false,
        closing: false,
        asked: (0, 0),
    };
    events.run_app(&mut app).map_err(|error| error.to_string())
}

/// Por que a janela não abriu ou parou.
#[derive(Debug)]
pub struct Failure {
    pub opened: bool,
    pub detail: String,
}

impl Failure {
    fn headline(&self) -> &'static str {
        if self.opened {
            "O programa parou por um erro inesperado."
        } else {
            "Não consegui abrir a janela."
        }
    }

    /// Para o terminal.
    pub fn message(&self) -> String {
        let needs = if self.opened {
            ""
        } else {
            " Este programa precisa de uma sessão gráfica (Wayland ou X11) com libwayland-client ou libX11, \
             e libxkbcommon."
        };
        format!("{}{needs}\nDetalhe: {}", self.headline(), self.detail)
    }

    /// Para a caixa de mensagem do Windows, onde não há terminal.
    pub fn boxed(&self) -> String {
        format!("{}\n\n{}", self.headline(), self.detail)
    }
}

/// Abre a janela e só volta quando ela fechar.
pub fn run(model: Model) -> Result<(), Failure> {
    let opened = Rc::new(Cell::new(false));
    let seen = opened.clone();
    let detail =
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || open(model, seen))) {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(error)) => error,
            Err(panic) => panic
                .downcast_ref::<&str>()
                .map(|text| text.to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_default(),
        };
    Err(Failure {
        opened: opened.get(),
        detail,
    })
}
