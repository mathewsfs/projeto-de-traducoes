//! Gera o ui_common_pc.oppc com Ã ã Õ õ na fonte fonts_en (XBourgeoix).
//!
//! O jogo não tem til na fonte. Os slots Ą ą Ę ę (polonês, inúteis em pt-BR) viram Ã ã Õ õ:
//! o contorno vetorial (que o jogo usa) passa a ser a letra base + o til do Ñ/ñ, o atlas
//! fonts_en_F0 ganha as mesmas letras e o avanço passa a ser o da letra base. No texto,
//! troca-se Ã→Ą, ã→ą, Õ→Ę, õ→ę (ver [`remap`]). O glifo ≈ (não usado) é esvaziado
//! para a tag manter o mesmo tamanho; assim nada mais no pacote muda de lugar.

use std::collections::{BTreeMap, HashMap};

use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};

use super::smfont::{bbox, join_tags, parse_glyph, shift, split_tags, write_glyph, Font3, TexInfo};
use super::tlk::u32_at;

const GFX_OFF: usize = 6_786_944;
const GFX_LEN: usize = 83_950;
const DDS_OFF: usize = 3_686_528 + 1_404_224;
const DDS_LEN: usize = 524_416;
const HEADER: usize = 4100;
/// Quanto um conteúdo compactado pode virar, no máximo (os do jogo têm poucos MB).
pub const INFLATE_LIMIT: usize = 256 << 20;
const AW: usize = 1024;
const AH: usize = 512;
const S: f64 = 1.0 / 640.0; // px do atlas por unidade da fonte
const DONOR: char = '≈';
const SLOTS: [(char, char, char, char); 4] = [
    ('Ą', 'A', 'Ñ', 'N'),
    ('ą', 'a', 'ñ', 'n'),
    ('Ę', 'O', 'Ñ', 'N'),
    ('ę', 'o', 'ñ', 'n'),
];
const FREE_ROW: usize = 276; // atlas livre daqui para baixo

pub fn remap(c: char) -> char {
    match c {
        'Ã' => 'Ą',
        'ã' => 'ą',
        'Õ' => 'Ę',
        'õ' => 'ę',
        other => other,
    }
}

/// Descompacta um fluxo zlib inteiro; devolve também quantos bytes da entrada ele ocupou.
pub fn inflate(data: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mut decoder = Decompress::new(true);
    let mut out = Vec::with_capacity(64 * 1024);
    loop {
        if out.len() == out.capacity() {
            out.reserve(out.len());
        }
        if out.len() > INFLATE_LIMIT {
            return Err("conteúdo compactado grande demais".into());
        }
        let used = decoder.total_in() as usize;
        let before = (used, out.len());
        let status = decoder
            .decompress_vec(&data[used..], &mut out, FlushDecompress::None)
            .map_err(|_| "conteúdo compactado estragado".to_string())?;
        if status == Status::StreamEnd {
            return Ok((out, decoder.total_in() as usize));
        }
        if (decoder.total_in() as usize, out.len()) == before && out.len() < out.capacity() {
            return Err("conteúdo compactado cortado".into());
        }
    }
}

pub fn deflate(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut encoder = Compress::new(Compression::best(), true);
    let mut out = Vec::with_capacity(data.len() / 2 + 1024);
    loop {
        if out.len() == out.capacity() {
            out.reserve(out.len());
        }
        let used = encoder.total_in() as usize;
        let status = encoder
            .compress_vec(&data[used..], &mut out, FlushCompress::Finish)
            .map_err(|_| "não consegui compactar".to_string())?;
        if status == Status::StreamEnd {
            return Ok(out);
        }
    }
}

/// Imagem de um canal; fora dela lê-se zero.
struct Gray {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Gray {
    fn new(w: usize, h: usize) -> Self {
        Gray {
            w,
            h,
            px: vec![0; w * h],
        }
    }

    fn get(&self, x: i64, y: i64) -> u8 {
        match (usize::try_from(x), usize::try_from(y)) {
            (Ok(x), Ok(y)) if x < self.w && y < self.h => self.px[y * self.w + x],
            _ => 0,
        }
    }

    fn set(&mut self, x: i64, y: i64, value: u8) {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) {
            if x < self.w && y < self.h {
                self.px[y * self.w + x] = value;
            }
        }
    }

    /// Recorte (esquerda, topo, direita, base).
    fn crop(&self, l: i64, t: i64, r: i64, b: i64) -> Result<Gray, String> {
        let (w, h) = (r - l, b - t);
        let max = (AW as i64) * 2;
        if !(0..=max).contains(&w) || !(0..=max).contains(&h) {
            return Err("glifo fora do atlas".into());
        }
        let mut out = Gray::new(w as usize, h as usize);
        for y in 0..h {
            for x in 0..w {
                out.set(x, y, self.get(l + x, t + y));
            }
        }
        Ok(out)
    }

    fn paste(&mut self, other: &Gray, left: i64, top: i64) {
        for y in 0..other.h as i64 {
            for x in 0..other.w as i64 {
                self.set(left + x, top + y, other.get(x, y));
            }
        }
    }
}

/// Canal alfa do DDS (DXT5), decodificado como o Pillow faz.
fn decode_alpha(dds: &[u8]) -> Result<Gray, String> {
    let size = (u32_at(dds, 16)? as usize, u32_at(dds, 12)? as usize);
    if size != (AW, AH) || dds.get(84..88) != Some(b"DXT5") {
        return Err("atlas diferente do esperado".into());
    }
    let mut image = Gray::new(AW, AH);
    let blocks = dds.get(128..).unwrap_or_default().as_chunks::<16>().0;
    for (number, block) in blocks.iter().take(AW / 4 * AH / 4).enumerate() {
        let (a0, a1) = (u32::from(block[0]), u32::from(block[1]));
        let mut palette = [a0, a1, 0, 0, 0, 0, 0, 255];
        let steps = if a0 > a1 { 7 } else { 5 };
        for i in 1..steps {
            palette[i as usize + 1] = ((steps - i) * a0 + i * a1) / steps;
        }
        let mut bits = [0u8; 8];
        bits[..6].copy_from_slice(&block[2..8]);
        let bits = u64::from_le_bytes(bits);
        let (left, top) = ((number % (AW / 4)) * 4, (number / (AW / 4)) * 4);
        for i in 0..16 {
            let value = palette[((bits >> (3 * i)) & 7) as usize] as u8;
            image.set((left + i % 4) as i64, (top + i / 4) as i64, value);
        }
    }
    Ok(image)
}

fn encode_alpha_block(values: &[u8; 16]) -> [u8; 8] {
    let a0 = values.iter().copied().max().unwrap_or(0);
    let mut a1 = values.iter().copied().min().unwrap_or(0);
    if a0 == a1 {
        if a0 == 0 {
            return [0; 8];
        }
        a1 = a0 - 1;
    }
    let mut palette = [i32::from(a0), i32::from(a1), 0, 0, 0, 0, 0, 0];
    for i in 1..7 {
        palette[i as usize + 1] = ((7 - i) * i32::from(a0) + i * i32::from(a1)) / 7;
    }
    let mut bits = 0u64;
    for (i, &value) in values.iter().enumerate() {
        let nearest = (0..8)
            .min_by_key(|&j| (palette[j] - i32::from(value)).abs())
            .unwrap_or(0);
        bits |= (nearest as u64) << (3 * i);
    }
    let mut out = [0; 8];
    out.copy_from_slice(&bits.to_le_bytes());
    out.copy_within(0..6, 2);
    out[0] = a0;
    out[1] = a1;
    out
}

/// Os três pontos do glifo no atlas (esquerda, topo, direita, base, origem x, origem y), em pixels.
fn pixel_cell(glyph: [f32; 6]) -> [f64; 6] {
    let mut cell = glyph.map(f64::from);
    for (i, value) in cell.iter_mut().enumerate() {
        *value *= if i % 2 == 0 { AW as f64 } else { AH as f64 };
    }
    cell
}

fn round(value: f64) -> i64 {
    value.round_ties_even() as i64 // o round() do Python
}

pub fn build(original: &[u8]) -> Result<Vec<u8>, String> {
    let wrong = || "layout do pacote diferente do esperado".to_string();
    if original.get(..4) != Some(b"OBPK") {
        return Err("não é um pacote OBPK".into());
    }
    let packed = original.get(HEADER..).ok_or_else(wrong)?;
    let (mut blob, used) = inflate(packed)?;
    if used != packed.len() || blob.len() != u32_at(original, HEADER - 4)? as usize {
        return Err(wrong());
    }
    let gfx = blob.get(GFX_OFF..GFX_OFF + GFX_LEN).ok_or_else(wrong)?;
    let mut dds = blob
        .get(DDS_OFF..DDS_OFF + DDS_LEN)
        .ok_or_else(wrong)?
        .to_vec();
    if &gfx[..3] != b"GFX" || &dds[..4] != b"DDS " {
        return Err(wrong());
    }

    let (head, mut tags) = split_tags(gfx)?;
    let mut font_tags = BTreeMap::new();
    for (i, tag) in tags.iter().enumerate().filter(|(_, tag)| tag.code == 75) {
        font_tags.insert(Font3::parse(&tag.data)?.fid, i);
    }
    let tex_i = tags
        .iter()
        .position(|tag| tag.code == 1002)
        .ok_or_else(wrong)?;
    let mut ti = TexInfo::parse(&tags[tex_i].data)?;
    let alpha = decode_alpha(&dds)?;
    let mut new_alpha = Gray {
        px: alpha.px.clone(),
        ..alpha
    };

    let (mut cursor_x, cell_y) = (4i64, 280i64);
    for (fid, tag_idx) in font_tags {
        let mut f = Font3::parse(&tags[tag_idx].data)?;
        let tmap: HashMap<usize, usize> = ti
            .fonts
            .iter()
            .find(|(id, _)| *id == fid)
            .ok_or_else(wrong)?
            .1
            .iter()
            .map(|&(a, b)| (usize::from(a), usize::from(b)))
            .collect();
        let atlas_of = |i: usize| tmap.get(&i).copied().ok_or_else(wrong);
        for (slot, base_ch, src_ch, plain_ch) in SLOTS {
            let (bi, si) = (f.index(base_ch)?, f.index(src_ch)?);
            let (pi, slot_i) = (f.index(plain_ch)?, f.index(slot)?);
            let cell = |i: usize| -> Result<[f64; 6], String> {
                Ok(pixel_cell(*ti.glyphs.get(atlas_of(i)?).ok_or_else(wrong)?))
            };
            let [bl, bt, br, bb, b_ox, b_oy] = cell(bi)?;
            let [sl, st, sr, _, s_ox, s_oy] = cell(si)?;
            let (bl, bt, br, bb) = (round(bl), round(bt), round(br), round(bb));
            let (sl, st, sr) = (round(sl), round(st), round(sr));

            let glyph = |i: usize| parse_glyph(&f.shapes[i]);
            let mut tilde = None;
            for contour in glyph(si)? {
                let top = bbox(std::slice::from_ref(&contour))?.1;
                if tilde.as_ref().is_none_or(|(best, _)| top < *best) {
                    tilde = Some((top, contour));
                }
            }
            let tilde = tilde.ok_or_else(wrong)?.1;
            let t_box = bbox(std::slice::from_ref(&tilde))?;
            let plain_box = bbox(&glyph(pi)?)?;
            let mut composite = glyph(bi)?;
            let base_box = bbox(&composite)?;
            if t_box.3 >= plain_box.1 {
                return Err(wrong());
            }
            let dx_units = f64::from(base_box.0 + base_box.2) / 2.0
                - f64::from(plain_box.0 + plain_box.2) / 2.0;
            let dy_units = f64::from((base_box.1 - plain_box.1).min(0));

            // atlas
            let cut_row = round(s_oy + f64::from(t_box.3 + plain_box.1) / 2.0 * S);
            let tilde_img = alpha.crop(sl, st, sr, cut_row)?;
            let base_img = alpha.crop(bl, bt, br, bb)?;
            let (bw, bh) = (br - bl, bb - bt);
            let tx0 = round((sl as f64 - s_ox) + dx_units * S + (b_ox - bl as f64));
            let ty0 = round((st as f64 - s_oy) + dy_units * S + (b_oy - bt as f64));
            let (x0, y0) = (tx0.min(0), ty0.min(0));
            let cw = bw.max(tx0.saturating_add(tilde_img.w as i64)) - x0;
            let ch = bh - y0;
            let mut merged = Gray::new(0, 0).crop(0, 0, cw, ch)?;
            merged.paste(&base_img, -x0, -y0);
            let mut tilde_l = Gray::new(merged.w, merged.h);
            tilde_l.paste(&tilde_img, tx0 - x0, ty0 - y0);
            for (pixel, other) in merged.px.iter_mut().zip(tilde_l.px) {
                *pixel = (*pixel).max(other);
            }
            let ax = cursor_x;
            new_alpha.paste(&merged, ax, cell_y);
            let ox = ax as f64 + (b_ox - bl as f64) - x0 as f64;
            let oy = cell_y as f64 + (b_oy - bt as f64) - y0 as f64;
            let at = atlas_of(slot_i)?;
            *ti.glyphs.get_mut(at).ok_or_else(wrong)? = [
                ax as f64 / AW as f64,
                cell_y as f64 / AH as f64,
                (ax + cw) as f64 / AW as f64,
                (cell_y + ch) as f64 / AH as f64,
                ox / AW as f64,
                oy / AH as f64,
            ]
            .map(|value| value as f32);
            cursor_x = ax + cw + 8;
            cursor_x += (-cursor_x).rem_euclid(4);

            // vetor + avanço
            composite.extend(shift(
                &[tilde],
                round(dx_units) as i32,
                round(dy_units) as i32,
            ));
            let shape = write_glyph(&composite)?;
            if parse_glyph(&shape)? != composite {
                return Err(wrong());
            }
            f.shapes[slot_i] = shape;
            f.advances[slot_i] = f.advances[bi];
        }

        let donor = f.index(DONOR)?;
        f.shapes[donor] = vec![0x10, 0x00];
        let slack = tags[tag_idx]
            .data
            .len()
            .checked_sub(f.build()?.len())
            .ok_or("glifo doador pequeno demais")?;
        f.shapes[donor].resize(2 + slack, 0);
        let new_tag = f.build()?;
        if new_tag.len() != tags[tag_idx].data.len() {
            return Err(wrong());
        }
        tags[tag_idx].data = new_tag;
    }

    let new_ti = ti.build();
    if new_ti.len() != tags[tex_i].data.len() {
        return Err(wrong());
    }
    tags[tex_i].data = new_ti;
    let new_gfx = join_tags(head, &tags);
    if new_gfx.len() != GFX_LEN {
        return Err(wrong());
    }

    for by in 0..AH / 4 {
        for bx in 0..AW / 4 {
            let block = |image: &Gray| -> [u8; 16] {
                std::array::from_fn(|i| image.get((bx * 4 + i % 4) as i64, (by * 4 + i / 4) as i64))
            };
            let values = block(&new_alpha);
            if values != block(&alpha) {
                if by * 4 < FREE_ROW {
                    return Err("mexeria em área ocupada do atlas".into());
                }
                let at = 128 + (by * (AW / 4) + bx) * 16;
                dds[at..at + 8].copy_from_slice(&encode_alpha_block(&values));
            }
        }
    }

    blob[GFX_OFF..GFX_OFF + GFX_LEN].copy_from_slice(&new_gfx);
    blob[DDS_OFF..DDS_OFF + DDS_LEN].copy_from_slice(&dds);
    let mut out = original[..HEADER].to_vec();
    out.extend(deflate(&blob)?);
    Ok(out)
}
