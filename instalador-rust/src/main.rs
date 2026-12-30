//! Entrada do instalador: abre a janela; `--autoteste [log]` confere o executável e sai com 0 ou 1.
// sem a janela preta de console no Windows
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use std::sync::Arc;

use traducoes_ptbr::janela::app;
use traducoes_ptbr::janela::canvas::Canvas;
use traducoes_ptbr::janela::fonts::Fonts;
use traducoes_ptbr::janela::model::Model;
use traducoes_ptbr::janela::view::{self, Pressed, Screen};
use traducoes_ptbr::jogos::{self, kotor1, spacemarine};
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
    draw_window()
}

/// Desenha a janela na memória, sem precisar de tela.
fn draw_window() -> Result<(), String> {
    let mut fonts = Fonts::default();
    let model = Model::new(
        Arc::new(|| jogos::all().into_iter().collect()),
        Box::new(|_| None),
        Some(std::env::temp_dir().join("traducoes-autoteste-dados")),
        Arc::new(|_| false),
    );
    let layout = view::layout(&model, &mut fonts, 1.0, None, 2000);
    let mut pixels = vec![0; (layout.width * layout.height) as usize];
    let mut canvas = Canvas::new(&mut pixels, layout.width, layout.height, 1.0);
    let screen = Screen {
        active: true,
        pressed: Pressed::Nothing,
    };
    view::draw(&mut canvas, &mut fonts, &model, &layout, &screen);
    let colors: std::collections::HashSet<u32> = pixels.iter().copied().collect();
    if colors.len() < 8 {
        return Err("a janela não foi desenhada".into());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_none_or(|arg| arg != "--autoteste") {
        return match app::run(app::real_model()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => {
                eprintln!("{}", failure.message());
                // no Windows não há terminal: sem a caixa, o clique não faria nada
                #[cfg(windows)]
                rfd::MessageDialog::new()
                    .set_level(rfd::MessageLevel::Error)
                    .set_title("Traduções pt-BR")
                    .set_description(failure.boxed())
                    .show();
                ExitCode::FAILURE
            }
        };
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
