//! Confere com os arquivos de verdade desta máquina. Só LÊ os jogos e as cópias em ~/.local/share e monta a
//! tradução na memória: nada é instalado nem gravado. Não roda no `cargo test` comum (ver o script em
//! docs/superpowers/conferir-arquivos-reais-rust.sh).

use std::fs;
use std::io::Read;

use traducoes_ptbr::deteccao;
use traducoes_ptbr::jogos::{self, kotor1};
use traducoes_ptbr::nucleo::{self, Files, Game};

fn inflate(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data)
        .read_to_end(&mut out)
        .expect("zlib");
    out
}

fn check(game: &Game) {
    let data = nucleo::data_dir(game);
    let found = std::env::var_os("SPACEMARINE_DIR")
        .filter(|_| game.key == "spacemarine-ptbr")
        .map(Into::into)
        .or_else(|| deteccao::find_for_terminal(game, &deteccao::steam_roots(), &data, true));
    if let Some(dir) = &found {
        let status = nucleo::status(game, dir, &data);
        println!(
            "{}: {} -> {} ({})",
            game.key,
            dir.display(),
            status.message,
            status.code.name()
        );
    }
    let originals: Result<Files, _> = game
        .files
        .iter()
        .map(|f| {
            fs::read(data.join("original").join(f.name))
                .map(|content| (f.name.to_string(), content))
        })
        .collect();
    let Ok(originals) = originals else {
        println!(
            "{}: pulado, sem a cópia do original em {}",
            game.key,
            data.display()
        );
        return;
    };
    for file in &game.files {
        assert_eq!(
            nucleo::sha(&originals[file.name]),
            file.sha,
            "{}",
            file.name
        );
    }
    if game.key == "kotor1-ptbr" {
        assert_eq!(
            kotor1::text_sha(&originals["dialog.tlk"]).unwrap(),
            kotor1::TEXT_SHA
        );
    }
    let (built, message) = (game.build)(&originals).expect("monta");
    println!("{message}");
    let Some(dir) = found else {
        println!("{}: sem a pasta do jogo, nada a comparar", game.key);
        return;
    };
    let note = fs::read_to_string(data.join("instalado.json")).unwrap_or_default();
    for file in &game.files {
        let installed = fs::read(nucleo::find_file(&dir, file.rel).expect("arquivo")).expect("lê");
        if !note.contains(&nucleo::sha(&installed)) {
            println!(
                "{}: o arquivo do jogo não é a tradução anotada, nada a comparar",
                file.name
            );
            continue;
        }
        let ours = &built[file.name];
        let header = match file.name {
            "ucs.pc" => 4,
            "ui_common_pc.oppc" => 4100,
            _ => {
                assert!(
                    ours == &installed,
                    "{}: bytes diferentes do instalado",
                    file.name
                );
                println!("ok: {} igual ao instalado, byte a byte", file.name);
                continue;
            }
        };
        assert_eq!(
            ours[..header],
            installed[..header],
            "{}: cabeçalho",
            file.name
        );
        assert!(
            inflate(&ours[header..]) == inflate(&installed[header..]),
            "{}: conteúdo",
            file.name
        );
        println!("ok: {} com o mesmo conteúdo do instalado", file.name);
    }
}

#[test]
#[ignore = "usa os arquivos reais da máquina"]
fn built_files_match_what_is_installed() {
    for game in jogos::all() {
        check(&game);
    }
}
