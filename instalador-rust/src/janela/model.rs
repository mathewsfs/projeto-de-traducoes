//! O estado da janela e o que cada ação faz. Os textos são os da janela em Python.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::nucleo::{self, Change, Code, Game, Setup, Status};

pub const NO_DIALOG: &str =
    "Não consegui abrir a janela de escolher pasta. Digite ou cole o caminho no campo \"Pasta do jogo\".";

pub type Running = Arc<dyn Fn(&str) -> bool + Send + Sync>;
/// Os jogos são refeitos onde a instalação roda (os passos de montagem não passam entre linhas de execução).
pub type Games = Arc<dyn Fn() -> Vec<Game> + Send + Sync>;
pub type Find = Box<dyn Fn(&Game) -> Option<PathBuf>>;

/// O campo da pasta: texto de uma linha com cursor, seleção e desfazer.
#[derive(Default)]
pub struct Field {
    pub chars: Vec<char>,
    pub caret: usize,
    pub anchor: usize,
    undo: Vec<(Vec<char>, usize)>,
    typing: bool, // letras seguidas são desfeitas juntas
    /// O caminho como o sistema deu, para nomes que não são UTF-8: vale enquanto o texto não muda.
    exact: Option<(String, OsString)>,
}

impl Field {
    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn set_path(&mut self, path: &Path) {
        let text = path.to_string_lossy().into_owned();
        self.exact = path
            .to_str()
            .is_none()
            .then(|| (text.clone(), path.as_os_str().to_owned()));
        self.chars = text.chars().collect();
        self.caret = self.chars.len();
        self.anchor = self.caret;
        self.undo.clear();
        self.typing = false;
    }

    /// A pasta escrita no campo, sem os espaços e as aspas de quem colou.
    pub fn folder(&self) -> PathBuf {
        let text = self.text();
        match &self.exact {
            Some((shown, exact)) if *shown == text => exact.into(),
            _ => text.trim().trim_matches('"').trim().into(),
        }
    }

    pub fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    pub fn selected(&self) -> String {
        let (from, to) = self.selection();
        self.chars[from..to].iter().collect()
    }

    pub fn move_to(&mut self, at: usize, selecting: bool) {
        self.caret = at.min(self.chars.len());
        if !selecting {
            self.anchor = self.caret;
        }
        self.typing = false;
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.chars.len();
    }

    /// Seleciona a palavra (ou o separador) em volta de `at`.
    pub fn select_word(&mut self, at: usize) {
        let (from, to) = word_at(&self.chars, at);
        self.anchor = from;
        self.caret = to;
    }

    /// Troca a seleção por `text` (quebras de linha e outros controles ficam de fora).
    pub fn insert(&mut self, text: &str) -> bool {
        let new: Vec<char> = text.chars().filter(|c| !c.is_control()).collect();
        let (from, to) = self.selection();
        if new.is_empty() && from == to {
            return false;
        }
        let typing = new.len() == 1 && from == to;
        if !(typing && self.typing) {
            self.undo.push((self.chars.clone(), self.caret));
        }
        self.caret = from + new.len();
        self.anchor = self.caret;
        self.chars.splice(from..to, new);
        self.typing = typing;
        true
    }

    /// Apaga a seleção, ou o caractere de antes (`forward`: o de depois).
    pub fn delete(&mut self, forward: bool) -> bool {
        if self.caret == self.anchor {
            self.anchor = if forward {
                (self.caret + 1).min(self.chars.len())
            } else {
                self.caret.saturating_sub(1)
            };
        }
        self.typing = false;
        self.insert("")
    }

    pub fn undo(&mut self) -> bool {
        let Some((chars, caret)) = self.undo.pop() else {
            return false;
        };
        self.chars = chars;
        self.move_to(caret, false);
        true
    }
}

/// Começo e fim da palavra (letras e números) ou do trecho sem eles em volta de `at`.
pub fn word_at(chars: &[char], at: usize) -> (usize, usize) {
    if chars.is_empty() {
        return (0, 0);
    }
    let at = at.min(chars.len() - 1);
    let word = |c: &char| c.is_alphanumeric() || *c == '_';
    let kind = word(&chars[at]);
    let same = |c: &char| word(c) == kind && *c != '\n';
    let from = chars[..at]
        .iter()
        .rposition(|c| !same(c))
        .map_or(0, |i| i + 1);
    let to = chars[at..]
        .iter()
        .position(|c| !same(c))
        .map_or(chars.len(), |i| at + i);
    (from, to.max(from))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Combo,
    Entry,
    Browse,
    Text,
    Install,
    Uninstall,
}

const TAB_ORDER: [Focus; 6] = [
    Focus::Combo,
    Focus::Entry,
    Focus::Browse,
    Focus::Text,
    Focus::Install,
    Focus::Uninstall,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Install,
    Uninstall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl MenuItem {
    pub fn label(self) -> &'static str {
        match self {
            MenuItem::Cut => "Recortar",
            MenuItem::Copy => "Copiar",
            MenuItem::Paste => "Colar",
            MenuItem::SelectAll => "Selecionar tudo",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Popup {
    /// A lista de jogos aberta, com o item marcado.
    Games { marked: usize },
    /// Menu do botão direito, do campo ou do texto.
    Menu {
        target: Focus,
        x: i32,
        y: i32,
        marked: Option<usize>,
    },
}

/// Uma instalação ou volta pronta para rodar fora da janela.
pub struct Job {
    games: Games,
    index: usize,
    folder: PathBuf,
    data: Option<PathBuf>,
    running: Running,
    action: Action,
}

pub struct Outcome {
    action: Action,
    result: Result<String, String>,
    done: Vec<Change>,
}

impl Job {
    pub fn run(self) -> Outcome {
        let mut done = Vec::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let game = (self.games)().swap_remove(self.index);
            let data = self.data.clone().unwrap_or_else(|| nucleo::data_dir(&game));
            let mut setup = Setup::new(data);
            let running = |process: &str| (self.running)(process);
            setup.running = &running;
            let run = match self.action {
                Action::Install => nucleo::install,
                Action::Uninstall => nucleo::uninstall,
            };
            run(&game, &self.folder, &setup, &mut done).map_err(|error| error.0)
        }))
        .unwrap_or_else(|panic| {
            // erro inesperado: mostrar em vez de sumir
            let why = panic
                .downcast_ref::<&str>()
                .map(|text| text.to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            Err(format!("Erro inesperado: {why}"))
        });
        Outcome {
            action: self.action,
            result,
            done,
        }
    }
}

pub const OTHER_VERSION: &str =
    "A tradução instalada é de outra versão. Para trocar pela deste programa, \
                                 clique em \"Instalar tradução\".";

/// A conferência de qual versão está instalada, para rodar fora da janela: monta a tradução na memória.
pub struct Check {
    games: Games,
    index: usize,
    folder: PathBuf,
    data: Option<PathBuf>,
    ticket: u32,
}

pub struct Checked {
    ticket: u32,
    same: Option<bool>,
}

impl Check {
    pub fn run(self) -> Checked {
        let same = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let game = (self.games)().swap_remove(self.index);
            let data = self.data.clone().unwrap_or_else(|| nucleo::data_dir(&game));
            nucleo::same_version(&game, &self.folder, &data)
        }))
        .unwrap_or(None);
        Checked {
            ticket: self.ticket,
            same,
        }
    }
}

pub struct Model {
    factory: Games,
    pub games: Vec<Game>,
    find: Find,
    data: Option<PathBuf>,
    pub running: Running,
    pub game: usize,
    pub field: Field,
    pub status: Status,
    /// O que a caixa mostra: o que vai acontecer ou, depois do clique, o que foi feito.
    pub content: String,
    pub failed: bool,
    pub focus: Focus,
    pub popup: Option<Popup>,
    pub busy: bool,
    /// O diálogo de pasta aberto, pelo número: a resposta de um abandonado não vale mais.
    pub browsing: Option<u32>,
    dialogs: u32,
    /// A tradução deste programa está instalada inteira: é o sinal verde, e instalar fica desligado.
    pub installed: bool,
    /// A conferência esperando para rodar, e o número da que ainda vale.
    check: Option<Check>,
    checking: Option<u32>,
    checks: u32,
    /// O foco ainda é o que a janela escolheu ao abrir.
    auto_focus: bool,
    /// Deslocamento do desenho numa janela menor que ele.
    pub pan: (i32, i32),
    /// Seleção na caixa de texto: (onde começou, onde está), em caracteres do texto mostrado.
    pub text_selection: (usize, usize),
    pub scroll: i32,
}

impl Model {
    pub fn new(factory: Games, find: Find, data: Option<PathBuf>, running: Running) -> Self {
        let games = factory();
        let found = games
            .iter()
            .enumerate()
            .find_map(|(i, game)| find(game).map(|dir| (i, dir)));
        let mut model = Model {
            factory,
            games,
            find,
            data,
            running,
            game: 0,
            field: Field::default(),
            status: Status {
                code: Code::SemPasta,
                message: String::new(),
                can_install: false,
                can_uninstall: false,
            },
            content: String::new(),
            failed: false,
            focus: Focus::Browse,
            popup: None,
            busy: false,
            browsing: None,
            dialogs: 0,
            installed: false,
            check: None,
            checking: None,
            checks: 0,
            auto_focus: false,
            pan: (0, 0),
            text_selection: (0, 0),
            scroll: 0,
        };
        if let Some((game, dir)) = found {
            model.game = game;
            model.field.set_path(&dir);
        }
        model.refresh(None, false);
        if model.enabled(Focus::Install) {
            model.focus = Focus::Install;
        }
        model.auto_focus = model.checking.is_some();
        model
    }

    pub fn current(&self) -> &Game {
        &self.games[self.game]
    }

    fn data_dir(&self) -> PathBuf {
        self.data
            .clone()
            .unwrap_or_else(|| nucleo::data_dir(self.current()))
    }

    pub fn enabled(&self, focus: Focus) -> bool {
        // com o diálogo de pasta aberto, a pasta ainda pode mudar: nada de gravar
        let free = !self.busy && self.browsing.is_none();
        match focus {
            // enquanto confere não se sabe se há o que instalar
            Focus::Install => free && self.status.can_install && self.checking.is_none(),
            Focus::Uninstall => free && self.status.can_uninstall,
            Focus::Browse => free,
            Focus::Combo | Focus::Entry | Focus::Text => true,
        }
    }

    /// O botão com a borda de padrão: o que está em foco ou, sem botão em foco, o de instalar.
    pub fn default_button(&self) -> Option<Focus> {
        let chosen = match self.focus {
            Focus::Browse | Focus::Install | Focus::Uninstall if self.enabled(self.focus) => {
                self.focus
            }
            _ => Focus::Install,
        };
        self.enabled(chosen).then_some(chosen)
    }

    pub fn refresh(&mut self, result: Option<String>, failed: bool) {
        let folder = self.field.folder();
        let data = self.data_dir();
        self.status = nucleo::status(self.current(), &folder, &data);
        self.content = result.unwrap_or_else(|| nucleo::describe(self.current(), &folder, &data));
        self.failed = failed;
        self.text_selection = (0, 0);
        self.scroll = 0;
        self.installed = false;
        (self.check, self.checking) = (None, None);
        if self.status.code == Code::Traduzido {
            self.checks += 1;
            self.checking = Some(self.checks);
            self.check = Some(Check {
                games: self.factory.clone(),
                index: self.game,
                folder,
                data: self.data.clone(),
                ticket: self.checks,
            });
        }
        self.settle_focus();
    }

    /// Ao voltar para a janela: a loja pode ter mexido no jogo. Só refaz se a situação mudou, para não apagar o
    /// texto do resultado.
    pub fn look_again(&mut self) {
        if self.busy || self.browsing.is_some() {
            return;
        }
        let folder = self.field.folder();
        if nucleo::status(self.current(), &folder, &self.data_dir()).code != self.status.code {
            self.refresh(None, false);
        }
    }

    /// O confere verde só vai na frente da frase de instalada: outro aviso no lugar dela fica sem ele.
    pub fn shows_mark(&self) -> bool {
        self.installed && self.status.message == "Tradução instalada."
    }

    /// A conferência pedida pela última mudança, se houver: quem chama roda e devolve a [`Model::checked`].
    pub fn take_check(&mut self) -> Option<Check> {
        self.check.take()
    }

    pub fn checked(&mut self, checked: Checked) {
        if self.busy || self.checking != Some(checked.ticket) {
            return;
        }
        self.checking = None;
        match checked.same {
            Some(true) => {
                self.installed = true;
                self.status.can_install = false;
            }
            Some(false) if self.status.message != NO_DIALOG => {
                self.status.message = OTHER_VERSION.to_string();
            }
            _ => {}
        }
        if self.auto_focus && self.enabled(Focus::Install) {
            self.focus = Focus::Install;
        }
        self.auto_focus = false;
        self.settle_focus();
    }

    /// Foco em instalar ou voltar desligado vai para o texto, onde Enter e Espaço não fazem nada.
    fn settle_focus(&mut self) {
        let button = matches!(self.focus, Focus::Install | Focus::Uninstall);
        if button && !self.busy && self.browsing.is_none() && !self.enabled(self.focus) {
            self.focus = Focus::Text;
        }
    }

    pub fn select_game(&mut self, index: usize) {
        if self.busy || index >= self.games.len() || index == self.game {
            return;
        }
        self.game = index;
        self.browsing = None;
        let found = (self.find)(self.current()).unwrap_or_default();
        self.field.set_path(&found);
        self.refresh(None, false);
    }

    /// Depois de o texto do campo mudar.
    pub fn folder_changed(&mut self) {
        // quem digita ou cola desistiu do diálogo: assim um que nunca responda não prende os botões
        self.browsing = None;
        self.refresh(None, false);
    }

    /// Começa a escolher a pasta; o número volta junto com a resposta. None se o botão está desligado.
    pub fn browse(&mut self) -> Option<u32> {
        if !self.enabled(Focus::Browse) {
            return None;
        }
        self.auto_focus = false;
        self.dialogs += 1;
        self.browsing = Some(self.dialogs);
        self.browsing
    }

    /// A resposta do diálogo: a pasta, ou nada (desistência, ou não há diálogo: `missing`).
    pub fn dialog_answer(&mut self, ticket: u32, chosen: Option<PathBuf>, missing: bool) {
        if self.browsing != Some(ticket) {
            return;
        }
        self.browsing = None;
        if self.busy {
            return;
        }
        if let Some(folder) = chosen {
            self.set_folder(&folder);
        } else if missing {
            self.no_dialog();
        }
    }

    pub fn set_folder(&mut self, path: &Path) {
        self.field.set_path(path);
        self.folder_changed();
    }

    /// Sem o diálogo de escolher pasta: diz na janela o que fazer.
    pub fn no_dialog(&mut self) {
        self.status.message = NO_DIALOG.to_string();
    }

    /// Começa a instalar ou voltar; None se o botão está desligado.
    pub fn start(&mut self, action: Action) -> Option<Job> {
        let button = match action {
            Action::Install => Focus::Install,
            Action::Uninstall => Focus::Uninstall,
        };
        if !self.enabled(button) {
            return None;
        }
        self.busy = true;
        self.popup = None;
        Some(Job {
            games: self.factory.clone(),
            index: self.game,
            folder: self.field.folder(),
            data: self.data.clone(),
            running: self.running.clone(),
            action,
        })
    }

    pub fn finish(&mut self, outcome: Outcome) {
        self.busy = false;
        let Outcome {
            action,
            result,
            done,
        } = outcome;
        match result {
            Ok(message) => {
                let text = self.success(action, message, &done);
                self.refresh(Some(text), false);
            }
            Err(message) => {
                let text = failure(message, &done);
                self.refresh(Some(text), true);
            }
        }
    }

    fn success(&self, action: Action, message: String, done: &[Change]) -> String {
        let mut parts = vec![
            message,
            "O que foi feito agora:".into(),
            nucleo::report(done),
        ];
        if action == Action::Uninstall {
            parts.push(
                "Nada foi criado nem apagado. A cópia do original e a anotação continuam guardadas em:"
                    .into(),
            );
            parts.push(format!("    {}", self.data_dir().display()));
        } else {
            if !done.iter().any(|c| c.role == nucleo::Role::Copia) {
                parts.push("A cópia do original já estava guardada e não foi mexida.".into());
            }
            parts.push("Nenhum outro arquivo foi criado ou alterado.".into());
        }
        parts.join("\n")
    }

    /// Passa o foco adiante (ou atrás), pulando botão desligado.
    pub fn tab(&mut self, back: bool) {
        let count = TAB_ORDER.len();
        let mut at = TAB_ORDER.iter().position(|&f| f == self.focus).unwrap_or(0);
        for _ in 0..count {
            at = (at + if back { count - 1 } else { 1 }) % count;
            if self.enabled(TAB_ORDER[at]) {
                break;
            }
        }
        self.set_focus(TAB_ORDER[at]);
        if self.focus == Focus::Entry {
            self.field.select_all(); // como no Tk, chegar pelo Tab seleciona o caminho
        }
    }

    pub fn set_focus(&mut self, focus: Focus) {
        self.auto_focus = false;
        if self.focus == Focus::Entry && focus != Focus::Entry {
            self.field.anchor = self.field.caret;
        }
        self.focus = focus;
    }
}

fn failure(message: String, done: &[Change]) -> String {
    if done.is_empty() {
        return format!("{message}\nNenhum arquivo foi criado ou alterado.");
    }
    [
        message,
        "Antes de parar, o programa gravou:".into(),
        nucleo::report(done),
        "Nenhum outro arquivo ficou criado ou alterado.".into(),
    ]
    .join("\n")
}
