//! Teclado e mouse. O que depende do sistema (área de transferência, diálogo, fechar) volta como pedido.

use std::time::{Duration, Instant};

use super::fonts::Fonts;
use super::model::{word_at, Action, Focus, MenuItem, Model, Popup};
use super::view::{menu_items, shown_text, Layout, Pressed};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Tab,
    Enter,
    Space,
    Escape,
    Menu,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Backspace,
    Delete,
    /// Letra com Ctrl.
    Ctrl(char),
    /// Texto digitado, já com o acento da tecla morta.
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Nothing,
    Browse,
    Start(Action),
    Copy(String),
    /// Ler a área de transferência e chamar [`Input::paste`].
    Paste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drag {
    Entry,
    Text,
    Thumb(i32), // distância do ponto clicado ao topo do cursor da barra
    Button(Focus, Pressed),
    Arrow(Pressed),
}

#[derive(Default)]
pub struct Input {
    drag: Option<Drag>,
    /// Onde o ponteiro está na janela; no desenho soma-se o deslocamento, que muda sem o mouse se mexer.
    mouse: (i32, i32),
    last_click: Option<(Instant, i32, i32)>,
}

const LINE: f32 = 19.0;

fn action_of(focus: Focus) -> Action {
    if focus == Focus::Uninstall {
        Action::Uninstall
    } else {
        Action::Install
    }
}

impl Input {
    /// O botão afundado agora.
    pub fn pressed(&self, model: &Model, layout: &Layout) -> Pressed {
        let (x, y) = self.at(model);
        match self.drag {
            Some(Drag::Button(focus, pressed)) => {
                let rect = match focus {
                    Focus::Browse => layout.browse,
                    Focus::Uninstall => layout.uninstall,
                    _ => layout.install,
                };
                if rect.contains(x, y) {
                    pressed
                } else {
                    Pressed::Nothing
                }
            }
            Some(Drag::Arrow(pressed)) => pressed,
            _ => Pressed::Nothing,
        }
    }

    /// O ponto do desenho sob o ponteiro.
    pub fn at(&self, model: &Model) -> (i32, i32) {
        (self.mouse.0 + model.pan.0, self.mouse.1 + model.pan.1)
    }

    pub fn scroll_by(&self, model: &mut Model, layout: &Layout, pixels: f32) {
        model.scroll = (model.scroll + pixels.round() as i32).clamp(0, layout.scroll_max);
    }

    /// Roda do mouse: linhas (positivo: para cima).
    pub fn wheel(&self, model: &mut Model, layout: &Layout, lines: f32) {
        self.touch(model, layout, lines * 2.0 * LINE * layout.scale);
    }

    /// O mesmo em pixels, como o touchpad manda (positivo: para cima). Sobre a caixa rola o texto; fora
    /// dela, numa janela menor que o desenho, desloca o desenho.
    pub fn touch(&self, model: &mut Model, layout: &Layout, pixels: f32) {
        let by = -pixels;
        let (x, y) = self.at(model);
        let over_text = layout.scroll_max > 0 && layout.text.contains(x, y);
        if !over_text && layout.pan_max().1 > 0 {
            model.pan = layout.clamp_pan((model.pan.0, model.pan.1 + by.round() as i32));
        } else {
            self.scroll_by(model, layout, by);
        }
    }

    fn selection_text(model: &Model) -> String {
        match model.focus {
            Focus::Entry => model.field.selected(),
            _ => {
                let (a, b) = model.text_selection;
                let text = shown_text(&model.content);
                let (from, to) = (a.min(b).min(text.len()), a.max(b).min(text.len()));
                text[from..to].iter().collect()
            }
        }
    }

    fn copy(model: &Model) -> Request {
        let text = Self::selection_text(model);
        if text.is_empty() {
            Request::Nothing
        } else {
            Request::Copy(text)
        }
    }

    fn select_all(model: &mut Model) {
        match model.focus {
            Focus::Entry => model.field.select_all(),
            Focus::Text => model.text_selection = (0, shown_text(&model.content).len()),
            _ => {}
        }
    }

    pub fn paste(&self, model: &mut Model, text: &str) {
        if model.focus == Focus::Entry && !model.busy {
            // um caminho copiado de um terminal costuma vir com a quebra de linha no fim
            if model.field.insert(text.trim_end_matches(['\r', '\n'])) {
                model.folder_changed();
            }
        }
    }

    fn menu_choice(model: &mut Model, item: MenuItem) -> Request {
        match item {
            MenuItem::Copy => Self::copy(model),
            MenuItem::Cut => Self::cut(model),
            MenuItem::Paste => Request::Paste,
            MenuItem::SelectAll => {
                Self::select_all(model);
                Request::Nothing
            }
        }
    }

    fn cut(model: &mut Model) -> Request {
        if model.focus != Focus::Entry || model.busy {
            return Request::Nothing;
        }
        let request = Self::copy(model);
        if request != Request::Nothing && model.field.insert("") {
            model.folder_changed();
        }
        request
    }

    fn open_menu(model: &mut Model, target: Focus, x: i32, y: i32) {
        model.set_focus(target);
        model.popup = Some(Popup::Menu {
            target,
            x,
            y,
            marked: None,
        });
    }

    fn popup_key(model: &mut Model, layout: &Layout, key: &Key) -> Request {
        let Some(popup) = model.popup.clone() else {
            return Request::Nothing;
        };
        let count = match &popup {
            Popup::Games { .. } => model.games.len(),
            Popup::Menu { target, .. } => menu_items(*target).len(),
        };
        let step = |marked: Option<usize>, down: bool| match (marked, down) {
            (None, true) => 0,
            (None, false) => count - 1,
            (Some(i), true) => (i + 1).min(count - 1),
            (Some(i), false) => i.saturating_sub(1),
        };
        match (key, popup) {
            (Key::Escape, _) => model.popup = None,
            (Key::Tab, _) => {
                model.popup = None;
                model.tab(false);
                model.pan = layout.reveal(model.focus, model.pan);
            }
            (Key::Up | Key::Down, Popup::Games { marked }) => {
                model.popup = Some(Popup::Games {
                    marked: step(Some(marked), *key == Key::Down),
                });
            }
            (
                Key::Up | Key::Down,
                Popup::Menu {
                    target,
                    x,
                    y,
                    marked,
                },
            ) => {
                model.popup = Some(Popup::Menu {
                    target,
                    x,
                    y,
                    marked: Some(step(marked, *key == Key::Down)),
                });
            }
            (Key::Enter | Key::Space, Popup::Games { marked }) => {
                model.popup = None;
                model.select_game(marked);
            }
            (Key::Enter | Key::Space, Popup::Menu { target, marked, .. }) => {
                model.popup = None;
                if let Some(i) = marked {
                    return Self::menu_choice(model, menu_items(target)[i]);
                }
            }
            _ => {}
        }
        Request::Nothing
    }

    fn entry_key(model: &mut Model, key: &Key, shift: bool, ctrl: bool) -> Request {
        let field = &mut model.field;
        let (from, to) = field.selection();
        let len = field.chars.len();
        let changed = match key {
            Key::Left | Key::Right => {
                let right = *key == Key::Right;
                let at = if ctrl {
                    let near = if right {
                        field.caret
                    } else {
                        field.caret.saturating_sub(1)
                    };
                    let (start, end) = word_at(&field.chars, near);
                    if right {
                        end
                    } else {
                        start
                    }
                } else if from != to && !shift {
                    // sem Shift, a seta desfaz a seleção na ponta do lado dela
                    if right {
                        to
                    } else {
                        from
                    }
                } else if right {
                    field.caret + 1
                } else {
                    field.caret.saturating_sub(1)
                };
                field.move_to(at, shift);
                false
            }
            Key::Home | Key::Up => {
                field.move_to(0, shift);
                false
            }
            Key::End | Key::Down => {
                field.move_to(len, shift);
                false
            }
            _ if model.busy => false,
            Key::Backspace => field.delete(false),
            Key::Delete => field.delete(true),
            Key::Space => field.insert(" "),
            Key::Text(text) => field.insert(text),
            _ => false,
        };
        if changed {
            model.folder_changed();
        }
        Request::Nothing
    }

    pub fn key(
        &mut self,
        model: &mut Model,
        layout: &Layout,
        key: Key,
        shift: bool,
        ctrl: bool,
    ) -> Request {
        if model.popup.is_some() {
            return Self::popup_key(model, layout, &key);
        }
        match key {
            Key::Tab => {
                model.tab(shift);
                model.pan = layout.reveal(model.focus, model.pan);
            }
            Key::Escape => {}
            Key::Ctrl('a') => Self::select_all(model),
            Key::Ctrl('c') => return Self::copy(model),
            Key::Ctrl('x') => return Self::cut(model),
            Key::Ctrl('v') if model.focus == Focus::Entry => return Request::Paste,
            Key::Ctrl('z') if model.focus == Focus::Entry && !model.busy => {
                if model.field.undo() {
                    model.folder_changed();
                }
            }
            Key::Menu if matches!(model.focus, Focus::Entry | Focus::Text) => {
                let rect = if model.focus == Focus::Entry {
                    layout.entry
                } else {
                    layout.text
                };
                Self::open_menu(model, model.focus, rect.x + 8, rect.y + 8);
            }
            key => match model.focus {
                Focus::Entry => return Self::entry_key(model, &key, shift, ctrl),
                Focus::Combo => {
                    if matches!(key, Key::Down | Key::Up | Key::Enter | Key::Space) && !model.busy {
                        model.popup = Some(Popup::Games { marked: model.game });
                    }
                }
                Focus::Text => {
                    let page = (layout.text.h as f32).max(LINE);
                    let line = LINE * layout.scale;
                    let by = match key {
                        Key::Up => -line,
                        Key::Down => line,
                        Key::PageUp => -page,
                        Key::PageDown => page,
                        Key::Home => -(layout.content_height as f32),
                        Key::End => layout.content_height as f32,
                        _ => 0.0,
                    };
                    self.scroll_by(model, layout, by);
                }
                focus => {
                    if matches!(key, Key::Enter | Key::Space) && model.enabled(focus) {
                        return match focus {
                            Focus::Browse => Request::Browse,
                            _ => Request::Start(action_of(focus)),
                        };
                    }
                }
            },
        }
        Request::Nothing
    }

    pub fn right_click(&mut self, model: &mut Model, layout: &Layout) {
        let (x, y) = self.at(model);
        model.popup = None;
        if layout.entry.contains(x, y) {
            Self::open_menu(model, Focus::Entry, x, y);
        } else if layout.frame.contains(x, y) {
            Self::open_menu(model, Focus::Text, x, y);
        }
    }

    pub fn press(&mut self, model: &mut Model, layout: &Layout, fonts: &mut Fonts) -> Request {
        let (x, y) = self.at(model);
        let double = self.last_click.take().is_some_and(|(when, lx, ly)| {
            when.elapsed() < Duration::from_millis(400) && (x - lx).abs() < 5 && (y - ly).abs() < 5
        });
        if !double {
            self.last_click = Some((Instant::now(), x, y));
        }
        if let Some(popup) = model.popup.clone() {
            let items = layout.popup_items(model, fonts).1;
            model.popup = None;
            if let Some(i) = items.iter().position(|(_, rect)| rect.contains(x, y)) {
                match popup {
                    Popup::Games { .. } => model.select_game(i),
                    Popup::Menu { target, .. } => {
                        return Self::menu_choice(model, menu_items(target)[i])
                    }
                }
            }
            return Request::Nothing;
        }
        if layout.combo.contains(x, y) {
            model.set_focus(Focus::Combo);
            if !model.busy {
                model.popup = Some(Popup::Games { marked: model.game });
            }
        } else if layout.entry.contains(x, y) {
            model.set_focus(Focus::Entry);
            let at = layout.entry_at(model, fonts, x);
            if double {
                model.field.select_word(at);
            } else {
                model.field.move_to(at, false);
                self.drag = Some(Drag::Entry);
            }
        } else if let Some(bar) = layout.scrollbar.as_ref().filter(|bar| {
            [bar.up, bar.down, bar.trough]
                .iter()
                .any(|r| r.contains(x, y))
        }) {
            let line = LINE * layout.scale;
            if bar.up.contains(x, y) {
                self.drag = Some(Drag::Arrow(Pressed::ArrowUp));
                self.scroll_by(model, layout, -line);
            } else if bar.down.contains(x, y) {
                self.drag = Some(Drag::Arrow(Pressed::ArrowDown));
                self.scroll_by(model, layout, line);
            } else if bar.thumb.contains(x, y) {
                self.drag = Some(Drag::Thumb(y - bar.thumb.y));
            } else {
                let page = layout.text.h as f32;
                let by = if y < bar.thumb.y { -page } else { page };
                self.scroll_by(model, layout, by);
            }
        } else if layout.text.contains(x, y) {
            model.set_focus(Focus::Text);
            let at = layout.text_at(fonts, model.scroll, x, y);
            if double {
                let text = shown_text(&model.content);
                model.text_selection = word_at(&text, at);
            } else {
                model.text_selection = (at, at);
                self.drag = Some(Drag::Text);
            }
        } else {
            for (focus, rect, pressed) in [
                (Focus::Browse, layout.browse, Pressed::Browse),
                (Focus::Install, layout.install, Pressed::Install),
                (Focus::Uninstall, layout.uninstall, Pressed::Uninstall),
            ] {
                if rect.contains(x, y) && model.enabled(focus) {
                    // como no tkinter, o clique no botão não tira o foco de onde está
                    self.drag = Some(Drag::Button(focus, pressed));
                }
            }
        }
        Request::Nothing
    }

    pub fn release(&mut self, model: &Model, layout: &Layout) -> Request {
        let inside = self.pressed(model, layout) != Pressed::Nothing;
        match self.drag.take() {
            Some(Drag::Button(focus, _)) if inside && model.enabled(focus) => match focus {
                Focus::Browse => Request::Browse,
                _ => Request::Start(action_of(focus)),
            },
            _ => Request::Nothing,
        }
    }

    pub fn motion(
        &mut self,
        model: &mut Model,
        layout: &Layout,
        fonts: &mut Fonts,
        x: i32,
        y: i32,
    ) {
        self.mouse = (x, y);
        let (x, y) = self.at(model);
        if model.popup.is_some() {
            let items = layout.popup_items(model, fonts).1;
            if let Some(i) = items.iter().position(|(_, rect)| rect.contains(x, y)) {
                match &mut model.popup {
                    Some(Popup::Games { marked }) => *marked = i,
                    Some(Popup::Menu { marked, .. }) => *marked = Some(i),
                    None => {}
                }
            }
            return;
        }
        match self.drag {
            Some(Drag::Entry) => {
                let at = layout.entry_at(model, fonts, x);
                model.field.move_to(at, true);
            }
            Some(Drag::Text) => {
                // arrastar para fora rola a caixa
                if y < layout.text.y || y > layout.text.bottom() {
                    let by = (LINE * layout.scale) * if y < layout.text.y { -1.0 } else { 1.0 };
                    self.scroll_by(model, layout, by);
                }
                model.text_selection.1 = layout.text_at(fonts, model.scroll, x, y);
            }
            Some(Drag::Thumb(grab)) => {
                if let Some(bar) = &layout.scrollbar {
                    let room = (bar.trough.h - bar.thumb.h).max(1);
                    let top = (y - grab - bar.trough.y).clamp(0, room);
                    model.scroll =
                        (i64::from(top) * i64::from(layout.scroll_max) / i64::from(room)) as i32;
                }
            }
            _ => {}
        }
    }
}
