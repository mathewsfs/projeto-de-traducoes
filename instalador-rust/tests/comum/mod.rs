//! Pastas e jogos falsos usados pelos testes.
#![allow(dead_code)] // cada arquivo de teste usa uma parte

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use traducoes_ptbr::nucleo::{self, Change, Code, Files, Game, GameFile, InstallError, Setup};

pub const ORIG_A: &[u8] = b"ORIG one";
pub const ORIG_B: &[u8] = b"ORIG two"; // cópia de outra loja: aceita por accepts, bytes diferentes

/// Pasta temporária, com acento e espaço no nome, apagada no fim.
pub struct Temp(pub PathBuf);

impl Temp {
    pub fn new(prefix: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let number = COUNT.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("{prefix}{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("pasta temporária");
        // resolvida: os caminhos comparados nos testes são os mesmos que o núcleo devolve
        Temp(if cfg!(windows) {
            dir
        } else {
            dir.canonicalize().expect("pasta temporária")
        })
    }

    pub fn join(&self, part: &str) -> PathBuf {
        self.0.join(part)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn put(path: &Path, content: &[u8]) {
    fs::create_dir_all(path.parent().expect("tem pasta")).expect("cria pasta");
    fs::write(path, content).expect("grava");
}

pub fn get(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

pub fn under(dir: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(dir.to_path_buf(), |path, part| path.join(part))
}

/// Jogo falso em `root/name`, com os arquivos de `rels`.
pub fn folder(root: &Path, name: &str, content: &[u8], rels: &[&str]) -> PathBuf {
    let dir = root.join(name);
    for rel in rels {
        put(&under(&dir, rel), content);
    }
    dir
}

pub fn replace_orig(originals: &Files) -> Files {
    originals
        .iter()
        .map(|(name, content)| {
            let text = String::from_utf8_lossy(content).replace("ORIG", "PTBR");
            (name.clone(), text.into_bytes())
        })
        .collect()
}

pub fn game_with(files: &[(&'static str, &'static str)]) -> Game {
    Game {
        key: "teste-ptbr",
        title: "Jogo de Teste",
        files: files
            .iter()
            .map(|&(name, rel)| GameFile {
                name,
                rel,
                sha: nucleo::sha(ORIG_A),
            })
            .collect(),
        process: "jogo.exe",
        build: Box::new(|originals| {
            Ok((replace_orig(originals), "Tradução instalada: teste.".into()))
        }),
        repair: "Repare na loja.",
        steam_dir: "",
        other_dirs: Vec::new(),
        markers: Vec::new(),
        accepts: Some(Box::new(|_, data| data.starts_with(b"ORIG"))),
    }
}

pub fn game() -> Game {
    game_with(&[("texto.dat", "Dados/texto.dat")])
}

pub fn closed(_: &str) -> bool {
    false
}

pub fn setup(data: &Path) -> Setup<'static> {
    let mut setup = Setup::new(data.to_path_buf());
    setup.running = &closed;
    setup
}

pub fn install(game: &Game, dir: &Path, data: &Path) -> Result<String, InstallError> {
    nucleo::install(game, dir, &setup(data), &mut Vec::<Change>::new())
}

pub fn uninstall(game: &Game, dir: &Path, data: &Path) -> Result<String, InstallError> {
    nucleo::uninstall(game, dir, &setup(data), &mut Vec::<Change>::new())
}

pub fn state(game: &Game, dir: &Path, data: &Path) -> (Code, bool, bool) {
    let status = nucleo::status(game, dir, data);
    (status.code, status.can_install, status.can_uninstall)
}

pub fn leftovers(dir: &Path) -> bool {
    fs::read_dir(dir).expect("lê pasta").flatten().any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            leftovers(&path)
        } else {
            path.to_string_lossy().ends_with(".ptbr-tmp")
        }
    })
}
