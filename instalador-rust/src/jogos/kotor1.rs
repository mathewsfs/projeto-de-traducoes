//! Star Wars: Knights of the Old Republic (KOTOR 1): troca os textos do dialog.tlk.

use sha2::{Digest, Sha256};

use super::{thousands, tlk, tsv_lines, with_edges};
use crate::nucleo::{self, Files, Game, GameFile};

pub const TRANSLATION: &str = include_str!("../../../kotor1-ptbr/traducao/ptbr.tsv");
/// SHA-256 dos textos em inglês em sequência: reconhece cópias de outras lojas com o mesmo texto e bytes diferentes.
pub const TEXT_SHA: &str = "4505f015a639187b506ad83928ff78927db3a569aa571b6e8e78474802696659";

pub fn text_sha(data: &[u8]) -> Result<String, String> {
    let mut digest = Sha256::new();
    for row in tlk::read(data)?.1 {
        let text = tlk::encode(&row.text)?;
        digest.update((text.len() as u32).to_le_bytes());
        digest.update(&text);
    }
    Ok(nucleo::hex(&digest.finalize()))
}

pub fn accepts(data: &[u8], expected: &str) -> bool {
    // arquivo ilegível não é original
    tlk::u32_at(data, 8) == Ok(0) && text_sha(data).is_ok_and(|sha| sha == expected)
}

pub fn build(originals: &Files, translation: &str) -> Result<(Files, String), String> {
    let original = originals.get("dialog.tlk").ok_or("sem dialog.tlk")?;
    let (lang, mut rows) = tlk::read(original)?;
    let mut done = 0;
    for (gid, pt) in tsv_lines(translation) {
        let row = gid
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|gid| rows.get_mut(gid))
            .ok_or_else(|| format!("id {gid} não existe"))?;
        // as pontas em branco são calculadas no texto com \n escapado (como os lotes): a tradução já traz os \n das pontas
        let en = row.text.replace('\n', "\\n");
        let new = with_edges(&en, pt).replace("\\n", "\n");
        if new.matches('\n').count() != row.text.matches('\n').count() {
            return Err(format!("quebras de linha diferentes no id {gid}"));
        }
        row.text = new;
        done += 1;
    }
    let built = Files::from([("dialog.tlk".to_string(), tlk::build(lang, &rows)?)]);
    let message = format!(
        "Tradução instalada: {} textos em português (dialog.tlk).",
        thousands(done)
    );
    Ok((built, message))
}

pub fn game() -> Game {
    Game {
        key: "kotor1-ptbr",
        title: "Star Wars: Knights of the Old Republic",
        files: vec![GameFile {
            name: "dialog.tlk",
            rel: "dialog.tlk",
            sha: "85092f38c3d70592c3d58e6494c1d08b8c3bde436df08a06f927e6bcea094212".into(), // Amazon/Heroic
        }],
        process: "swkotor.exe",
        build: Box::new(|originals| build(originals, TRANSLATION)),
        repair: "Use a opção de verificar ou reparar os arquivos do jogo na loja (Steam, GOG, Heroic) e tente de novo.",
        steam_dir: "swkotor",
        other_dirs: [
            "~/Games/Heroic/Star Wars Knights of the Old Republic",
            r"C:\GOG Games\Star Wars - KotOR",
            r"C:\Program Files (x86)\GOG Galaxy\Games\Star Wars - KotOR",
        ]
        .map(String::from)
        .to_vec(),
        markers: vec!["swkotor.exe"],
        accepts: Some(Box::new(|_, data| accepts(data, TEXT_SHA))),
    }
}
