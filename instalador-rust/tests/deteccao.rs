//! Os casos de instalador/teste_deteccao.py.

mod comum;

use std::path::{Path, PathBuf};

use comum::*;
use traducoes_ptbr::deteccao;
use traducoes_ptbr::nucleo::{self, Game, GameFile};

fn vdf(first: &Path, second: &Path) -> String {
    let escape = |p: &Path| p.to_string_lossy().replace('\\', r"\\");
    format!(
        "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
        escape(first),
        escape(second)
    )
}

fn detect_game(rel: &'static str, sha: String) -> Game {
    let mut game = game_with(&[("a.dat", "a.dat")]);
    game.files = vec![GameFile {
        name: "a.dat",
        rel,
        sha,
    }];
    game.accepts = None;
    game.build = Box::new(|_| {
        let built = [("a.dat".to_string(), b"PTBR".to_vec())].into();
        Ok((built, "ok".into()))
    });
    game
}

#[test]
fn steam_libraries_and_other_stores() {
    // Windows, barras escapadas
    assert_eq!(
        deteccao::parse_vdf("\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n"),
        [r"D:\SteamLibrary"]
    );

    let root = Temp::new("steam çã ");
    let steam = root.join("Steam");
    let lib = root.join("Outro Disco").join("SteamLibrary");
    put(
        &steam.join("steamapps").join("libraryfolders.vdf"),
        vdf(&steam, &lib).as_bytes(),
    );
    let missing = root.join("não existe");
    let roots = [steam.clone(), missing, steam.clone()];
    assert_eq!(
        deteccao::steam_libraries(&roots),
        [steam.clone(), lib.clone()]
    );

    let mut g = detect_game("dados/a.dat", "0".repeat(64));
    g.steam_dir = "Jogo T";
    g.markers = vec!["t.exe"];
    let roots = [steam];
    assert_eq!(deteccao::find(&g, &roots), None);
    let dir = lib.join("steamapps").join("common").join("Jogo T");
    put(&under(&dir, "dados/a.dat"), b"");
    assert_eq!(deteccao::find(&g, &roots), None); // falta o marcador t.exe
    put(&dir.join("t.exe"), b"");
    assert_eq!(deteccao::find(&g, &roots), Some(dir));

    let other = root.join("GOG Games").join("Jogo T");
    put(&under(&other, "dados/a.dat"), b"");
    put(&other.join("t.exe"), b"");
    g.steam_dir = "";
    g.other_dirs = [root.join("nada"), other.clone()]
        .map(|p| p.to_string_lossy().into_owned())
        .to_vec();
    assert_eq!(deteccao::find(&g, &[]), Some(other));
}

/// E2: nos comandos de terminal, a cópia já traduzida vem primeiro; sem nenhuma, a do Heroic (other_dirs).
#[test]
fn terminal_prefers_translated_then_heroic() {
    let root = Temp::new("terminal ");
    let [steam, heroic, data]: [PathBuf; 3] = ["Steam", "Heroic", "dados"].map(|n| root.join(n));
    put(
        &steam.join("steamapps").join("libraryfolders.vdf"),
        vdf(&steam, &steam).as_bytes(),
    );
    let in_steam = steam.join("steamapps").join("common").join("Jogo");
    let mut g = detect_game("a.dat", nucleo::sha(b"ORIG"));
    g.steam_dir = "Jogo";
    g.other_dirs = vec![heroic.to_string_lossy().into_owned()];
    for dir in [&in_steam, &heroic] {
        put(&dir.join("a.dat"), b"ORIG");
    }
    let roots = [steam];
    assert_eq!(
        deteccao::find(&g, &roots),
        Some(in_steam.clone()),
        "a janela continua com a Steam primeiro"
    );
    assert_eq!(
        deteccao::find_for_terminal(&g, &roots, &data, true),
        Some(heroic.clone())
    );
    install(&g, &in_steam, &data).unwrap();
    assert_eq!(
        deteccao::find_for_terminal(&g, &roots, &data, true),
        Some(in_steam),
        "a traduzida vem primeiro"
    );
    assert_eq!(
        deteccao::find_for_terminal(&g, &roots, &data, false),
        Some(heroic),
        "para abrir o jogo"
    );
}
