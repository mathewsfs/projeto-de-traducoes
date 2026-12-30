//! Copiar e colar numa linha de execução à parte: ler a área de transferência depende de outro programa responder,
//! e nem isso nem uma falha aqui podem travar ou derrubar a janela.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use winit::event_loop::OwnedDisplayHandle;

/// Quanto se espera a área de transferência fechar antes de seguir sem ela.
const CLOSING: Duration = Duration::from_millis(500);

pub trait Backend {
    fn copy(&mut self, text: String);
    fn paste(&mut self) -> Option<String>;
}

enum Command {
    Copy(String),
    Paste,
}

pub struct Clipboard {
    commands: Option<Sender<Command>>,
    closed: Receiver<()>,
}

impl Clipboard {
    /// `open` roda na linha de execução nova, onde o que ela abrir vive e morre. O texto lido volta por `pasted`.
    pub fn start<B: Backend + 'static>(
        open: impl FnOnce() -> B + Send + 'static,
        pasted: impl Fn(String) + Send + 'static,
    ) -> Self {
        let (commands, incoming) = mpsc::channel();
        let (closing, closed) = mpsc::channel();
        std::thread::spawn(move || {
            if let Ok(mut backend) = catch_unwind(AssertUnwindSafe(open)) {
                for command in incoming {
                    let _ = catch_unwind(AssertUnwindSafe(|| match command {
                        Command::Copy(text) => backend.copy(text),
                        Command::Paste => {
                            if let Some(text) = backend.paste() {
                                pasted(text);
                            }
                        }
                    }));
                }
            }
            let _ = closing.send(());
        });
        Clipboard {
            commands: Some(commands),
            closed,
        }
    }

    pub fn copy(&self, text: String) {
        self.send(Command::Copy(text));
    }

    pub fn paste(&self) {
        self.send(Command::Paste);
    }

    fn send(&self, command: Command) {
        if let Some(commands) = &self.commands {
            let _ = commands.send(command);
        }
    }
}

/// Fecha antes de quem a criou seguir. Se estiver presa esperando outro programa, fica para trás: ela segura a
/// própria conexão ([`System`]), então nada é destruído debaixo dela.
impl Drop for Clipboard {
    fn drop(&mut self) {
        self.commands = None;
        let _ = self.closed.recv_timeout(CLOSING);
    }
}

/// A área de transferência do sistema em uso.
pub enum System {
    /// Pelo protocolo comum do Wayland, na mesma conexão da janela: vale em qualquer compositor.
    /// A ordem dos campos é a de destruição: a área de transferência morre antes de soltar a conexão.
    #[cfg(target_os = "linux")]
    Wayland(smithay_clipboard::Clipboard, OwnedDisplayHandle),
    /// X11 e Windows. Aberta no primeiro uso e guardada: no X11 o que foi copiado vale enquanto ela existir.
    Other(Option<arboard::Clipboard>),
}

impl System {
    pub fn open(display: OwnedDisplayHandle) -> Self {
        #[cfg(target_os = "linux")]
        {
            use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
            let raw = display.display_handle().map(|handle| handle.as_raw());
            if let Ok(RawDisplayHandle::Wayland(wayland)) = raw {
                // SAFETY: o ponteiro é o wl_display que `display` mantém aberto, e `display` fica guardado junto
                // da área de transferência, sendo solto só depois dela (ordem dos campos).
                let clipboard =
                    unsafe { smithay_clipboard::Clipboard::new(wayland.display.as_ptr()) };
                return System::Wayland(clipboard, display);
            }
        }
        let _ = display;
        System::Other(None)
    }

    fn other(slot: &mut Option<arboard::Clipboard>) -> Option<&mut arboard::Clipboard> {
        if slot.is_none() {
            *slot = arboard::Clipboard::new().ok();
        }
        slot.as_mut()
    }
}

impl Backend for System {
    fn copy(&mut self, text: String) {
        match self {
            #[cfg(target_os = "linux")]
            System::Wayland(clipboard, _) => clipboard.store(text),
            System::Other(slot) => {
                if let Some(clipboard) = Self::other(slot) {
                    let _ = clipboard.set_text(text);
                }
            }
        }
    }

    fn paste(&mut self) -> Option<String> {
        match self {
            #[cfg(target_os = "linux")]
            System::Wayland(clipboard, _) => clipboard.load().ok(),
            System::Other(slot) => Self::other(slot)?.get_text().ok(),
        }
    }
}
