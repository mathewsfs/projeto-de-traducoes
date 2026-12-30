//! Entrada do instalador. A janela ainda não existe; `--autoteste [log]` confere o executável e sai com 0 ou 1.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use traducoes_ptbr::jogos::{kotor1, spacemarine};
use traducoes_ptbr::nucleo::{self, Game, GameFile, Setup};

fn self_test(root: &Path) -> Result<(), String> {
    let original = b"original".to_vec();
    let game = Game {
        key: "autoteste",
        title: "Autoteste",
        files: vec![GameFile {
            name: "a.dat",
            rel: "a.dat",
            sha: nucleo::sha(&original),
        }],
        process: "nenhum-jogo.exe",
        build: Box::new(|_| {
            let built = [("a.dat".to_string(), b"traduzido".to_vec())].into();
            Ok((built, "ok".to_string()))
        }),
        repair: "",
        steam_dir: "",
        other_dirs: Vec::new(),
        markers: Vec::new(),
        accepts: None,
    };
    let text = |error: std::io::Error| error.to_string();
    let (folder, data) = (root.join("jogo"), root.join("dados"));
    fs::create_dir_all(&folder).map_err(text)?;
    let file = folder.join("a.dat");
    fs::write(&file, &original).map_err(text)?;
    let setup = Setup::new(data);
    let mut done = Vec::new();
    nucleo::install(&game, &folder, &setup, &mut done).map_err(|e| e.0)?;
    if fs::read(&file).map_err(text)? != b"traduzido" {
        return Err("a instalação não trocou o arquivo".into());
    }
    nucleo::uninstall(&game, &folder, &setup, &mut done).map_err(|e| e.0)?;
    if fs::read(&file).map_err(text)? != original {
        return Err("a volta não devolveu o original".into());
    }
    // as traduções têm que estar dentro do executável
    for translation in [kotor1::TRANSLATION, spacemarine::TRANSLATION] {
        if translation
            .lines()
            .filter(|line| line.contains('\t'))
            .count()
            < 1000
        {
            return Err("tradução faltando no executável".into());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_none_or(|arg| arg != "--autoteste") {
        eprintln!("A janela ainda não foi feita nesta versão. Use --autoteste [arquivo de log].");
        return ExitCode::FAILURE;
    }
    let root = std::env::temp_dir().join(format!("traducoes-autoteste-{}", std::process::id()));
    let result = self_test(&root);
    let _ = fs::remove_dir_all(&root);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            if let Some(log) = args.get(1) {
                let _ = fs::write(log, &error);
            }
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
