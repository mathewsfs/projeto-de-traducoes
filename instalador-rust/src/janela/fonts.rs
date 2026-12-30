//! Noto Sans embutida; letra que ela não tem vem de uma fonte do sistema, e sem nenhuma vira um quadradinho.
//! A fonte do sistema é lida fora da linha da janela: uma grande demora e uma estragada pode nunca terminar.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use fontdue::{Font, FontSettings};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Regular,
    Bold,
    Small,  // a assinatura
    Status, // a situação, em negrito maior
}

impl Face {
    /// Tamanho em pixels a 96 dpi, o mais próximo das larguras que o Tk dá a 10, 9 e 11 pontos.
    fn size(self) -> f32 {
        match self {
            Face::Regular => 13.5,
            Face::Bold => 13.33,
            Face::Small => 12.25,
            Face::Status => 14.67,
        }
    }

    fn bold(self) -> bool {
        matches!(self, Face::Bold | Face::Status)
    }
}

pub struct Glyph {
    pub advance: i32,
    pub left: i32,
    pub top: i32, // acima da linha de base
    pub width: usize,
    pub coverage: Vec<u8>,
}

/// Fonte maior que isto não é lida: as de ideogramas dos dois sistemas têm uns 20 MB.
const MAX_FONT: u64 = 24 * 1024 * 1024;
/// Quanto se espera por uma fonte antes de desistir dela.
const MAX_WAIT: Duration = Duration::from_secs(5);

/// Avisa a janela de que uma fonte pedida chegou (ou não vai chegar).
pub type Notify = Box<dyn Fn() + Send>;

/// Onde procurar e como ler as fontes do sistema.
pub struct Fallback {
    pub candidates: fn(char) -> Vec<PathBuf>,
    pub load: fn(&Path) -> Option<Font>,
    pub wait: Duration,
}

impl Default for Fallback {
    fn default() -> Self {
        Fallback {
            candidates: system_candidates,
            load: read_font,
            wait: MAX_WAIT,
        }
    }
}

type Answer = (char, Option<Arc<Font>>);

pub struct Fonts {
    regular: Font,
    bold: Font,
    system: HashMap<char, Option<Arc<Font>>>,
    pending: HashSet<char>,
    worker: Option<(Sender<char>, Receiver<Answer>)>,
    fallback: Option<Fallback>,
    notify: Arc<std::sync::Mutex<Option<Notify>>>,
    cache: HashMap<(char, Face, u32), Rc<Glyph>>,
}

fn read_font(path: &Path) -> Option<Font> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FONT {
        return None;
    }
    load(&std::fs::read(path).ok()?, 0)
}

/// Uma linha de execução só, que atende um pedido por vez. Cada arquivo é lido numa própria, com prazo:
/// a que ficar presa é abandonada (e não se tenta o mesmo arquivo outra vez).
fn serve(
    fallback: Fallback,
    requests: Receiver<char>,
    answers: Sender<Answer>,
    notify: Arc<std::sync::Mutex<Option<Notify>>>,
) {
    let mut loaded: HashMap<PathBuf, Option<Arc<Font>>> = HashMap::new();
    for c in requests {
        let found = (fallback.candidates)(c).into_iter().find_map(|path| {
            loaded
                .entry(path.clone())
                .or_insert_with(|| {
                    let (send, receive) = mpsc::channel();
                    let load = fallback.load;
                    std::thread::spawn(move || {
                        let _ = send.send(load(&path));
                    });
                    receive.recv_timeout(fallback.wait).ok()?.map(Arc::new)
                })
                .clone()
                .filter(|font| font.lookup_glyph_index(c) != 0)
        });
        if answers.send((c, found)).is_err() {
            return;
        }
        if let Ok(notify) = notify.lock() {
            if let Some(notify) = notify.as_ref() {
                notify();
            }
        }
    }
}

fn load(bytes: &[u8], index: u32) -> Option<Font> {
    let settings = FontSettings {
        collection_index: index,
        ..FontSettings::default()
    };
    Font::from_bytes(bytes, settings).ok()
}

/// Arquivos de fonte que podem ter a letra.
fn system_candidates(c: char) -> Vec<PathBuf> {
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let fonts = PathBuf::from(root).join("Fonts");
        return [
            "segoeui.ttf",
            "seguisym.ttf",
            "msyh.ttc",
            "msgothic.ttc",
            "malgun.ttf",
            "tahoma.ttf",
        ]
        .iter()
        .map(|name| fonts.join(name))
        .collect();
    }
    let out = std::process::Command::new("fc-match")
        .args([
            "-f",
            "%{file}",
            &format!("sans-serif:charset={:x}", u32::from(c)),
        ])
        .stdin(std::process::Stdio::null())
        .output();
    match out {
        Ok(out) if out.status.success() && !out.stdout.is_empty() => {
            vec![String::from_utf8_lossy(&out.stdout).into_owned().into()]
        }
        _ => Vec::new(),
    }
}

impl Default for Fonts {
    fn default() -> Self {
        let embedded = |bytes| load(bytes, 0).expect("a fonte embutida é válida");
        Fonts {
            regular: embedded(include_bytes!("../../fontes/NotoSans-Regular.ttf").as_slice()),
            bold: embedded(include_bytes!("../../fontes/NotoSans-Bold.ttf").as_slice()),
            system: HashMap::new(),
            pending: HashSet::new(),
            worker: None,
            fallback: Some(Fallback::default()),
            notify: Arc::default(),
            cache: HashMap::new(),
        }
    }
}

impl Fonts {
    pub fn with_fallback(fallback: Fallback) -> Self {
        Fonts {
            fallback: Some(fallback),
            ..Fonts::default()
        }
    }

    pub fn on_arrival(&mut self, notify: Notify) {
        if let Ok(mut slot) = self.notify.lock() {
            *slot = Some(notify);
        }
    }

    /// A fonte do sistema para a letra: Err enquanto está sendo lida.
    fn system_font(&mut self, c: char) -> Result<Option<Arc<Font>>, ()> {
        if let Some((_, answers)) = &self.worker {
            for (c, font) in answers.try_iter() {
                self.pending.remove(&c);
                self.system.insert(c, font);
            }
        }
        if let Some(found) = self.system.get(&c) {
            return Ok(found.clone());
        }
        if let Some(fallback) = self.fallback.take() {
            let (request, requests) = mpsc::channel();
            let (answer, answers) = mpsc::channel();
            let notify = self.notify.clone();
            std::thread::spawn(move || serve(fallback, requests, answer, notify));
            self.worker = Some((request, answers));
        }
        if self.pending.insert(c) {
            if let Some((requests, _)) = &self.worker {
                let _ = requests.send(c);
            }
        }
        Err(())
    }

    pub fn glyph(&mut self, c: char, face: Face, scale: f32) -> Rc<Glyph> {
        let key = (c, face, scale.to_bits());
        if let Some(glyph) = self.cache.get(&key) {
            return glyph.clone();
        }
        let size = face.size() * scale;
        let embedded = if face.bold() {
            &self.bold
        } else {
            &self.regular
        };
        let glyph = if embedded.lookup_glyph_index(c) != 0 {
            raster(embedded, c, size)
        } else {
            match self.system_font(c) {
                Ok(Some(font)) => raster(&font, c, size),
                Ok(None) => tofu(size),
                // ainda não chegou: não guardar, para trocar quando vier
                Err(()) => return Rc::new(tofu(size)),
            }
        };
        let glyph = Rc::new(glyph);
        self.cache.insert(key, glyph.clone());
        glyph
    }

    pub fn advance(&mut self, c: char, face: Face, scale: f32) -> i32 {
        self.glyph(c, face, scale).advance
    }

    pub fn width(&mut self, text: &str, face: Face, scale: f32) -> i32 {
        text.chars().map(|c| self.advance(c, face, scale)).sum()
    }
}

fn raster(font: &Font, c: char, size: f32) -> Glyph {
    let (metrics, mut coverage) = font.rasterize(c, size);
    // sem hinting o traço sai claro; reforçar as bordas chega perto do texto do tkinter
    for alpha in &mut coverage {
        *alpha = ((f32::from(*alpha) / 255.0).powf(0.8) * 255.0).round() as u8;
    }
    Glyph {
        advance: metrics.advance_width.round() as i32,
        left: metrics.xmin,
        top: metrics.ymin + metrics.height as i32,
        width: metrics.width,
        coverage,
    }
}

fn tofu(size: f32) -> Glyph {
    let (width, height) = ((size * 0.5) as usize, (size * 0.7) as usize);
    let coverage = (0..width * height)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            let edge = x == 0 || y == 0 || x == width - 1 || y == height - 1;
            if edge {
                255
            } else {
                0
            }
        })
        .collect();
    Glyph {
        advance: width as i32 + 2,
        left: 1,
        top: height as i32,
        width,
        coverage,
    }
}
