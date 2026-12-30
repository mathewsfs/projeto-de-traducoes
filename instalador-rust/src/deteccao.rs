//! Acha a pasta do jogo: bibliotecas da Steam e pastas conhecidas de outras lojas.

use std::path::{Path, PathBuf};

use crate::nucleo::{self, Code, Game};

/// Caminhos das bibliotecas no libraryfolders.vdf (as barras do Windows vêm escapadas).
pub fn parse_vdf(text: &str) -> Vec<String> {
    text.match_indices("\"path\"")
        .filter_map(|(start, key)| {
            let rest = &text[start + key.len()..];
            let value = rest.trim_start();
            if value.len() == rest.len() {
                return None; // sem espaço entre a chave e o valor
            }
            let mut chars = value.strip_prefix('"')?.chars();
            let mut path = String::new();
            loop {
                match chars.next()? {
                    '"' => return Some(path.replace(r"\\", r"\")),
                    '\\' => {
                        path.push('\\');
                        path.push(chars.next()?);
                    }
                    other => path.push(other),
                }
            }
        })
        .collect()
}

#[cfg(not(windows))]
pub fn steam_roots() -> Vec<PathBuf> {
    [
        ".local/share/Steam",
        ".steam/steam",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    ]
    .iter()
    .filter_map(|path| Some(nucleo::home_dir()?.join(path)))
    .collect()
}

#[cfg(windows)]
pub fn steam_roots() -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from(r"C:\Program Files (x86)\Steam")];
    if let Some(path) = steam_path_from_registry() {
        roots.insert(0, PathBuf::from(path.replace('/', "\\")));
    }
    roots
}

#[cfg(windows)]
fn steam_path_from_registry() -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (wide(r"Software\Valve\Steam"), wide("SteamPath"));
    let mut buffer = [0u16; 1024];
    let mut size = std::mem::size_of_val(&buffer) as u32;
    // unsafe: o registro do Windows só se lê pela API dele. As duas cadeias terminam em zero e `size` é o
    // tamanho em bytes do vetor que recebe o valor.
    let error = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let end = buffer.iter().position(|&c| c == 0)?;
    (error == 0).then(|| String::from_utf16_lossy(&buffer[..end]))
}

pub fn steam_libraries(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        let Ok(bytes) = std::fs::read(vdf) else {
            continue;
        };
        let libraries = parse_vdf(&String::from_utf8_lossy(&bytes));
        for library in [root.clone()]
            .into_iter()
            .chain(libraries.into_iter().map(PathBuf::from))
        {
            // comparado como texto, como no Python: Path::eq ignoraria barras sobrando
            if !found
                .iter()
                .any(|seen| seen.as_os_str() == library.as_os_str())
            {
                found.push(library);
            }
        }
    }
    found
}

fn expand_home(path: &str) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => match nucleo::home_dir() {
            Some(home) => home.join(rest),
            None => PathBuf::from(path),
        },
        None => PathBuf::from(path),
    }
}

pub fn candidates(game: &Game, roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if !game.steam_dir.is_empty() {
        dirs.extend(steam_libraries(roots).into_iter().map(|library| {
            library
                .join("steamapps")
                .join("common")
                .join(game.steam_dir)
        }));
    }
    dirs.extend(game.other_dirs.iter().map(|path| expand_home(path)));
    dirs
}

pub fn find(game: &Game, roots: &[PathBuf]) -> Option<PathBuf> {
    candidates(game, roots)
        .into_iter()
        .find(|dir| nucleo::missing(game, dir).is_none())
}

/// Pasta para os comandos de terminal: a já traduzida ou, sem ela, as pastas fixas (Heroic) antes da Steam,
/// que era o padrão dos comandos antigos.
pub fn find_for_terminal(
    game: &Game,
    roots: &[PathBuf],
    data: &Path,
    translated_first: bool,
) -> Option<PathBuf> {
    let dirs = candidates(game, roots);
    let fixed = &dirs[dirs.len() - game.other_dirs.len()..];
    let valid: Vec<&PathBuf> = fixed
        .iter()
        .chain(&dirs)
        .filter(|dir| nucleo::missing(game, dir).is_none())
        .collect();
    let translated = valid.iter().filter(|_| translated_first).find(|dir| {
        matches!(
            nucleo::status(game, dir, data).code,
            Code::Traduzido | Code::Parcial
        )
    });
    translated.or(valid.first()).map(|dir| (*dir).clone())
}
