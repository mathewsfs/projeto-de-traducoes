//! Regras de arquivo das traduções: situação da pasta, instalar e voltar ao original.
//!
//! Nada é gravado no jogo antes de existir uma cópia conferida do original, e arquivo desconhecido nunca é
//! sobrescrito. Cópias são achadas pelo conteúdo (SHA-256). A anotação guarda, por pasta do jogo, de qual original
//! veio cada tradução, para duas cópias do mesmo jogo no computador voltarem cada uma ao seu; numa pasta sem anotação
//! (movida, ou anotada por versão antiga) vale o conteúdo. O `instalado.json` é o mesmo do instalador em Python.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};
use std::process::{Command, Stdio};

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

const ORIGINS: &str = "origens"; // sha da tradução gravada -> sha do original de onde ela veio
const FOLDERS: &str = "pastas"; // pasta do jogo -> {sha da tradução: sha do original}
pub const NO_PERMISSION: &str = concat!(
    "Sem permissão para gravar na pasta do jogo. Feche o jogo e tente de novo. Se não resolver, espere o ",
    "antivírus terminar e confira se os arquivos do jogo não estão como \"somente leitura\" (no Linux, a ",
    "permissão da pasta). Só depois, no Windows, feche este programa, clique nele com o botão direito e ",
    "escolha \"Executar como administrador\".",
);

/// Recusa com a mensagem pronta para mostrar à pessoa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallError(pub String);

impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for InstallError {}

/// Nome do arquivo (o de `GameFile::name`) -> conteúdo.
pub type Files = BTreeMap<String, Vec<u8>>;
pub type Build = Box<dyn Fn(&Files) -> Result<(Files, String), String>>;
pub type Accepts = Box<dyn Fn(&str, &[u8]) -> bool>;

pub struct GameFile {
    pub name: &'static str, // chave no instalado.json e nome da cópia
    pub rel: &'static str,  // caminho dentro do jogo, com /
    pub sha: String,        // SHA-256 do original conhecido
}

pub struct Game {
    pub key: &'static str,
    pub title: &'static str,
    pub files: Vec<GameFile>,
    pub process: &'static str,
    pub build: Build,         // originais -> (traduzidos, mensagem)
    pub repair: &'static str, // como reparar os arquivos na loja
    pub steam_dir: &'static str,
    pub other_dirs: Vec<String>,
    pub markers: Vec<&'static str>, // outros arquivos que provam que a pasta é a do jogo
    pub accepts: Option<Accepts>,   // é um original de outra loja?
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Trocado,
    Regravado, // mesmo conteúdo
    Criado,
    Atualizado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Jogo,
    Copia,
    Anotacao,
}

/// Um arquivo que ficou gravado no disco durante uma instalação ou uma volta.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Change {
    pub kind: Kind,
    pub role: Role,
    pub path: PathBuf,
}

const CHANGE_LABELS: [(Kind, Role, &str); 6] = [
    (Kind::Trocado, Role::Jogo, "Arquivos do jogo trocados"),
    (
        Kind::Regravado,
        Role::Jogo,
        "Arquivos do jogo gravados de novo (conteúdo igual ao de antes)",
    ),
    (Kind::Criado, Role::Copia, "Criado: cópia do original"),
    (Kind::Atualizado, Role::Copia, "Refeita: cópia do original"),
    (
        Kind::Criado,
        Role::Anotacao,
        "Criado: anotação do que foi instalado",
    ),
    (
        Kind::Atualizado,
        Role::Anotacao,
        "Atualizado: anotação do que foi instalado (já existia)",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    SemPasta,
    NaoEOJogo,
    Original,
    OutraLoja,
    Traduzido,
    Parcial,
    Desconhecido,
}

impl Code {
    /// O mesmo nome usado pelo instalador em Python.
    pub fn name(self) -> &'static str {
        match self {
            Code::SemPasta => "sem_pasta",
            Code::NaoEOJogo => "nao_e_o_jogo",
            Code::Original => "original",
            Code::OutraLoja => "outra_loja",
            Code::Traduzido => "traduzido",
            Code::Parcial => "parcial",
            Code::Desconhecido => "desconhecido",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub code: Code,
    pub message: String,
    pub can_install: bool,
    pub can_uninstall: bool,
}

/// Onde as coisas ficam e o que toca o sistema; os testes trocam o que precisam.
pub struct Setup<'a> {
    pub data: PathBuf,
    pub running: &'a dyn Fn(&str) -> bool,
    pub replace: &'a dyn Fn(&Path, &Path) -> io::Result<()>,
    pub sync: &'a dyn Fn(&File) -> io::Result<()>,
}

impl Setup<'_> {
    pub fn new(data: PathBuf) -> Self {
        Setup {
            data,
            running: &game_running,
            replace: &|from, to| fs::rename(from, to),
            sync: &File::sync_all,
        }
    }
}

pub fn sha(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A mensagem do sistema, sem o " (os error N)" que o Rust acrescenta.
fn reason(error: &io::Error) -> String {
    let text = error.to_string();
    match text.rfind(" (os error ") {
        Some(end) => text[..end].to_string(),
        None => text,
    }
}

fn permission_denied(error: &io::Error) -> bool {
    // no Windows, arquivo em uso (32, 33) e disco protegido (19) também contam, como no instalador em Python
    error.kind() == io::ErrorKind::PermissionDenied
        || (cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 19 | 32 | 33)))
}

fn suffixed(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn discard(path: &Path) {
    let _ = fs::remove_file(path);
}

fn write_tmp(setup: &Setup, path: &Path, data: &[u8]) -> io::Result<PathBuf> {
    let tmp = suffixed(path, ".ptbr-tmp");
    discard(&tmp); // create_new não segue um link deixado neste nome
    let written = (|| {
        let mut file = File::options().write(true).create_new(true).open(&tmp)?;
        file.write_all(data)?;
        (setup.sync)(&file)?;
        // no Windows o modo só diz "somente leitura", e travaria a troca
        #[cfg(unix)]
        if let Ok(meta) = fs::metadata(path) {
            // arquivo novo, ou disco que não aceita mudar o modo: segue assim mesmo
            let _ = fs::set_permissions(&tmp, meta.permissions());
        }
        Ok(())
    })();
    match written {
        Ok(()) => Ok(tmp),
        Err(error) => {
            discard(&tmp);
            Err(error)
        }
    }
}

pub fn write_atomic(setup: &Setup, path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = write_tmp(setup, path, data)?;
    (setup.replace)(&tmp, path).inspect_err(|_| discard(&tmp))
}

pub const NO_HOME: &str =
    "Não achei a sua pasta pessoal, então não há onde guardar a cópia do original. \
                           O jogo não foi alterado.";

/// A pasta pessoal da variável de ambiente ou, sem ela, a que o sistema dá para a conta.
pub fn home_dir() -> Option<PathBuf> {
    #[allow(deprecated)] // a ressalva antiga era sobre o Windows, já corrigida
    let found = std::env::home_dir().filter(|dir| dir.is_absolute());
    found.or_else(account_home)
}

/// Com HOME vazio o Rust não pergunta ao sistema: a conta vem do /etc/passwd.
#[cfg(unix)]
fn account_home() -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let uid = fs::metadata("/proc/self").ok()?.uid().to_string();
    let accounts = fs::read_to_string("/etc/passwd").ok()?;
    accounts.lines().find_map(|line| {
        let fields: Vec<&str> = line.split(':').collect();
        (fields.get(2) == Some(&uid.as_str()))
            .then(|| fields.get(5).map(PathBuf::from))
            .flatten()
            .filter(|dir| dir.is_absolute())
    })
}

#[cfg(not(unix))]
fn account_home() -> Option<PathBuf> {
    None
}

pub fn data_dir(game: &Game) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .filter(|value| cfg!(windows) && !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|home| home.join(".local").join("share")));
    // vazio quando não há pasta pessoal: nada é lido nem gravado ali
    base.map_or_else(PathBuf::new, |base| base.join(game.key))
}

/// Caminho inteiro e sem `.` nem `..`, como o `os.path.abspath` do Python.
fn absolute(path: &Path) -> PathBuf {
    let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if cfg!(windows) {
        return full; // o próprio Windows já resolve os pontos
    }
    let mut clean = PathBuf::new();
    for part in full.components() {
        match part {
            std::path::Component::ParentDir => {
                clean.pop();
            }
            std::path::Component::CurDir => {}
            other => clean.push(other),
        }
    }
    clean
}

/// Caminho real de `rel` dentro do jogo, sem diferenciar maiúsculas de minúsculas; None se não existir.
pub fn find_file(game_dir: &Path, rel: &str) -> Option<PathBuf> {
    let mut path = game_dir.to_path_buf();
    for part in rel.split('/') {
        let direct = path.join(part);
        path = if direct.exists() {
            direct
        } else {
            let wanted = part.to_lowercase();
            fs::read_dir(&path)
                .ok()?
                .flatten()
                .find(|entry| entry.file_name().to_string_lossy().to_lowercase() == wanted)?
                .path()
        };
    }
    path.is_file().then_some(path)
}

/// Primeiro arquivo do jogo que falta na pasta, ou None se ela for mesmo a do jogo.
pub fn missing(game: &Game, game_dir: &Path) -> Option<&'static str> {
    game.files
        .iter()
        .map(|file| file.rel)
        .chain(game.markers.iter().copied())
        .find(|rel| find_file(game_dir, rel).is_none())
}

/// O tasklist do Windows, pelo caminho inteiro: pelo nome, rodaria um posto na pasta deste programa.
pub fn tasklist_path(system_root: Option<OsString>) -> PathBuf {
    let root = system_root
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| OsString::from(r"C:\Windows"));
    PathBuf::from(root).join("System32").join("tasklist.exe")
}

/// Padrão do `pgrep -f`: os colchetes evitam achar o próprio pgrep.
pub fn pgrep_pattern(process: &str) -> String {
    let mut chars = process.chars();
    let mut pattern = format!("[{}]", chars.next().unwrap_or_default());
    for c in chars {
        if r".^$*+?()[]{}|\".contains(c) {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}

#[cfg(windows)]
pub fn game_running(process: &str) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let filter = format!("IMAGENAME eq {process}");
    Command::new(tasklist_path(std::env::var_os("SystemRoot")))
        .args(["/FI", &filter, "/FO", "CSV", "/NH"])
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|out| {
            String::from_utf8_lossy(&out.stdout)
                .to_ascii_lowercase()
                .contains(&process.to_ascii_lowercase())
        })
}

#[cfg(not(windows))]
pub fn game_running(process: &str) -> bool {
    Command::new("pgrep")
        .args(["-f", &pgrep_pattern(process)])
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|out| out.status.success())
}

/// O `instalado.json` lido.
struct State {
    json: Map<String, Value>, // inteiro, para regravar também o que não é usado aqui
    origins: BTreeMap<String, String>,
    folders: BTreeMap<String, BTreeMap<String, String>>,
}

fn table(value: &Value) -> Option<BTreeMap<String, String>> {
    value
        .as_object()?
        .iter()
        .map(|(key, value)| Some((key.clone(), value.as_str()?.to_string())))
        .collect()
}

// O Python guarda um nome de pasta que não é UTF-8 (só no Linux) como \udcXX, que o JSON daqui não aceita.
// Na memória ele vira um caractere de uso privado (U+F7XX) e volta a \udcXX na gravação.
const BYTE_BASE: u32 = 0xf700;

fn from_python_surrogates(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('\\') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let byte = rest
            .strip_prefix("\\udc")
            .and_then(|tail| tail.get(..2))
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .filter(|byte| *byte >= 0x80);
        match byte.and_then(|byte| char::from_u32(BYTE_BASE + byte)) {
            Some(c) => {
                out.push(c);
                rest = &rest[6..];
            }
            None => {
                // outra sequência de escape: copiada inteira, para "\\udc80" continuar sendo texto
                let size = 1 + rest[1..].chars().next().map_or(0, char::len_utf8);
                out.push_str(&rest[..size]);
                rest = &rest[size..];
            }
        }
    }
    out + rest
}

fn to_python_surrogates(text: String) -> String {
    text.chars()
        .map(|c| match u32::from(c).checked_sub(BYTE_BASE) {
            Some(byte @ 0x80..=0xff) => format!("\\udc{byte:02x}"),
            _ => c.to_string(),
        })
        .collect()
}

fn parse_state(game: &Game, data: &Path) -> Option<State> {
    if data.as_os_str().is_empty() {
        return None;
    }
    let text = fs::read_to_string(data.join("instalado.json")).ok()?;
    let json: Value = serde_json::from_str(&from_python_surrogates(&text)).ok()?;
    let Value::Object(json) = json else {
        return None;
    };
    let origins = json.get(ORIGINS).map_or(Some(BTreeMap::new()), table)?;
    let folders = match json.get(FOLDERS) {
        None => BTreeMap::new(),
        Some(value) => value
            .as_object()?
            .iter()
            .map(|(folder, value)| Some((folder.clone(), table(value)?)))
            .collect::<Option<_>>()?,
    };
    let names_ok = game
        .files
        .iter()
        .all(|file| json.get(file.name).is_none_or(Value::is_string));
    names_ok.then_some(State {
        json,
        origins,
        folders,
    })
}

/// Ilegível ou com tipo errado vale como vazio.
fn load_state(game: &Game, data: &Path) -> State {
    let Some(mut state) = parse_state(game, data) else {
        return State {
            json: Map::new(),
            origins: BTreeMap::new(),
            folders: BTreeMap::new(),
        };
    };
    for file in &game.files {
        // anotação antiga, sem origens: veio do original conhecido
        if let Some(done) = state.json.get(file.name).and_then(Value::as_str) {
            if !done.is_empty() {
                state
                    .origins
                    .entry(done.to_string())
                    .or_insert_with(|| file.sha.clone());
            }
        }
    }
    state
}

fn state_bytes(state: &State) -> Vec<u8> {
    let strings = |map: &BTreeMap<String, String>| {
        Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), Value::from(value.as_str())))
                .collect(),
        )
    };
    let mut json = state.json.clone();
    json.insert(ORIGINS.into(), strings(&state.origins));
    let folders = state
        .folders
        .iter()
        .map(|(folder, map)| (folder.clone(), strings(map)))
        .collect();
    json.insert(FOLDERS.into(), Value::Object(folders));
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    serde::Serialize::serialize(&Value::Object(json), &mut serializer)
        .expect("mapa de textos sempre vira JSON");
    to_python_surrogates(String::from_utf8(out).expect("o serde_json grava UTF-8")).into_bytes()
}

#[cfg(unix)]
fn path_text(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut text = String::new();
    for chunk in path.as_os_str().as_bytes().utf8_chunks() {
        text.push_str(chunk.valid());
        text.extend(
            chunk
                .invalid()
                .iter()
                .filter_map(|&byte| char::from_u32(BYTE_BASE + u32::from(byte))),
        );
    }
    text
}

/// Minúsculas como o `os.path.normcase` do Python no Windows.
#[cfg(windows)]
fn path_text(path: &Path) -> String {
    use windows_sys::Win32::Globalization::{LCMapStringEx, LCMAP_LOWERCASE};
    let text = path.to_string_lossy();
    // \\?\ é como o Windows devolve o caminho resolvido; o Python o tira
    let text = match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
    };
    let wide: Vec<u16> = text.replace('/', "\\").encode_utf16().collect();
    let Ok(size) = i32::try_from(wide.len()) else {
        return text;
    };
    let mut lower = vec![0u16; wide.len()];
    // locale invariante: o nome vazio
    let invariant = [0u16];
    // unsafe: só o Windows sabe a tabela de minúsculas que ele usa em nomes de arquivo. Os tamanhos passados
    // são os dos próprios vetores, e a chamada não guarda ponteiros.
    let written = unsafe {
        LCMapStringEx(
            invariant.as_ptr(),
            LCMAP_LOWERCASE,
            wide.as_ptr(),
            size,
            lower.as_mut_ptr(),
            size,
            std::ptr::null(),
            std::ptr::null(),
            0,
        )
    };
    String::from_utf16_lossy(&lower[..written.max(0) as usize])
}

/// Chave da pasta em "pastas": o `normcase(realpath(...))` do Python.
pub fn folder_key(game_dir: &Path) -> String {
    path_text(&fs::canonicalize(game_dir).unwrap_or_else(|_| absolute(game_dir)))
}

/// O que está anotado para esta pasta vale mais que o anotado só pelo conteúdo.
fn known_origins(state: &State, game_dir: &Path) -> BTreeMap<String, String> {
    let mut known = state.origins.clone();
    if let Some(folder) = state.folders.get(&folder_key(game_dir)) {
        known.extend(folder.clone());
    }
    known
}

fn backup_path(file: &GameFile, origin: &str, data: &Path) -> PathBuf {
    let folder = data.join("original");
    if origin == file.sha {
        folder.join(file.name)
    } else {
        folder.join(origin).join(file.name)
    }
}

/// Bytes da cópia guardada, ou None se ela sumiu ou não é mais a mesma.
fn load_backup(file: &GameFile, origin: &str, data: &Path) -> Option<Vec<u8>> {
    if data.as_os_str().is_empty() {
        return None;
    }
    let saved = fs::read(backup_path(file, origin, data)).ok()?;
    (sha(&saved) == origin).then_some(saved)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Content {
    Original,
    Traduzido,
    OutraLoja,
    Desconhecido,
}

/// (situação do arquivo, SHA-256 do original dele)
fn classify(
    game: &Game,
    file: &GameFile,
    content: &[u8],
    origins: &BTreeMap<String, String>,
) -> (Content, Option<String>) {
    let digest = sha(content);
    if digest == file.sha {
        return (Content::Original, Some(digest));
    }
    if let Some(origin) = origins.get(&digest) {
        return (Content::Traduzido, Some(origin.clone()));
    }
    if game
        .accepts
        .as_ref()
        .is_some_and(|accepts| accepts(file.name, content))
    {
        return (Content::OutraLoja, Some(digest));
    }
    (Content::Desconhecido, None)
}

fn unknown_message(game: &Game, file: &GameFile, content: &[u8]) -> String {
    let code = &sha(content)[..12];
    format!(
        "Arquivo do jogo diferente do esperado ({}, código {code}). {}",
        file.rel, game.repair
    )
}

fn answer(
    code: Code,
    message: impl Into<String>,
    can_install: bool,
    can_uninstall: bool,
) -> Status {
    Status {
        code,
        message: message.into(),
        can_install,
        can_uninstall,
    }
}

pub fn status(game: &Game, game_dir: &Path, data: &Path) -> Status {
    if game_dir.as_os_str().is_empty() {
        let message = "Escolha a pasta onde o jogo está instalado.";
        return answer(Code::SemPasta, message, false, false);
    }
    if let Some(lost) = missing(game, game_dir) {
        let message = format!(
            "Esta pasta não parece ser do {} (não achei {lost}).",
            game.title
        );
        return answer(Code::NaoEOJogo, message, false, false);
    }
    let origins = known_origins(&load_state(game, data), game_dir);
    let mut kinds = BTreeSet::new();
    for file in &game.files {
        let read = find_file(game_dir, file.rel)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
            .and_then(fs::read);
        let content = match read {
            Ok(content) => content,
            Err(error) => {
                let message = format!("Não consegui ler {} ({}).", file.rel, reason(&error));
                return answer(Code::Desconhecido, message, false, false);
            }
        };
        let (kind, _) = classify(game, file, &content, &origins);
        if kind == Content::Desconhecido {
            let message = unknown_message(game, file, &content);
            return answer(Code::Desconhecido, message, false, false);
        }
        kinds.insert(kind);
    }
    if kinds.iter().eq([&Content::Traduzido]) {
        return answer(Code::Traduzido, "Tradução instalada.", true, true);
    }
    if kinds.contains(&Content::Traduzido) {
        let message = "Instalação incompleta: clique em \"Instalar tradução\" para terminar ou em \
                       \"Voltar ao original\".";
        return answer(Code::Parcial, message, true, true);
    }
    if kinds.contains(&Content::OutraLoja) {
        let message = "Jogo em inglês (original, cópia de outra loja).";
        return answer(Code::OutraLoja, message, true, false);
    }
    answer(Code::Original, "Jogo em inglês (original).", true, false)
}

/// Com a tradução inteira no lugar: é a que este programa leva? Monta na memória a partir da cópia guardada
/// e compara o conteúdo (o Python comprime diferente). None se não der para saber. Só lê.
pub fn same_version(game: &Game, game_dir: &Path, data: &Path) -> Option<bool> {
    let origins = known_origins(&load_state(game, data), game_dir);
    let mut originals = Files::new();
    let mut installed = Vec::new();
    for file in &game.files {
        let content = fs::read(find_file(game_dir, file.rel)?).ok()?;
        let (kind, origin) = classify(game, file, &content, &origins);
        if kind != Content::Traduzido {
            return None;
        }
        originals.insert(file.name.to_string(), load_backup(file, &origin?, data)?);
        installed.push((file.name, content));
    }
    let (built, _) =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (game.build)(&originals)))
            .ok()?
            .ok()?;
    for (name, content) in installed {
        if !crate::jogos::same_content(name, &content, built.get(name)?) {
            return Some(false);
        }
    }
    Some(true)
}

/// O que a instalação vai fazer, para a pessoa ler antes de clicar.
pub fn describe(game: &Game, game_dir: &Path, data: &Path) -> String {
    let valid = !game_dir.as_os_str().is_empty() && missing(game, game_dir).is_none();
    let mut lines = vec![
        "O que \"Instalar tradução\" faz:".to_string(),
        if game.files.len() == 1 {
            "Troca só este arquivo do jogo:".to_string()
        } else {
            "Troca só estes arquivos do jogo:".to_string()
        },
    ];
    for file in &game.files {
        let (folder, name) = file.rel.rsplit_once('/').unwrap_or(("", file.rel));
        let found = valid.then(|| find_file(game_dir, file.rel)).flatten();
        let (folder, name) = match found {
            Some(path) => {
                let path = absolute(&path);
                (
                    path.parent()
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .into_owned(),
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                )
            }
            None if folder.is_empty() => ("pasta do jogo".to_string(), name.to_string()),
            None => {
                let folder = folder.replace('/', MAIN_SEPARATOR_STR);
                (format!("pasta do jogo, em {folder}"), name.to_string())
            }
        };
        lines.push(format!("{name}, na pasta:\n    {folder}"));
    }
    lines.extend([
        "Antes da troca, o original é guardado em:".to_string(),
        format!("    {}", data.join("original").display()),
        String::new(),
        "Nada é instalado no sistema: fora o que está acima, o programa só grava a cópia do original e uma \
         anotação do que instalou."
            .to_string(),
        "Este programa não acessa a internet.".to_string(),
        "Dá para voltar atrás: o botão \"Voltar ao original\" devolve os arquivos em inglês.".to_string(),
    ]);
    lines.join("\n")
}

/// Lista, por tipo, dos arquivos que ficaram gravados.
pub fn report(done: &[Change]) -> String {
    let mut lines = Vec::new();
    for (kind, role, label) in CHANGE_LABELS {
        let paths: Vec<_> = done
            .iter()
            .filter(|change| (change.kind, change.role) == (kind, role))
            .collect();
        if !paths.is_empty() {
            lines.push(format!("{label}:"));
            lines.extend(
                paths
                    .iter()
                    .map(|change| format!("    {}", change.path.display())),
            );
        }
    }
    lines.join("\n")
}

struct Current<'a> {
    file: &'a GameFile,
    path: PathBuf,
    content: Vec<u8>,
}

/// Confere pasta e jogo fechado e lê os arquivos do jogo.
fn current_files<'a>(
    game: &'a Game,
    game_dir: &Path,
    setup: &Setup,
) -> Result<Vec<Current<'a>>, InstallError> {
    let situation = status(game, game_dir, &setup.data);
    if matches!(situation.code, Code::SemPasta | Code::NaoEOJogo) {
        return Err(InstallError(situation.message));
    }
    if (setup.running)(game.process) {
        return Err(InstallError("Feche o jogo antes de continuar.".into()));
    }
    game.files
        .iter()
        .map(|file| {
            let path = find_file(game_dir, file.rel)
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound));
            path.and_then(|path| {
                let content = fs::read(&path)?;
                Ok(Current {
                    file,
                    path,
                    content,
                })
            })
            .map_err(|error| {
                let why = reason(&error);
                InstallError(format!("Não consegui ler os arquivos do jogo ({why})."))
            })
        })
        .collect()
}

/// Troca todos os arquivos ou nenhum. changes: (caminho, bytes atuais, bytes novos)
fn swap(
    setup: &Setup,
    changes: &[(&Path, &[u8], &[u8])],
    log: &mut Vec<Change>,
) -> Result<(), InstallError> {
    let mut tmps = Vec::new();
    let mut done = Vec::new();
    let result = (|| -> io::Result<()> {
        for (path, _, new) in changes {
            tmps.push(write_tmp(setup, path, new)?);
        }
        for (tmp, (path, old, new)) in tmps.iter().zip(changes) {
            (setup.replace)(tmp, path)?;
            let change = Change {
                kind: if new == old {
                    Kind::Regravado
                } else {
                    Kind::Trocado
                },
                role: Role::Jogo,
                path: absolute(path),
            };
            log.push(change.clone());
            done.push((*path, *old, change));
        }
        Ok(())
    })();
    let Err(error) = result else {
        return Ok(());
    };
    for tmp in &tmps {
        discard(tmp);
    }
    for (path, old, change) in done {
        // se não der para devolver: a anotação já foi gravada, a janela mostra "Instalação incompleta"
        if write_atomic(setup, path, old).is_ok() {
            log.retain(|logged| *logged != change);
        }
    }
    Err(InstallError(if permission_denied(&error) {
        NO_PERMISSION.to_string()
    } else {
        format!("Não consegui gravar na pasta do jogo ({}).", reason(&error))
    }))
}

fn lost_backup(game: &Game, file: &GameFile) -> InstallError {
    InstallError(format!(
        "A cópia guardada do original de {} sumiu ou foi alterada. {}",
        file.name, game.repair
    ))
}

/// Instala e devolve a mensagem. `done` recebe um Change por arquivo gravado, mesmo se falhar no meio.
pub fn install(
    game: &Game,
    game_dir: &Path,
    setup: &Setup,
    done: &mut Vec<Change>,
) -> Result<String, InstallError> {
    let data = &setup.data;
    let files = current_files(game, game_dir, setup)?;
    if !data.is_absolute() {
        return Err(InstallError(NO_HOME.into()));
    }
    let mut state = load_state(game, data);
    let known = known_origins(&state, game_dir);
    let mut originals = Files::new();
    let mut origins = BTreeMap::new();
    let mut unsure = Vec::new();
    for current in &files {
        let (kind, origin) = classify(game, current.file, &current.content, &known);
        // desconhecido pode ser a nossa tradução sem anotação: só dá para saber montando a partir da cópia
        let origin = origin.unwrap_or_else(|| current.file.sha.clone());
        if kind == Content::Desconhecido {
            unsure.push(current);
        }
        let original = if matches!(kind, Content::Original | Content::OutraLoja) {
            Some(current.content.clone())
        } else {
            load_backup(current.file, &origin, data)
        };
        let Some(original) = original else {
            return Err(if unsure.is_empty() {
                lost_backup(game, current.file)
            } else {
                InstallError(unknown_message(game, current.file, &current.content))
            });
        };
        originals.insert(current.file.name.to_string(), original);
        origins.insert(current.file.name, origin);
    }
    let incompatible = || {
        InstallError(format!(
            "Esta versão do jogo não é compatível com a tradução. {}",
            game.repair
        ))
    };
    let (built, message) =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (game.build)(&originals)))
            .map_err(|_| incompatible())?
            .map_err(|_| incompatible())?;
    let built_of = |file: &GameFile| built.get(file.name).ok_or_else(incompatible);
    for current in unsure {
        let new = built_of(current.file)?;
        if !crate::jogos::same_content(current.file.name, &current.content, new) {
            return Err(InstallError(unknown_message(
                game,
                current.file,
                &current.content,
            )));
        }
    }
    let mut changes = Vec::new();
    for current in &files {
        let new = built_of(current.file)?;
        changes.push((
            current.path.as_path(),
            current.content.as_slice(),
            new.as_slice(),
        ));
    }

    let not_saved = |error: io::Error| {
        InstallError(format!(
            "Não consegui guardar a cópia do original em {} ({}). O jogo não foi alterado.",
            data.display(),
            reason(&error)
        ))
    };
    let save = |role, path: &Path, content: &[u8], done: &mut Vec<Change>| {
        let kind = if path.exists() {
            Kind::Atualizado
        } else {
            Kind::Criado
        };
        write_atomic(setup, path, content)?;
        done.push(Change {
            kind,
            role,
            path: absolute(path),
        });
        Ok::<_, io::Error>(())
    };
    for current in &files {
        let (file, origin) = (current.file, &origins[current.file.name]);
        if load_backup(file, origin, data).is_none() {
            let path = backup_path(file, origin, data);
            path.parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| save(Role::Copia, &path, &originals[file.name], done))
                .map_err(not_saved)?;
            // relida: o jogo só muda com a cópia boa
            if load_backup(file, origin, data).is_none() {
                return Err(InstallError(format!(
                    "A cópia do original gravada em {} não confere. O jogo não foi alterado.",
                    path.display()
                )));
            }
        }
    }
    // anotado antes da troca: se ela parar no meio, o que já foi trocado continua reconhecido
    let folder = folder_key(game_dir);
    for current in &files {
        let (name, translated) = (current.file.name, sha(built_of(current.file)?));
        state.json.insert(name.into(), translated.clone().into());
        // o primeiro fica: é o de quem não tem pasta anotada
        state
            .origins
            .entry(translated.clone())
            .or_insert_with(|| origins[name].clone());
        state
            .folders
            .entry(folder.clone())
            .or_default()
            .insert(translated, origins[name].clone());
    }
    let note = data.join("instalado.json");
    save(Role::Anotacao, &note, &state_bytes(&state), done).map_err(not_saved)?;
    swap(setup, &changes, done)?;
    Ok(message)
}

pub fn uninstall(
    game: &Game,
    game_dir: &Path,
    setup: &Setup,
    done: &mut Vec<Change>,
) -> Result<String, InstallError> {
    let files = current_files(game, game_dir, setup)?;
    let origins = known_origins(&load_state(game, &setup.data), game_dir);
    let mut restores = Vec::new();
    for current in &files {
        let (kind, origin) = classify(game, current.file, &current.content, &origins);
        if kind == Content::Desconhecido {
            return Err(InstallError(unknown_message(
                game,
                current.file,
                &current.content,
            )));
        }
        if kind == Content::Traduzido {
            let original = origin
                .and_then(|origin| load_backup(current.file, &origin, &setup.data))
                .ok_or_else(|| lost_backup(game, current.file))?;
            restores.push((current, original));
        }
    }
    if restores.is_empty() {
        return Err(InstallError(
            "Não há tradução instalada nesta pasta.".into(),
        ));
    }
    let changes: Vec<_> = restores
        .iter()
        .map(|(current, original)| {
            (
                current.path.as_path(),
                current.content.as_slice(),
                original.as_slice(),
            )
        })
        .collect();
    swap(setup, &changes, done)?;
    Ok("Jogo de volta ao original (inglês).".to_string())
}
