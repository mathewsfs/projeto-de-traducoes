//! Ler e escrever DefineFont3, FontTextureInfo (Scaleform) e os contornos SWF dos glifos.

use super::tlk::u32_at;

fn short() -> String {
    "fonte cortada".to_string()
}

/// `len` bytes a partir de `at`, ou erro.
fn take(data: &[u8], at: usize, len: usize) -> Result<&[u8], String> {
    at.checked_add(len)
        .and_then(|end| data.get(at..end))
        .ok_or_else(short)
}

fn u16_at(data: &[u8], at: usize) -> Result<u16, String> {
    Ok(u16::from_le_bytes(
        take(data, at, 2)?.try_into().map_err(|_| short())?,
    ))
}

// ---------------- bits ----------------
struct BitReader<'a> {
    data: &'a [u8],
    byte: usize,
    bit: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        BitReader {
            data,
            byte: 0,
            bit: 0,
        }
    }

    fn ub(&mut self, n: u32) -> Result<u32, String> {
        let mut value = 0;
        for _ in 0..n {
            let byte = *self.data.get(self.byte).ok_or_else(short)?;
            value = (value << 1) | u32::from((byte >> (7 - self.bit)) & 1);
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.byte += 1;
            }
        }
        Ok(value)
    }

    fn sb(&mut self, n: u32) -> Result<i32, String> {
        let value = i64::from(self.ub(n)?);
        let negative = n > 0 && value & (1 << (n - 1)) != 0;
        Ok((if negative { value - (1 << n) } else { value }) as i32)
    }

    fn align(&mut self) {
        if self.bit > 0 {
            self.bit = 0;
            self.byte += 1;
        }
    }
}

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    used: usize,
}

impl BitWriter {
    fn ub(&mut self, n: u32, value: u32) -> Result<(), String> {
        if n > 0 && u64::from(value) >= 1u64 << n {
            return Err(format!("{value} não cabe em {n} bits"));
        }
        for i in (0..n).rev() {
            if self.used % 8 == 0 {
                self.bytes.push(0);
            }
            let bit = ((value >> i.min(31)) & 1) as u8;
            *self.bytes.last_mut().ok_or_else(short)? |= bit << (7 - self.used % 8);
            self.used += 1;
        }
        Ok(())
    }

    fn sb(&mut self, n: u32, value: i32) -> Result<(), String> {
        let limit = 1i64 << n.saturating_sub(1);
        if !(-limit..limit).contains(&i64::from(value)) {
            return Err(format!("{value} não cabe em {n} bits"));
        }
        self.ub(n, (i64::from(value) & ((1i64 << n) - 1)) as u32)
    }
}

/// Menor número de bits, com sinal, que guarda todos os valores.
fn sbits(values: &[i32]) -> u32 {
    let mut n = 1;
    for &value in values {
        while !(-(1i64 << (n - 1))..(1i64 << (n - 1))).contains(&i64::from(value)) {
            n += 1;
        }
    }
    n
}

// ---------------- shapes (glifos) ----------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Line(i32, i32),
    Curve(i32, i32, i32, i32), // controle, fim
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contour {
    pub start: (i32, i32),
    pub edges: Vec<Edge>,
}

/// Contornos em coordenadas absolutas.
pub fn parse_glyph(data: &[u8]) -> Result<Vec<Contour>, String> {
    let mut r = BitReader::new(data);
    let (nfill, nline) = (r.ub(4)?, r.ub(4)?);
    let (mut x, mut y) = (0i32, 0i32);
    let mut contours: Vec<Contour> = Vec::new();
    let step = |from: i32, delta: i32| from.checked_add(delta).ok_or_else(short);
    loop {
        if r.ub(1)? == 0 {
            let flags = r.ub(5)?;
            if flags == 0 {
                return Ok(contours);
            }
            if flags & 1 != 0 {
                let nb = r.ub(5)?;
                (x, y) = (r.sb(nb)?, r.sb(nb)?);
                contours.push(Contour {
                    start: (x, y),
                    edges: Vec::new(),
                });
            }
            if flags & 2 != 0 {
                r.ub(nfill)?;
            }
            if flags & 4 != 0 {
                r.ub(nfill)?;
            }
            if flags & 8 != 0 {
                r.ub(nline)?;
            }
            if flags & 16 != 0 {
                return Err("new styles em glifo".into());
            }
        } else {
            if contours.is_empty() {
                contours.push(Contour {
                    start: (x, y),
                    edges: Vec::new(),
                });
            }
            let edge = if r.ub(1)? == 1 {
                let nb = r.ub(4)? + 2;
                let (dx, dy) = if r.ub(1)? == 1 {
                    (r.sb(nb)?, r.sb(nb)?)
                } else if r.ub(1)? == 1 {
                    (0, r.sb(nb)?)
                } else {
                    (r.sb(nb)?, 0)
                };
                (x, y) = (step(x, dx)?, step(y, dy)?);
                Edge::Line(x, y)
            } else {
                let nb = r.ub(4)? + 2;
                let (cdx, cdy, adx, ady) = (r.sb(nb)?, r.sb(nb)?, r.sb(nb)?, r.sb(nb)?);
                let (cx, cy) = (step(x, cdx)?, step(y, cdy)?);
                (x, y) = (step(cx, adx)?, step(cy, ady)?);
                Edge::Curve(cx, cy, x, y)
            };
            contours.last_mut().ok_or_else(short)?.edges.push(edge);
        }
    }
}

pub fn write_glyph(contours: &[Contour]) -> Result<Vec<u8>, String> {
    let mut w = BitWriter::default();
    w.ub(4, 1)?; // NumFillBits
    w.ub(4, 0)?; // NumLineBits
    for (number, contour) in contours.iter().enumerate() {
        let first = number == 0;
        let (sx, sy) = contour.start;
        w.ub(1, 0)?;
        // move_to e, no primeiro, o preenchimento 0 (como os glifos originais)
        w.ub(5, if first { 0b00011 } else { 0b00001 })?;
        let nb = sbits(&[sx, sy]);
        w.ub(5, nb)?;
        w.sb(nb, sx)?;
        w.sb(nb, sy)?;
        if first {
            w.ub(1, 1)?;
        }
        let (mut x, mut y) = (sx, sy);
        for &edge in &contour.edges {
            w.ub(1, 1)?;
            match edge {
                Edge::Line(to_x, to_y) => {
                    let (dx, dy) = (to_x - x, to_y - y);
                    w.ub(1, 1)?;
                    let nb = sbits(&[dx, dy]).max(2);
                    w.ub(4, nb - 2)?;
                    if dx != 0 && dy != 0 {
                        w.ub(1, 1)?;
                        w.sb(nb, dx)?;
                        w.sb(nb, dy)?;
                    } else {
                        w.ub(1, 0)?;
                        w.ub(1, u32::from(dx == 0))?;
                        w.sb(nb, if dx == 0 { dy } else { dx })?;
                    }
                    (x, y) = (to_x, to_y);
                }
                Edge::Curve(cx, cy, to_x, to_y) => {
                    let deltas = [cx - x, cy - y, to_x - cx, to_y - cy];
                    w.ub(1, 0)?;
                    let nb = sbits(&deltas).max(2);
                    w.ub(4, nb - 2)?;
                    for delta in deltas {
                        w.sb(nb, delta)?;
                    }
                    (x, y) = (to_x, to_y);
                }
            }
        }
    }
    w.ub(1, 0)?;
    w.ub(5, 0)?;
    Ok(w.bytes)
}

/// (xmin, ymin, xmax, ymax)
pub fn bbox(contours: &[Contour]) -> Result<(i32, i32, i32, i32), String> {
    let points = contours.iter().flat_map(|contour| {
        let edges = contour.edges.iter().flat_map(|edge| match *edge {
            Edge::Line(x, y) => vec![(x, y)],
            Edge::Curve(cx, cy, x, y) => vec![(cx, cy), (x, y)],
        });
        std::iter::once(contour.start).chain(edges)
    });
    points
        .map(|(x, y)| (x, y, x, y))
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
        .ok_or_else(|| "glifo vazio".to_string())
}

pub fn shift(contours: &[Contour], dx: i32, dy: i32) -> Vec<Contour> {
    let moved = |edge: &Edge| match *edge {
        Edge::Line(x, y) => Edge::Line(x + dx, y + dy),
        Edge::Curve(cx, cy, x, y) => Edge::Curve(cx + dx, cy + dy, x + dx, y + dy),
    };
    contours
        .iter()
        .map(|contour| Contour {
            start: (contour.start.0 + dx, contour.start.1 + dy),
            edges: contour.edges.iter().map(moved).collect(),
        })
        .collect()
}

// ---------------- DefineFont3 ----------------
pub struct Font3 {
    pub fid: u16,
    flags: u8,
    lang: u8,
    name: Vec<u8>,
    pub shapes: Vec<Vec<u8>>,
    pub codes: Vec<u16>,
    metrics: [u8; 6], // ascent, descent, leading
    pub advances: Vec<i16>,
    after_adv: Vec<u8>, // bounds e kerning
}

impl Font3 {
    pub fn parse(t: &[u8]) -> Result<Self, String> {
        let head = take(t, 0, 5)?;
        let (fid, flags, lang) = (u16_at(head, 0)?, head[2], head[3]);
        if flags & 0x80 == 0 {
            return Err("fonte sem layout".into());
        }
        let name_len = usize::from(head[4]);
        let name = take(t, 5, name_len)?.to_vec();
        let mut q = 5 + name_len;
        let n = usize::from(u16_at(t, q)?);
        q += 2;
        let wide = flags & 0x08 != 0;
        let size = if wide { 4 } else { 2 };
        let base = q;
        let bounds = (0..=n)
            .map(|i| {
                let at = q + i * size;
                Ok(if wide {
                    u32_at(t, at)? as usize
                } else {
                    usize::from(u16_at(t, at)?)
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let shapes = bounds
            .windows(2)
            .map(|pair| {
                let len = pair[1].checked_sub(pair[0]).ok_or_else(short)?;
                Ok(take(t, base + pair[0], len)?.to_vec())
            })
            .collect::<Result<_, String>>()?;
        let codes_at = base + bounds[n];
        let codes = (0..n)
            .map(|i| u16_at(t, codes_at + 2 * i))
            .collect::<Result<_, String>>()?;
        let rest = codes_at + 2 * n;
        let metrics = take(t, rest, 6)?.try_into().map_err(|_| short())?;
        let advances = (0..n)
            .map(|i| Ok(u16_at(t, rest + 6 + 2 * i)? as i16))
            .collect::<Result<_, String>>()?;
        let after_adv = t.get(rest + 6 + 2 * n..).ok_or_else(short)?.to_vec();
        Ok(Font3 {
            fid,
            flags,
            lang,
            name,
            shapes,
            codes,
            metrics,
            advances,
            after_adv,
        })
    }

    /// Posição do caractere na fonte.
    pub fn index(&self, c: char) -> Result<usize, String> {
        self.codes
            .iter()
            .position(|&code| u32::from(code) == u32::from(c))
            .ok_or_else(|| format!("a fonte não tem '{c}'"))
    }

    /// (xmin, xmax, ymin, ymax) de cada glifo.
    pub fn bounds(&self) -> Result<Vec<[i32; 4]>, String> {
        let mut r = BitReader::new(&self.after_adv);
        (0..self.shapes.len())
            .map(|_| {
                let nb = r.ub(5)?;
                let rect = [r.sb(nb)?, r.sb(nb)?, r.sb(nb)?, r.sb(nb)?];
                r.align();
                Ok(rect)
            })
            .collect()
    }

    pub fn build(&self) -> Result<Vec<u8>, String> {
        let n = self.shapes.len();
        let wide = self.flags & 0x08 != 0;
        let mut pos = (n + 1) * if wide { 4 } else { 2 };
        let mut offsets = vec![pos];
        for shape in &self.shapes {
            pos += shape.len();
            offsets.push(pos);
        }
        if !wide && pos > 0xffff {
            return Err("precisa de WideOffsets".into());
        }
        let mut out = self.fid.to_le_bytes().to_vec();
        out.extend([self.flags, self.lang, self.name.len() as u8]);
        out.extend(&self.name);
        out.extend((n as u16).to_le_bytes());
        for offset in offsets {
            if wide {
                out.extend((offset as u32).to_le_bytes());
            } else {
                out.extend((offset as u16).to_le_bytes());
            }
        }
        out.extend(self.shapes.concat());
        out.extend(self.codes.iter().flat_map(|code| code.to_le_bytes()));
        out.extend(self.metrics);
        out.extend(self.advances.iter().flat_map(|adv| adv.to_le_bytes()));
        out.extend(&self.after_adv);
        Ok(out)
    }
}

// ---------------- FontTextureInfo (1002) ----------------
pub struct TexInfo {
    head: Vec<u8>, // id, formato, nome, largura, altura, margem e tamanho nominal: como vieram
    pub glyphs: Vec<[f32; 6]>,
    pub fonts: Vec<(u16, Vec<(u16, u16)>)>, // fonte -> (posição na fonte, glifo no atlas)
    tail: Vec<u8>,
}

impl TexInfo {
    pub fn parse(t: &[u8]) -> Result<Self, String> {
        let name_len = usize::from(*t.get(6).ok_or_else(short)?);
        let mut q = 7 + name_len + 7;
        let head = take(t, 0, q)?.to_vec();
        let count = usize::from(u16_at(t, q)?);
        q += 2;
        let mut glyphs = Vec::with_capacity(count);
        for _ in 0..count {
            let mut glyph = [0f32; 6];
            for value in &mut glyph {
                *value = f32::from_bits(u32_at(t, q)?);
                q += 4;
            }
            glyphs.push(glyph);
        }
        let count = u16_at(t, q)?;
        q += 2;
        let mut fonts = Vec::new();
        for _ in 0..count {
            let (fid, n) = (u16_at(t, q)?, u16_at(t, q + 2)?);
            q += 4;
            let mut map = Vec::new();
            for _ in 0..n {
                map.push((u16_at(t, q)?, u16_at(t, q + 2)?));
                q += 4;
            }
            fonts.push((fid, map));
        }
        let tail = t.get(q..).ok_or_else(short)?.to_vec();
        Ok(TexInfo {
            head,
            glyphs,
            fonts,
            tail,
        })
    }

    pub fn build(&self) -> Vec<u8> {
        let mut out = self.head.clone();
        out.extend((self.glyphs.len() as u16).to_le_bytes());
        out.extend(self.glyphs.iter().flatten().flat_map(|v| v.to_le_bytes()));
        out.extend((self.fonts.len() as u16).to_le_bytes());
        for (fid, map) in &self.fonts {
            out.extend(fid.to_le_bytes());
            out.extend((map.len() as u16).to_le_bytes());
            for (a, b) in map {
                out.extend(a.to_le_bytes());
                out.extend(b.to_le_bytes());
            }
        }
        out.extend(&self.tail);
        out
    }
}

// ---------------- SWF/GFX ----------------
pub struct Tag {
    pub code: u16,
    pub data: Vec<u8>,
    long_form: bool,
}

pub fn split_tags(swf: &[u8]) -> Result<(&[u8], Vec<Tag>), String> {
    let nbits = usize::from(*swf.get(8).ok_or_else(short)? >> 3);
    let mut p = 8 + (5 + 4 * nbits).div_ceil(8) + 4;
    let head = take(swf, 0, p)?;
    let mut tags = Vec::new();
    while p + 2 <= swf.len() {
        let code_and_len = u16_at(swf, p)?;
        p += 2;
        let (code, mut len) = (code_and_len >> 6, usize::from(code_and_len & 0x3f));
        let long_form = len == 0x3f;
        if long_form {
            len = u32_at(swf, p)? as usize;
            p += 4;
        }
        let data = take(swf, p, len)?.to_vec();
        tags.push(Tag {
            code,
            data,
            long_form,
        });
        p += len;
        if code == 0 {
            break;
        }
    }
    Ok((head, tags))
}

pub fn join_tags(head: &[u8], tags: &[Tag]) -> Vec<u8> {
    let mut swf = head.to_vec();
    for tag in tags {
        if tag.long_form || tag.data.len() >= 0x3f {
            swf.extend(((tag.code << 6) | 0x3f).to_le_bytes());
            swf.extend((tag.data.len() as u32).to_le_bytes());
        } else {
            swf.extend(((tag.code << 6) | tag.data.len() as u16).to_le_bytes());
        }
        swf.extend(&tag.data);
    }
    let len = swf.len() as u32;
    swf[4..8].copy_from_slice(&len.to_le_bytes());
    swf
}
