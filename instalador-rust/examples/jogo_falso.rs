//! A janela com jogos de mentira, para testar e fotografar sem tocar em jogo nenhum. Não vai no programa público.
//!
//! Uso: jogo_falso <pasta vazia> [spacemarine|kotor|ambos] [texto do campo da pasta]
//! A pasta faz as vezes da pasta pessoal: jogos, cópias e anotação ficam todos dentro dela.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use traducoes_ptbr::janela::app;
use traducoes_ptbr::janela::model::Model;
use traducoes_ptbr::jogos;
use traducoes_ptbr::nucleo::{self, Game};

fn folder(home: &Path, game: &Game) -> PathBuf {
    home.join(".steam/steam/steamapps/common")
        .join(game.steam_dir)
}

/// Os dois jogos, com conteúdo e SHA-256 de mentira; a "tradução" só troca ORIG por PTBR.
fn fake_games() -> Vec<Game> {
    jogos::all()
        .into_iter()
        .map(|mut game| {
            for file in &mut game.files {
                file.sha = nucleo::sha(format!("ORIG {}", file.name).as_bytes());
            }
            let message = if game.key == "spacemarine-ptbr" {
                "Tradução instalada: 10.293 de 10.293 textos em português, fonte com til.\n\
                 Dica: para ver as falas traduzidas, ligue as legendas em Opções > Áudio."
            } else {
                "Tradução instalada."
            };
            game.build = Box::new(move |originals| {
                let built = originals
                    .iter()
                    .map(|(name, content)| {
                        let text = String::from_utf8_lossy(content).replace("ORIG", "PTBR");
                        (name.clone(), text.into_bytes())
                    })
                    .collect();
                Ok((built, message.to_string()))
            });
            game.accepts = None;
            game
        })
        .collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(home) = args.next().map(PathBuf::from) else {
        eprintln!("Uso: jogo_falso <pasta vazia> [spacemarine|kotor|ambos] [texto do campo]");
        std::process::exit(2);
    };
    let which = args.next().unwrap_or_else(|| "ambos".into());
    // tudo o que o programa procura na pasta pessoal fica dentro da pasta dada
    for name in ["HOME", "USERPROFILE", "LOCALAPPDATA"] {
        std::env::set_var(name, &home);
    }
    for game in fake_games() {
        let wanted = which == "ambos" || game.key.starts_with(&which);
        let dir = folder(&home, &game);
        for file in &game.files {
            let path = dir.join(file.rel);
            if wanted && !path.exists() {
                fs::create_dir_all(path.parent().expect("tem pasta")).expect("cria a pasta");
                fs::write(path, format!("ORIG {}", file.name)).expect("grava o arquivo falso");
            }
        }
        for marker in &game.markers {
            if wanted {
                fs::write(dir.join(marker), b"").expect("grava o marcador");
            }
        }
    }
    let find_home = home.clone();
    let mut model = Model::new(
        Arc::new(fake_games),
        Box::new(move |game| {
            let dir = folder(&find_home, game);
            nucleo::missing(game, &dir).is_none().then_some(dir)
        }),
        None,
        Arc::new(|_| false),
    );
    if let Some(text) = args.next() {
        model.set_folder(Path::new(&text));
    }
    if let Err(failure) = app::run(model) {
        eprintln!("{}", failure.message());
        std::process::exit(1);
    }
}
