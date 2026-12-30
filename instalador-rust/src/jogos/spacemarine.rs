//! Warhammer 40,000: Space Marine (2011): troca os textos do ucs.pc e põe o til na fonte do ui_common_pc.oppc.

use std::collections::HashMap;

use super::{fonte, is_space, thousands, tlk::u32_at, tsv_lines, with_edges};
use crate::nucleo::{Files, Game, GameFile};

pub const TRANSLATION: &str = include_str!("../../../spacemarine-ptbr/traducao/ptbr.tsv");

/// Devolve (ucs.pc traduzido, quantidade de textos traduzidos).
pub fn build_ucs(original: &[u8], translation: &str) -> Result<(Vec<u8>, usize), String> {
    let (raw, _) = fonte::inflate(original.get(4..).ok_or("arquivo curto demais")?)?;
    if raw.len() != u32_at(original, 0)? as usize || raw.len() % 2 != 0 {
        return Err("tamanho do ucs.pc não confere".into());
    }
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let text = String::from_utf16(&units).map_err(|_| "ucs.pc não é UTF-16".to_string())?;
    let bom = text.starts_with('\u{feff}');
    let text = text.trim_start_matches('\u{feff}');
    let pt: HashMap<&str, &str> = tsv_lines(translation).collect();
    let mut done = 0;
    let lines: Vec<String> = text
        .split("\r\n")
        .map(|line| {
            if let Some((key, en)) = line.split_once('\t') {
                if let Some(new) = pt.get(key).filter(|v| !v.trim_matches(is_space).is_empty()) {
                    let new: String = new.chars().map(fonte::remap).collect();
                    done += 1;
                    return format!("{key}\t{}", with_edges(en, &new));
                }
            }
            line.to_string()
        })
        .collect();
    let new = format!(
        "{}{}",
        if bom { "\u{feff}" } else { "" },
        lines.join("\r\n")
    );
    let new: Vec<u8> = new.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut packed = (new.len() as u32).to_le_bytes().to_vec();
    packed.extend(fonte::deflate(&new)?);
    Ok((packed, done))
}

pub fn build(originals: &Files, translation: &str) -> Result<(Files, String), String> {
    let get = |name: &str| originals.get(name).ok_or_else(|| format!("sem {name}"));
    let (ucs, done) = build_ucs(get("ucs.pc")?, translation)?;
    let built = Files::from([
        ("ucs.pc".to_string(), ucs),
        (
            "ui_common_pc.oppc".to_string(),
            fonte::build(get("ui_common_pc.oppc")?)?,
        ),
    ]);
    let message = format!(
        "Tradução instalada: {} de 10.293 textos em português, fonte com til.\n\
         Dica: para ver as falas traduzidas, ligue as legendas em Opções > Áudio.",
        thousands(done)
    );
    Ok((built, message))
}

pub fn game() -> Game {
    Game {
        key: "spacemarine-ptbr",
        title: "Warhammer 40,000: Space Marine (2011)",
        files: vec![
            GameFile {
                name: "ucs.pc",
                rel: "data/locale/english/ucs.pc",
                sha: "e0cb0054c43b98556e08d684ccfadafc1596b7396ce83c61336cc8109a8f78cd".into(),
            },
            GameFile {
                name: "ui_common_pc.oppc",
                rel: "data/packages/ui_common_pc.oppc",
                sha: "5a3ccc491e2c4d70d57cad2a2500a34187796eacede13ec0379429b7eb8747fb".into(),
            },
        ],
        process: "SpaceMarine.exe",
        build: Box::new(|originals| build(originals, TRANSLATION)),
        repair: "Na Steam: Propriedades > Arquivos instalados > Verificar integridade dos arquivos; depois tente de novo.",
        steam_dir: "Warhammer 40,000 Space Marine",
        other_dirs: Vec::new(),
        markers: Vec::new(),
        accepts: None,
    }
}
