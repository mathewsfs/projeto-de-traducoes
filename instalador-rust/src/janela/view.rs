//! Onde cada coisa fica e como é desenhada. As medidas são as da janela em Python a 96 dpi, multiplicadas
//! pela escala da tela.

use super::canvas::*;
use super::fonts::{Face, Fonts};
use super::model::{Focus, MenuItem, Model, Popup};

pub const WIDTH: i32 = 729;
/// Abaixo disto o desenho não encolhe mais: a janela passa a mostrar uma parte dele e rolar.
const MIN_WIDTH: i32 = 330;
/// O sistema pode dar a janela um ou dois pixels mais baixa que o pedido (escala fracionada).
const SLACK: i32 = 2;
/// Abaixo disto a assinatura não cabe ao lado dos botões e desce para baixo deles.
const NARROW: i32 = 510;
const LINE: i32 = 19; // altura de uma linha de texto
const HEADING_GAP: i32 = 6;

/// O confere de "instalado" (13) e a folga até a frase (8).
const CHECK: i32 = 13 + 8;

/// Uma linha já quebrada da caixa de texto.
#[derive(Debug, Clone)]
pub struct TextLine {
    pub start: usize, // posição no texto mostrado, em caracteres
    pub chars: Vec<char>,
    pub y: i32, // a partir do começo do conteúdo
    pub height: i32,
    pub indent: i32,
    pub face: Face,
    pub color: u32,
    pub error: bool,
}

pub struct Scrollbar {
    pub up: Rect,
    pub down: Rect,
    pub trough: Rect,
    pub thumb: Rect,
}

pub struct Layout {
    pub scale: f32,
    /// Tamanho do desenho, que numa janela pequena é maior que ela.
    pub width: i32,
    pub height: i32,
    pub window: (i32, i32),
    pub narrow: bool,
    pub combo: Rect,
    pub entry: Rect,
    pub browse: Rect,
    pub status: Rect,
    pub status_lines: Vec<String>,
    pub frame: Rect,
    pub text: Rect,
    pub lines: Vec<TextLine>,
    pub content_height: i32,
    pub scroll_max: i32,
    pub scrollbar: Option<Scrollbar>,
    pub separator: i32,
    pub install: Rect,
    pub uninstall: Rect,
}

fn scaled(value: i32, scale: f32) -> i32 {
    (value as f32 * scale).round() as i32
}

/// Quebra em palavras, como o Tk; palavra maior que a linha é quebrada por letra.
fn wrap(fonts: &mut Fonts, text: &[char], face: Face, scale: f32, max: i32) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let (mut start, mut width) = (0, 0);
    let mut word = 0; // onde começou a palavra atual
    for (i, &c) in text.iter().enumerate() {
        let advance = fonts.advance(c, face, scale);
        if width + advance > max && c != ' ' && i > start {
            let cut = if word > start { word } else { i };
            lines.push((start, cut));
            start = cut;
            width = text[start..i]
                .iter()
                .map(|&c| fonts.advance(c, face, scale))
                .sum();
        }
        width += advance;
        if c == ' ' {
            word = i + 1;
        }
    }
    lines.push((start, text.len()));
    lines
}

/// As linhas da caixa e a altura do conteúdo.
fn text_lines(
    fonts: &mut Fonts,
    content: &str,
    failed: bool,
    scale: f32,
    width: i32,
) -> (Vec<TextLine>, i32) {
    let mut lines = Vec::new();
    let (mut start, mut y) = (0, 0);
    for (number, paragraph) in content.split('\n').enumerate() {
        let error = failed && number == 0;
        let path = paragraph.starts_with("    ");
        let heading = !path && paragraph.ends_with(':');
        let chars: Vec<char> = paragraph.trim().chars().collect();
        let face = if error || heading {
            Face::Bold
        } else {
            Face::Regular
        };
        let color = match (error, path) {
            (true, _) => ERROR,
            (false, true) => PATH_INK,
            _ => INK,
        };
        let indent = if path && !error { scaled(18, scale) } else { 0 };
        let gap = if heading && !error {
            scaled(HEADING_GAP, scale)
        } else {
            0
        };
        for (i, (from, to)) in wrap(fonts, &chars, face, scale, width - indent)
            .into_iter()
            .enumerate()
        {
            let height = scaled(LINE, scale) + if i == 0 { gap } else { 0 };
            lines.push(TextLine {
                start: start + from,
                chars: chars[from..to].to_vec(),
                y,
                height,
                indent,
                face,
                color,
                error,
            });
            y += height;
        }
        start += chars.len() + 1;
    }
    (lines, y)
}

/// O texto como aparece na caixa (sem as margens), para selecionar e copiar.
pub fn shown_text(content: &str) -> Vec<char> {
    content
        .split('\n')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .chars()
        .collect()
}

/// `size`: o tamanho atual da janela, ou None para calcular o natural. `screen`: altura da tela.
pub fn layout(
    model: &Model,
    fonts: &mut Fonts,
    scale: f32,
    size: Option<(i32, i32)>,
    screen: i32,
) -> Layout {
    let s = |v| scaled(v, scale);
    let width = size.map_or(s(WIDTH), |size| size.0.max(s(MIN_WIDTH)));
    let narrow = width < s(NARROW);
    let footer = if narrow { s(22) } else { 0 };
    let (left, inner) = (s(14), width - s(28));
    let right = left + inner;
    let browse = Rect::new(right - s(125), s(107), s(125), s(34));

    let status_width = inner - s(34) - if model.shows_mark() { s(CHECK) } else { 0 };
    let message: Vec<char> = model.status.message.chars().collect();
    let status_lines: Vec<String> = wrap(fonts, &message, Face::Status, scale, status_width)
        .into_iter()
        .map(|(from, to)| message[from..to].iter().collect())
        .collect();
    let status = Rect::new(
        left,
        s(155),
        inner,
        s(10) + s(21) * status_lines.len() as i32,
    );

    let frame_top = status.bottom() + s(6);
    let border = s(3); // duas molduras e um pixel de folga
    let text_width = inner - 2 * border;
    let padding = (s(12), s(10)); // horizontal (realce e margem) e vertical
    let others = frame_top + s(14 + 2 + 10 + 34 + 14) + footer + 2 * border + 2 * padding.1;
    // três linhas de texto, no mínimo
    let size_height = size.map(|size| size.1.max(others + 3 * s(LINE) - SLACK));
    let room = screen - s(80) - others;
    let lines_for = |content_height: i32| (content_height + s(LINE) - 1) / s(LINE);

    let mut bar = false;
    let (lines, content_height) = loop {
        let usable = text_width - 2 * padding.0 - if bar { s(16) } else { 0 };
        let (lines, height) = text_lines(fonts, &model.content, model.failed, scale, usable);
        let visible = match size_height {
            Some(h) => (h + SLACK - others) / s(LINE),
            None => lines_for(height).min(room / s(LINE)),
        };
        if bar || lines_for(height) <= visible.max(3) {
            break (lines, height);
        }
        bar = true;
    };
    let natural_text =
        s(LINE) * lines_for(content_height).min(room / s(LINE)).max(3) + 2 * padding.1;
    let height = size_height.unwrap_or(others - 2 * padding.1 + natural_text);
    let text_height = height - (others - 2 * padding.1);
    let frame = Rect::new(left, frame_top, inner, text_height + 2 * border);
    let mut text = frame.shrink(border);
    // sem barra não há o que rolar, mesmo que falte a folga
    let scroll_max = if bar {
        (content_height - (text.h - 2 * padding.1)).max(0)
    } else {
        0
    };
    let scrollbar = bar.then(|| {
        text.w -= s(16);
        let side = s(16);
        let x = text.right();
        let up = Rect::new(x, text.y, side, side);
        let down = Rect::new(x, text.bottom() - side, side, side);
        let trough = Rect::new(x, up.bottom(), side, (down.y - up.bottom()).max(0));
        let shown = text.h - 2 * padding.1;
        let length = (trough.h * shown / content_height.max(1))
            .max(side)
            .min(trough.h);
        let offset = (trough.h - length) * model.scroll.clamp(0, scroll_max) / scroll_max.max(1);
        let thumb = Rect::new(x, trough.y + offset, side, length);
        Scrollbar {
            up,
            down,
            trough,
            thumb,
        }
    });

    let separator = frame.bottom() + s(14);
    let buttons = separator + s(12);
    let (install, uninstall) = if narrow {
        let half = (inner - s(6)) / 2;
        (
            Rect::new(left, buttons, half, s(34)),
            Rect::new(right - half, buttons, half, s(34)),
        )
    } else {
        let uninstall = Rect::new(right - s(173), buttons, s(173), s(34));
        let install = Rect::new(uninstall.x - s(6) - s(173), buttons, s(173), s(34));
        (install, uninstall)
    };
    Layout {
        scale,
        width,
        height,
        window: size.unwrap_or((width, height)),
        narrow,
        combo: Rect::new(left, s(39), inner, s(29)),
        entry: Rect::new(left, s(109), browse.x - s(6) - left, s(29)),
        browse,
        status,
        status_lines,
        frame,
        text,
        lines,
        content_height,
        scroll_max,
        scrollbar,
        separator,
        install,
        uninstall,
    }
}

impl Layout {
    fn s(&self, v: i32) -> i32 {
        scaled(v, self.scale)
    }

    /// Até onde o desenho pode ser deslocado; zero quando cabe inteiro na janela.
    pub fn pan_max(&self) -> (i32, i32) {
        (
            (self.width - self.window.0).max(0),
            (self.height - self.window.1).max(0),
        )
    }

    pub fn clamp_pan(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let max = self.pan_max();
        (x.clamp(0, max.0), y.clamp(0, max.1))
    }

    /// O deslocamento, o mais perto do atual, que deixa o controle à vista.
    pub fn reveal(&self, focus: Focus, pan: (i32, i32)) -> (i32, i32) {
        let rect = match focus {
            Focus::Combo => self.combo,
            Focus::Entry => self.entry,
            Focus::Browse => self.browse,
            Focus::Text => self.frame,
            Focus::Install => self.install,
            Focus::Uninstall => self.uninstall,
        };
        let margin = self.s(14);
        // se o controle é maior que a janela, vale o começo dele
        let axis = |at: i32, start: i32, end: i32, window: i32| {
            at.max(end + margin - window).min(start - margin)
        };
        self.clamp_pan((
            axis(pan.0, rect.x, rect.right(), self.window.0),
            axis(pan.1, rect.y, rect.bottom(), self.window.1),
        ))
    }

    /// Posição (na tela) do começo da linha: x e topo.
    fn line_origin(&self, line: &TextLine, scroll: i32) -> (i32, i32) {
        (
            self.text.x + self.s(12) + line.indent,
            self.text.y + self.s(10) + line.y - scroll,
        )
    }

    /// Caractere do texto mostrado mais perto do ponto.
    pub fn text_at(&self, fonts: &mut Fonts, scroll: i32, x: i32, y: i32) -> usize {
        let mut chosen = None;
        for line in &self.lines {
            chosen = Some(line);
            if y < self.line_origin(line, scroll).1 + line.height {
                break;
            }
        }
        let Some(line) = chosen else { return 0 };
        let start = self.line_origin(line, scroll).0;
        line.start + nearest(fonts, &line.chars, line.face, self.scale, x - start)
    }

    /// Quanto o campo está rolado: o bastante para o cursor aparecer.
    pub fn entry_scroll(&self, model: &Model, fonts: &mut Fonts) -> i32 {
        let before: String = model.field.chars[..model.field.caret].iter().collect();
        let caret = fonts.width(&before, Face::Regular, self.scale);
        let wanted = caret - (self.entry.w - self.s(10));
        // como no tkinter, o campo rola de letra em letra: a primeira à vista aparece inteira
        let mut scroll = 0;
        for &c in &model.field.chars {
            if scroll >= wanted {
                break;
            }
            scroll += fonts.advance(c, Face::Regular, self.scale);
        }
        scroll
    }

    /// Posição no campo mais perto do ponto.
    pub fn entry_at(&self, model: &Model, fonts: &mut Fonts, x: i32) -> usize {
        let start = self.entry.x + self.s(5) - self.entry_scroll(model, fonts);
        nearest(
            fonts,
            &model.field.chars,
            Face::Regular,
            self.scale,
            x - start,
        )
    }

    /// Os itens da lista aberta ou do menu, com o retângulo de cada um.
    pub fn popup_items(&self, model: &Model, fonts: &mut Fonts) -> (Rect, Vec<(String, Rect)>) {
        let row = self.s(LINE);
        let edge = self.s(2);
        let (area, labels): (Rect, Vec<String>) = match &model.popup {
            None => return (Rect::default(), Vec::new()),
            Some(Popup::Games { .. }) => {
                let labels: Vec<_> = model.games.iter().map(|g| g.title.to_string()).collect();
                let h = row * labels.len() as i32 + 2 * edge;
                (
                    Rect::new(self.combo.x, self.combo.bottom(), self.combo.w, h),
                    labels,
                )
            }
            Some(Popup::Menu { target, x, y, .. }) => {
                let labels: Vec<_> = menu_items(*target)
                    .iter()
                    .map(|item| item.label().to_string())
                    .collect();
                let widest = labels
                    .iter()
                    .map(|l| fonts.width(l, Face::Regular, self.scale))
                    .max()
                    .unwrap_or(0);
                let (w, h) = (
                    widest + self.s(32),
                    row * labels.len() as i32 + 2 * edge + self.s(2),
                );
                let x = (*x).min(self.width - w).max(0);
                let y = (*y).min(self.height - h).max(0);
                (Rect::new(x, y, w, h), labels)
            }
        };
        let inside = area.shrink(edge);
        let items = labels
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                (
                    label,
                    Rect::new(inside.x, inside.y + row * i as i32, inside.w, row),
                )
            })
            .collect();
        (area, items)
    }
}

pub fn menu_items(target: Focus) -> &'static [MenuItem] {
    if target == Focus::Entry {
        &[
            MenuItem::Cut,
            MenuItem::Copy,
            MenuItem::Paste,
            MenuItem::SelectAll,
        ]
    } else {
        &[MenuItem::Copy, MenuItem::SelectAll]
    }
}

fn nearest(fonts: &mut Fonts, chars: &[char], face: Face, scale: f32, x: i32) -> usize {
    let mut pen = 0;
    for (i, &c) in chars.iter().enumerate() {
        let advance = fonts.advance(c, face, scale);
        if x < pen + (advance + 1) / 2 {
            return i;
        }
        pen += advance;
    }
    chars.len()
}

/// O que o mouse está segurando, para o desenho afundar o botão.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pressed {
    #[default]
    Nothing,
    Browse,
    Install,
    Uninstall,
    ArrowUp,
    ArrowDown,
}

pub struct Screen {
    /// A janela do sistema está em foco: só então o contorno de foco aparece.
    pub active: bool,
    pub pressed: Pressed,
}

fn triangle(c: &mut Canvas, center_x: i32, top: i32, rows: i32, down: bool) {
    for i in 0..rows {
        let half = if down { rows - 1 - i } else { i };
        c.fill(Rect::new(center_x - half, top + i, 2 * half + 1, 1), INK);
    }
}

fn raised(c: &mut Canvas, r: Rect, pressed: bool) {
    c.fill(r, FACE);
    if pressed {
        c.bevel(r, (DARK, FIELD), (SHADOW, FACE));
    } else {
        c.bevel(r, (FIELD, DARK), (FACE, SHADOW));
    }
}

fn sunken_field(c: &mut Canvas, r: Rect, focused: bool) {
    c.fill(r, FIELD);
    if focused {
        c.bevel(r, (FOCUS_EDGE, FOCUS_EDGE), (FOCUS_EDGE, FOCUS_EDGE));
    } else {
        c.bevel(r, (0x999999, FIELD), (DARK, 0xe6e6e6));
    }
}

fn button(
    c: &mut Canvas,
    fonts: &mut Fonts,
    model: &Model,
    screen: &Screen,
    (which, rect, label): (Focus, Rect, &str),
    pressed: bool,
) {
    let line = c.line();
    let body = rect.shrink(line);
    if model.default_button() == Some(which) {
        c.frame(rect, DARK, DARK);
    }
    raised(c, body, pressed);
    let width = fonts.width(label, Face::Regular, c.scale);
    let x = rect.x + (rect.w - width) / 2;
    let baseline = rect.y + scaled(22, c.scale);
    if model.enabled(which) {
        c.text(fonts, label, Face::Regular, x, baseline, INK);
    } else {
        c.text(
            fonts,
            label,
            Face::Regular,
            x + line,
            baseline + line,
            FIELD,
        );
        c.text(fonts, label, Face::Regular, x, baseline, OFF);
    }
    if screen.active && model.focus == which {
        c.dotted(body.shrink(2 * line));
    }
}

/// Confere de traço cheio, uma coluna de cada vez para sair nítido em qualquer escala.
/// Caixa de 13 x 12, traço 4, bico em (4, 8).
fn check_mark(c: &mut Canvas, x: i32, y: i32) {
    let scale = c.scale;
    for i in 0..scaled(13, scale) {
        let u = ((i as f32 + 0.5) / scale - 0.5).clamp(0.0, 12.0);
        let top = if u <= 4.0 { 4.0 + u } else { 12.0 - u };
        let top = y + (top * scale).round() as i32;
        c.fill(Rect::new(x + i, top, 1, scaled(4, scale)), OK);
    }
}

fn draw_text(c: &mut Canvas, fonts: &mut Fonts, model: &Model, layout: &Layout, screen: &Screen) {
    let s = |v| scaled(v, layout.scale);
    let (from, to) = model.text_selection;
    let (from, to) = (from.min(to), from.max(to));
    let area = layout.text.shrink(s(2));
    c.clipped(area, |c| {
        for line in &layout.lines {
            let (x, top) = layout.line_origin(line, model.scroll);
            let end = line.start + line.chars.len();
            let baseline = top + line.height - s(4);
            if line.error {
                let width = line
                    .chars
                    .iter()
                    .map(|&ch| fonts.advance(ch, line.face, c.scale))
                    .sum::<i32>();
                c.frame(Rect::new(x, top, width + s(2), line.height), ERROR, ERROR);
            }
            // a quebra de parágrafo selecionada pinta até o fim da linha, como no Tk
            if from < to && from <= end && to > line.start {
                let mut pen = x;
                for (i, &ch) in line.chars.iter().enumerate() {
                    let advance = fonts.advance(ch, line.face, c.scale);
                    if (from..to).contains(&(line.start + i)) {
                        c.fill(Rect::new(pen, top, advance, line.height), SELECT);
                    }
                    pen += advance;
                }
                if from <= end && to > end {
                    let limit = layout.text.right() - s(12);
                    c.fill(Rect::new(pen, top, limit - pen, line.height), SELECT);
                }
                if from < line.start && line.indent > 0 {
                    c.fill(
                        Rect::new(x - line.indent, top, line.indent, line.height),
                        SELECT,
                    );
                }
            }
            let mut pen = x;
            for (i, &ch) in line.chars.iter().enumerate() {
                let selected = (from..to).contains(&(line.start + i));
                let color = if selected { FIELD } else { line.color };
                pen = c.text(fonts, &ch.to_string(), line.face, pen, baseline, color);
            }
        }
    });
    if screen.active && model.focus == Focus::Text {
        let t = c.line();
        c.frame(layout.text, INK, INK);
        c.frame(layout.text.shrink(t), INK, INK);
    }
}

pub fn draw(c: &mut Canvas, fonts: &mut Fonts, model: &Model, layout: &Layout, screen: &Screen) {
    let s = |v| scaled(v, layout.scale);
    let left = s(14);
    let line = c.line();
    c.fill(Rect::new(0, 0, layout.width, layout.height), FACE);
    c.text(fonts, "Jogo:", Face::Regular, s(16), s(32), INK);
    c.text(fonts, "Pasta do jogo:", Face::Regular, s(16), s(99), INK);

    // lista de jogos
    let combo = layout.combo;
    let focused = screen.active && model.focus == Focus::Combo;
    sunken_field(c, combo, false);
    if focused {
        c.fill(combo, SELECT);
        c.frame(combo, FOCUS_EDGE, FOCUS_EDGE);
        c.frame(combo.shrink(line), DARK, 0x8592b5);
    }
    let ink = if focused { FIELD } else { INK };
    let title = model.current().title;
    let room = Rect::new(combo.x, combo.y, combo.w - s(19), combo.h);
    c.clipped(room, |c| {
        c.text(fonts, title, Face::Regular, combo.x + s(5), s(59), ink);
    });
    let arrow = Rect::new(combo.right() - s(18), combo.y + s(2), s(16), s(25));
    c.fill(arrow, FACE);
    c.frame(arrow, FIELD, DARK);
    c.fill(
        Rect::new(arrow.x, arrow.y + line, line, arrow.h - line),
        SHADOW,
    );
    c.fill(
        Rect::new(arrow.x, arrow.bottom() - 2 * line, arrow.w - line, line),
        SHADOW,
    );
    triangle(c, arrow.x + s(7), arrow.y + s(10), s(5), true);

    // pasta do jogo
    let entry = layout.entry;
    let focused = screen.active && model.focus == Focus::Entry;
    sunken_field(c, entry, focused);
    let scroll = layout.entry_scroll(model, fonts);
    let visible = Rect::new(
        entry.x + s(5),
        entry.y + s(3),
        entry.w - s(10) + line,
        entry.h - s(6),
    );
    c.clipped(visible, |c| {
        let (from, to) = model.field.selection();
        let mut pen = entry.x + s(5) - scroll;
        for (i, &ch) in model.field.chars.iter().enumerate() {
            let advance = fonts.advance(ch, Face::Regular, c.scale);
            let selected = (from..to).contains(&i);
            if selected {
                c.fill(
                    Rect::new(pen, entry.y + s(4), advance, entry.h - s(8)),
                    SELECT,
                );
            }
            let color = if selected { FIELD } else { INK };
            c.text(fonts, &ch.to_string(), Face::Regular, pen, s(129), color);
            if focused && i == model.field.caret {
                c.fill(Rect::new(pen, entry.y + s(5), line, entry.h - s(10)), INK);
            }
            pen += advance;
        }
        if focused && model.field.caret == model.field.chars.len() {
            c.fill(Rect::new(pen, entry.y + s(5), line, entry.h - s(10)), INK);
        }
    });
    let browse = (Focus::Browse, layout.browse, "Procurar…");
    button(
        c,
        fonts,
        model,
        screen,
        browse,
        screen.pressed == Pressed::Browse,
    );

    // situação: a borda vermelha marca o erro sem depender só da cor
    let status = layout.status;
    let error = matches!(model.status.code.name(), "nao_e_o_jogo" | "desconhecido");
    if error {
        c.frame(status, ERROR, ERROR);
        c.frame(status.shrink(line), ERROR, ERROR);
    }
    let mut left_of_status = status.x + s(15);
    if model.shows_mark() {
        check_mark(c, left_of_status, status.y + s(9));
        left_of_status += s(CHECK);
    }
    for (i, text) in layout.status_lines.iter().enumerate() {
        let baseline = status.y + s(21) + s(21) * i as i32;
        let color = if error { ERROR } else { INK };
        c.text(fonts, text, Face::Status, left_of_status, baseline, color);
    }

    // caixa de texto
    let frame = layout.frame;
    c.fill(frame, FACE);
    c.bevel(frame, (DARK, FIELD), (SHADOW, FACE));
    let mut white = layout.text;
    white.w = frame.right() - s(3) - white.x;
    c.fill(white, FIELD);
    draw_text(c, fonts, model, layout, screen);
    if let Some(bar) = &layout.scrollbar {
        c.fill(bar.trough, TROUGH);
        raised(c, bar.up, screen.pressed == Pressed::ArrowUp);
        triangle(c, bar.up.x + s(7), bar.up.y + s(6), s(4), false);
        raised(c, bar.down, screen.pressed == Pressed::ArrowDown);
        triangle(c, bar.down.x + s(7), bar.down.y + s(6), s(4), true);
        raised(c, bar.thumb, false);
    }

    // rodapé
    c.fill(
        Rect::new(left, layout.separator, layout.width - 2 * left, line),
        SHADOW,
    );
    c.fill(
        Rect::new(left, layout.separator + line, layout.width - 2 * left, line),
        FIELD,
    );
    let baseline = if layout.narrow {
        layout.install.bottom() + s(18)
    } else {
        layout.install.y + s(21)
    };
    c.text(
        fonts,
        "Um projeto by Fluxora",
        Face::Small,
        s(16),
        baseline,
        PATH_INK,
    );
    for (which, rect, label, pressed) in [
        (
            Focus::Install,
            layout.install,
            "Instalar tradução",
            Pressed::Install,
        ),
        (
            Focus::Uninstall,
            layout.uninstall,
            "Voltar ao original",
            Pressed::Uninstall,
        ),
    ] {
        button(
            c,
            fonts,
            model,
            screen,
            (which, rect, label),
            screen.pressed == pressed,
        );
    }

    // o que fica por cima
    let (area, items) = layout.popup_items(model, fonts);
    if let Some(popup) = &model.popup {
        c.fill(area, FIELD);
        c.frame(area, DARK, DARK);
        let marked = match popup {
            Popup::Games { marked } => Some(*marked),
            Popup::Menu { marked, .. } => *marked,
        };
        for (i, (label, rect)) in items.iter().enumerate() {
            let selected = marked == Some(i);
            if selected {
                c.fill(*rect, SELECT);
            }
            let color = if selected { FIELD } else { INK };
            c.text(
                fonts,
                label,
                Face::Regular,
                rect.x + s(1),
                rect.y + s(14),
                color,
            );
        }
    }
}
