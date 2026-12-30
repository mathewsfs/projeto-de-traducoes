//! Leitura e gravação do dialog.tlk (TLK V3.0) do KOTOR 1/2.
//!
//! Cada entrada tem flags, som, tamanho de voz e texto (cp1252). Só o texto é trocado na tradução;
//! todo o resto é gravado como veio.

/// Soma dos textos que um dialog.tlk pode pedir (o de verdade não chega a 10 MB): entradas apontando muitas vezes
/// para o mesmo trecho pediriam memória sem fim, e falta de memória derruba o programa sem aviso.
const TEXT_LIMIT: u64 = 64 << 20;
const ENTRY: usize = 40; // flags, som (16), volume, pitch, deslocamento do texto, tamanho, duração da voz

pub struct Row {
    pub head: [u8; 28], // flags, som, volume, pitch: como vieram
    pub voice: [u8; 4],
    pub text: String,
    pub empty_off: u32, // entrada vazia pode guardar um deslocamento próprio
}

/// Os 32 caracteres de 0x80 a 0x9F do cp1252; `\0` onde a tabela não tem nada.
const HIGH: [char; 32] = [
    '€', '\0', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\0', 'Ž', '\0', '\0', '‘',
    '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\0', 'ž', 'Ÿ',
];

pub fn decode(bytes: &[u8]) -> Result<String, String> {
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9f => Some(HIGH[usize::from(b - 0x80)]).filter(|&c| c != '\0'),
            _ => Some(char::from(b)),
        })
        .collect::<Option<_>>()
        .ok_or_else(|| "byte que o cp1252 não tem".to_string())
}

pub fn encode(text: &str) -> Result<Vec<u8>, String> {
    text.chars()
        .map(|c| match u32::from(c) {
            code @ (0..=0x7f | 0xa0..=0xff) => Ok(code as u8),
            _ => HIGH
                .iter()
                .position(|&high| high == c && c != '\0')
                .map(|i| 0x80 + i as u8)
                .ok_or_else(|| format!("'{c}' não existe no cp1252")),
        })
        .collect()
}

pub fn u32_at(data: &[u8], at: usize) -> Result<u32, String> {
    let bytes = data.get(at..).and_then(|rest| rest.first_chunk::<4>());
    bytes
        .map(|b| u32::from_le_bytes(*b))
        .ok_or_else(|| "arquivo curto demais".to_string())
}

pub fn read(data: &[u8]) -> Result<(u32, Vec<Row>), String> {
    if data.get(..8) != Some(b"TLK V3.0") {
        return Err("não é um TLK V3.0".into());
    }
    let (lang, count, off) = (u32_at(data, 8)?, u32_at(data, 12)?, u32_at(data, 16)?);
    let table = data
        .get(20..)
        .filter(|table| table.len() / ENTRY >= count as usize)
        .ok_or("arquivo curto demais")?;
    let entries = &table.as_chunks::<ENTRY>().0[..count as usize];
    let mut total = 0u64;
    for entry in entries {
        total += u64::from(u32_at(entry, 32)?).min(data.len() as u64);
    }
    if total > TEXT_LIMIT {
        return Err("textos grandes demais".into());
    }
    let rows = entries
        .iter()
        .map(|entry| {
            let (so, size) = (u32_at(entry, 28)?, u32_at(entry, 32)?);
            let text = if size == 0 {
                String::new()
            } else {
                let start = (off as usize + so as usize).min(data.len());
                decode(&data[start..(start + size as usize).min(data.len())])?
            };
            Ok(Row {
                head: entry[..28].try_into().expect("28 bytes"),
                voice: entry[36..].try_into().expect("4 bytes"),
                text,
                empty_off: if size == 0 { so } else { 0 },
            })
        })
        .collect::<Result<_, String>>()?;
    Ok((lang, rows))
}

pub fn build(lang: u32, rows: &[Row]) -> Result<Vec<u8>, String> {
    let off = 20 + rows.len() * ENTRY;
    let mut out = b"TLK V3.0".to_vec();
    for value in [lang, rows.len() as u32, off as u32] {
        out.extend(value.to_le_bytes());
    }
    let mut body = Vec::new();
    for row in rows {
        let text = encode(&row.text)?;
        let pos = if text.is_empty() {
            row.empty_off
        } else {
            body.len() as u32
        };
        out.extend(&row.head);
        out.extend(pos.to_le_bytes());
        out.extend((text.len() as u32).to_le_bytes());
        out.extend(row.voice);
        body.extend(text);
    }
    out.extend(body);
    Ok(out)
}
