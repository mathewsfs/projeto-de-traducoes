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

/// O mesmo conteúdo, ainda que compactado de outro jeito: o instalador em Python e este não compactam
/// byte a byte igual. Cabeçalho idêntico e conteúdo descompactado idêntico.
pub(crate) fn same_content(name: &str, a: &[u8], b: &[u8]) -> bool {
    let header = match name {
        "ucs.pc" => 4,
        "ui_common_pc.oppc" => 4100,
        _ => return a == b,
    };
    let content = |data: &[u8]| {
        data.get(header..)
            .and_then(|packed| fonte::inflate(packed).ok())
            .map(|(found, _)| found)
    };
    a == b
        || a.get(..header) == b.get(..header)
            && content(a).is_some_and(|found| content(b) == Some(found))
}

/// O número como a pessoa lê, com ponto de milhar.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(digit);
    }
    out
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
