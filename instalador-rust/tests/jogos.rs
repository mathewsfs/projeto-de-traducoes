//! Os casos de instalador/teste_kotor1.py e teste_spacemarine.py (os com arquivos reais estão em reais.rs).

use std::io::Read;

use traducoes_ptbr::jogos::{fonte, kotor1, spacemarine, tlk};
use traducoes_ptbr::nucleo::Files;

fn row(text: &str, sound: &[u8]) -> tlk::Row {
    let mut head = [0; 28];
    head[0] = if text.is_empty() { 0 } else { 7 };
    head[4..4 + sound.len()].copy_from_slice(sound);
    tlk::Row {
        head,
        voice: [0; 4],
        text: text.into(),
        empty_off: 0,
    }
}

fn rows(sound: &[u8]) -> Vec<tlk::Row> {
    vec![
        row("  Hello there.\n", sound),
        row("", b""),
        row("Bye", b"som01"),
    ]
}

#[test]
fn kotor_builds_keeping_sound_and_edges() {
    let original = tlk::build(0, &rows(b"")).unwrap();
    let originals = Files::from([("dialog.tlk".to_string(), original.clone())]);
    let (built, message) = kotor1::build(&originals, "0\tOlá, você.\\n\n2\tTchau\n").unwrap();
    let (lang, out) = tlk::read(&built["dialog.tlk"]).unwrap();
    let texts: Vec<_> = out.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(
        texts,
        ["  Olá, você.\n", "", "Tchau"],
        "pontas em branco e quebra de linha preservadas"
    );
    assert_eq!(
        out[2].head,
        rows(b"")[2].head,
        "metadado de som não pode mudar"
    );
    assert_eq!(lang, 0);
    assert!(message.contains("2 textos"));
    assert!(
        kotor1::build(&originals, "0\tsem a quebra\\n\\n\n").is_err(),
        "quebras de linha diferentes"
    );
    assert!(
        kotor1::build(&originals, "9\tx\n").is_err(),
        "id que não existe"
    );

    let expected = kotor1::text_sha(&original).unwrap();
    let other = tlk::build(0, &rows(b"outro")).unwrap();
    assert_ne!(other, original);
    assert!(
        kotor1::accepts(&other, &expected),
        "mesmo texto, bytes diferentes: aceita"
    );
    assert!(
        !kotor1::accepts(&built["dialog.tlk"], &expected),
        "a própria tradução não é original"
    );
    assert!(
        !kotor1::accepts(&tlk::build(1, &rows(b"")).unwrap(), &expected),
        "outro idioma não é aceito"
    );
    assert!(
        !kotor1::accepts(b"lixo", &expected),
        "arquivo ilegível não é aceito"
    );

    let game = kotor1::game();
    assert!(game.accepts.is_some());
    assert!(
        (game.build)(&originals).is_err(),
        "o arquivo curto não serve para a tradução inteira"
    );
}

fn pack(text: &str) -> Vec<u8> {
    let raw: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut out = (raw.len() as u32).to_le_bytes().to_vec();
    out.extend(fonte::deflate(&raw).unwrap());
    out
}

fn unpack(data: &[u8]) -> String {
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(&data[4..])
        .read_to_end(&mut raw)
        .unwrap();
    assert_eq!(
        u32::from_le_bytes(data[..4].try_into().unwrap()) as usize,
        raw.len()
    );
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    String::from_utf16(&units).unwrap()
}

#[test]
fn space_marine_swaps_tilde_and_keeps_the_rest() {
    let original = pack("\u{feff}k1\t  Hello \r\nk2\tBye\r\nsolta");
    let (built, done) = spacemarine::build_ucs(&original, "k1\tOlá, irmão\n").unwrap();
    assert_eq!(done, 1);
    assert_eq!(
        unpack(&built),
        "\u{feff}k1\t  Olá, irmąo \r\nk2\tBye\r\nsolta",
        "ã vira ą; resto intacto"
    );
    assert!(
        spacemarine::game().accepts.is_none(),
        "Space Marine só aceita o hash conhecido"
    );
    assert!(
        spacemarine::build_ucs(&original[..original.len() - 3], "").is_err(),
        "cortado"
    );
    assert!(fonte::build(b"OBPK").is_err());
    assert!(fonte::build(b"outra coisa").is_err());
}

/// Achado 1: entradas demais apontando para o mesmo trecho não podem pedir memória sem fim.
#[test]
fn tlk_with_absurd_text_total_is_refused() {
    let (count, size) = (200u32, 1u32 << 20);
    let off = 20 + count * 40;
    let mut data = b"TLK V3.0".to_vec();
    for value in [0, count, off] {
        data.extend(value.to_le_bytes());
    }
    for _ in 0..count {
        let mut entry = [0u8; 40];
        entry[32..36].copy_from_slice(&size.to_le_bytes());
        data.extend(entry);
    }
    data.resize(data.len() + size as usize, b'a');
    assert!(tlk::read(&data).is_err_and(|why| why.contains("grandes demais")));
    assert!(!kotor1::accepts(&data, "qualquer"));
}

#[test]
fn numbers_the_person_reads_have_a_thousands_separator() {
    for (n, shown) in [
        (0, "0"),
        (999, "999"),
        (1000, "1.000"),
        (10291, "10.291"),
        (48514, "48.514"),
        (1234567, "1.234.567"),
    ] {
        assert_eq!(traducoes_ptbr::jogos::thousands(n), shown);
    }
    let many: Vec<_> = (0..1001).map(|_| row("Bye", b"")).collect();
    let original = tlk::build(0, &many).unwrap();
    let translation: String = (0..1001).map(|id| format!("{id}\tTchau\n")).collect();
    let originals = Files::from([("dialog.tlk".to_string(), original)]);
    let (_, message) = kotor1::build(&originals, &translation).unwrap();
    assert!(message.contains(": 1.001 textos"), "{message}");
}
