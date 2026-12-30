//! Retângulos, relevo clássico e texto num vetor de pixels 0x00RRGGBB.

use super::fonts::{Face, Fonts};

pub const FACE: u32 = 0xd4d0c8;
pub const FIELD: u32 = 0xffffff;
pub const INK: u32 = 0x000000;
pub const PATH_INK: u32 = 0x404040;
pub const SELECT: u32 = 0x0a246a;
pub const ERROR: u32 = 0x800000;
pub const OK: u32 = 0x008000; // o verde do sistema da época: o confere de instalado
pub const OFF: u32 = 0x6e6a63;
pub const TROUGH: u32 = 0xe9e7e3;
pub const FOCUS_EDGE: u32 = 0x4a6984;
pub const SHADOW: u32 = 0x7f7d78;
pub const DARK: u32 = 0x414141;

/// Retângulo em pixels da tela.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn shrink(&self, by: i32) -> Rect {
        Rect::new(self.x + by, self.y + by, self.w - 2 * by, self.h - 2 * by)
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    fn intersect(&self, other: Rect) -> Rect {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        Rect::new(
            x,
            y,
            (self.right().min(other.right()) - x).max(0),
            (self.bottom().min(other.bottom()) - y).max(0),
        )
    }
}

pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: i32,
    height: i32,
    clip: Rect,
    /// Quanto a janela está deslocada sobre o desenho, quando é menor que ele.
    origin: (i32, i32),
    pub scale: f32,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u32], width: i32, height: i32, scale: f32) -> Self {
        assert!(pixels.len() >= (width.max(0) * height.max(0)) as usize);
        Canvas {
            pixels,
            width,
            height,
            clip: Rect::new(0, 0, width, height),
            origin: (0, 0),
            scale,
        }
    }

    /// Daqui em diante, o ponto `(x, y)` do desenho fica no canto da janela.
    pub fn pan(&mut self, x: i32, y: i32) {
        self.origin = (x, y);
    }

    /// Do desenho para a janela.
    fn shifted(&self, r: Rect) -> Rect {
        Rect::new(r.x - self.origin.0, r.y - self.origin.1, r.w, r.h)
    }

    /// Espessura de uma linha de relevo.
    pub fn line(&self) -> i32 {
        (self.scale.round() as i32).max(1)
    }

    /// Desenha com o recorte dado e volta ao de antes.
    pub fn clipped(&mut self, clip: Rect, draw: impl FnOnce(&mut Self)) {
        let before = self.clip;
        self.clip = before.intersect(self.shifted(clip));
        draw(self);
        self.clip = before;
    }

    pub fn fill(&mut self, rect: Rect, color: u32) {
        let area = self.shifted(rect).intersect(self.clip);
        // área vazia pode ter o começo além da borda: a fatia sairia invertida
        if area.w <= 0 || area.h <= 0 {
            return;
        }
        for y in area.y..area.bottom().min(self.height) {
            let row = (y * self.width) as usize;
            self.pixels[row + area.x as usize..row + area.right().min(self.width) as usize]
                .fill(color);
        }
    }

    /// Uma moldura de um traço: cor de cima/esquerda e cor de baixo/direita.
    pub fn frame(&mut self, r: Rect, top_left: u32, bottom_right: u32) {
        let t = self.line();
        self.fill(Rect::new(r.x, r.y, r.w, t), top_left);
        self.fill(Rect::new(r.x, r.y, t, r.h), top_left);
        self.fill(Rect::new(r.x, r.bottom() - t, r.w, t), bottom_right);
        self.fill(Rect::new(r.right() - t, r.y, t, r.h), bottom_right);
    }

    /// Relevo de duas molduras, de fora para dentro.
    pub fn bevel(&mut self, r: Rect, outer: (u32, u32), inner: (u32, u32)) {
        self.frame(r, outer.0, outer.1);
        self.frame(r.shrink(self.line()), inner.0, inner.1);
    }

    /// Retângulo pontilhado do foco.
    pub fn dotted(&mut self, r: Rect) {
        let t = self.line();
        for x in (r.x..r.right()).step_by(2 * t as usize) {
            self.fill(Rect::new(x, r.y, t, t), INK);
            self.fill(Rect::new(x, r.bottom() - t, t, t), INK);
        }
        for y in (r.y..r.bottom()).step_by(2 * t as usize) {
            self.fill(Rect::new(r.x, y, t, t), INK);
            self.fill(Rect::new(r.right() - t, y, t, t), INK);
        }
    }

    /// Escreve a partir de `x` com a linha de base em `baseline`; devolve onde o texto terminou.
    pub fn text(
        &mut self,
        fonts: &mut Fonts,
        text: &str,
        face: Face,
        x: i32,
        baseline: i32,
        color: u32,
    ) -> i32 {
        let mut pen = x;
        for c in text.chars() {
            let glyph = fonts.glyph(c, face, self.scale);
            for (i, &alpha) in glyph.coverage.iter().enumerate() {
                if alpha == 0 {
                    continue;
                }
                let px = pen + glyph.left + (i % glyph.width) as i32 - self.origin.0;
                let py = baseline - glyph.top + (i / glyph.width) as i32 - self.origin.1;
                if !self.clip.contains(px, py) || px >= self.width || py >= self.height {
                    continue;
                }
                let at = (py * self.width + px) as usize;
                let old = self.pixels[at];
                let mix = |shift: u32| {
                    let (new, old) = ((color >> shift) & 255, (old >> shift) & 255);
                    ((new * u32::from(alpha) + old * u32::from(255 - alpha) + 127) / 255) << shift
                };
                self.pixels[at] = mix(16) | mix(8) | mix(0);
            }
            pen += glyph.advance;
        }
        pen
    }
}
