//! Um módulo por jogo, mais os formatos de arquivo que cada um troca.
pub mod fonte;
pub mod kotor1;
pub mod smfont;
pub mod spacemarine;
pub mod tlk;

use crate::nucleo::Game;

/// Na ordem em que a janela oferece.
pub fn all() -> [Game; 2] {
    [kotor1::game(), spacemarine::game()]
}

/// Os espaços que o `str.strip()` do Python tira: os do Rust e mais os separadores 0x1C–0x1F.
fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// A tradução posta entre os espaços que o texto em inglês tinha nas pontas.
fn with_edges(english: &str, translated: &str) -> String {
    let lead = &english[..english.len() - english.trim_start_matches(is_space).len()];
    let trail = &english[english.trim_end_matches(is_space).len()..];
    format!("{lead}{}{trail}", translated.trim_matches(is_space))
}

/// As linhas "chave<TAB>texto" de um ptbr.tsv, com qualquer fim de linha.
fn tsv_lines(tsv: &str) -> impl Iterator<Item = (&str, &str)> {
    tsv.split(['\n', '\r'])
        .filter_map(|line| line.split_once('\t'))
}
