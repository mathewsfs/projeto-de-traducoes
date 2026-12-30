//! Prova contra o instalador em Python: os dois recebem as mesmas entradas falsas e o resultado é comparado.
//! Precisa de um Python com Pillow (variável PYTHON; sem ela, python3 no Linux e python no Windows).

mod comum;

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use comum::*;
use serde_json::{json, Value};
use traducoes_ptbr::deteccao;
use traducoes_ptbr::jogos::{self, kotor1};
use traducoes_ptbr::nucleo::{self, Files, Game};

fn python(args: &[&str]) -> Value {
    let program = std::env::var("PYTHON").unwrap_or_else(|_| {
        if cfg!(windows) {
            "python"
        } else {
            "/usr/bin/python3"
        }
        .into()
    });
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/referencia.py");
    let out = Command::new(&program)
        .args(["-I", "-B", "-X", "utf8"])
        .arg(script)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("sem Python ({program}): {error}"));
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    if out.stdout.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&out.stdout).expect("o Python responde em JSON")
}

fn text(path: &Path) -> &str {
    path.to_str().expect("caminho em UTF-8")
}

/// As entradas inventadas, feitas uma vez por execução.
fn synthetic() -> &'static Path {
    static DIR: OnceLock<Temp> = OnceLock::new();
    let temp = DIR.get_or_init(|| {
        let temp = Temp::new("entradas ");
        python(&["synthetic", text(&temp.0)]);
        temp
    });
    &temp.0
}

fn originals(game: &Game) -> Files {
    game.files
        .iter()
        .map(|f| (f.name.to_string(), get(&synthetic().join(f.name))))
        .collect()
}

#[test]
fn same_games_and_fixed_texts() {
    let python = python(&["games"]);
    let mut rust: Vec<Value> = jogos::all()
        .iter()
        .map(|g| {
            json!({
                "key": g.key, "title": g.title,
                "files": g.files.iter().map(|f| json!([f.name, f.rel, f.sha])).collect::<Vec<_>>(),
                "process": g.process, "repair": g.repair, "steam_dir": g.steam_dir,
                "other_dirs": g.other_dirs, "markers": g.markers, "accepts": g.accepts.is_some(),
            })
        })
        .collect();
    rust.push(json!({"text_sha": kotor1::TEXT_SHA, "no_permission": nucleo::NO_PERMISSION}));
    assert_eq!(python, Value::from(rust));

    for vdf in [
        "\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n",
        "\"path\"\"colado\" \"path\"\n\n \"com \\\" aspas\" \"path\" \"sem fim",
        "\"apps\" \"path\" \"um\" \"path\" \"dois\"",
    ] {
        assert_eq!(python_vdf(vdf), json!(deteccao::parse_vdf(vdf)), "{vdf:?}");
    }
}

fn python_vdf(vdf: &str) -> Value {
    python(&["vdf", vdf])
}

/// A única diferença aceita nas frases: aqui a quantidade de textos sai com ponto de milhar. Põe o ponto no
/// que o Python disse; o resto tem de bater letra a letra.
fn with_thousands(python: &str) -> String {
    let mut parts = python.split("Tradução instalada: ");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let end = part
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(part.len());
        out.push_str("Tradução instalada: ");
        if let Ok(n) = part[..end].parse() {
            out.push_str(&jogos::thousands(n));
        }
        out.push_str(&part[end..]);
    }
    out
}

fn inflate(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data)
        .read_to_end(&mut out)
        .expect("zlib");
    out
}

/// dialog.tlk byte a byte; ucs.pc e .oppc no cabeçalho e no conteúdo descompactado.
#[test]
fn same_built_files() {
    for game in jogos::all() {
        let out = Temp::new("saida ");
        let message = python(&["build", game.key, text(synthetic()), text(&out.0)]);
        let original = originals(&game);
        let (built, rust_message) = (game.build)(&original).expect(game.key);
        assert_eq!(
            with_thousands(message.as_str().expect("frase")),
            rust_message
        );
        for file in &game.files {
            let (ours, theirs) = (&built[file.name], get(&out.join(file.name)));
            assert_ne!(ours, &original[file.name], "{}: não mudou", file.name);
            let header = match file.name {
                "ucs.pc" => 4,
                "ui_common_pc.oppc" => 4100,
                _ => {
                    assert!(ours == &theirs, "{}: bytes diferentes", file.name);
                    continue;
                }
            };
            assert_eq!(ours[..header], theirs[..header], "{}", file.name);
            assert!(
                inflate(&ours[header..]) == inflate(&theirs[header..]),
                "{}: conteúdo diferente",
                file.name
            );
        }
    }
}

/// O jogo de verdade, com os SHA-256 das entradas inventadas.
fn synthetic_game(index: usize) -> (Game, Vec<String>) {
    let mut game = jogos::all().into_iter().nth(index).expect("jogo");
    let shas: Vec<String> = game
        .files
        .iter()
        .map(|f| nucleo::sha(&get(&synthetic().join(f.name))))
        .collect();
    for (file, sha) in game.files.iter_mut().zip(&shas) {
        file.sha = sha.clone();
    }
    (game, shas)
}

fn game_folder(root: &Path, game: &Game) -> PathBuf {
    let dir = root.join("Jogo é este");
    for file in &game.files {
        put(&under(&dir, file.rel), &get(&synthetic().join(file.name)));
    }
    for marker in &game.markers {
        put(&dir.join(marker), b"exe");
    }
    dir
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Rust,
    Python,
}

struct World {
    game: Game,
    shas: Vec<String>,
    folder: PathBuf,
    data: PathBuf,
}

impl World {
    fn new(index: usize, root: &Path) -> Self {
        let (game, shas) = synthetic_game(index);
        let folder = game_folder(root, &game);
        World {
            game,
            shas,
            folder,
            data: root.join("dados"),
        }
    }

    /// Faz a ação por um dos dois e devolve o que ele diria à pessoa.
    fn act(&self, side: Side, action: &str) -> Value {
        if side == Side::Python {
            let request = json!({
                "game": self.game.key, "shas": self.shas, "folder": text(&self.folder),
                "data": text(&self.data), "action": action,
            });
            return python(&["act", &request.to_string()]);
        }
        let mut out = serde_json::Map::new();
        let mut done = Vec::new();
        let setup = setup(&self.data);
        let result = match action {
            "install" => Some(nucleo::install(&self.game, &self.folder, &setup, &mut done)),
            "uninstall" => Some(nucleo::uninstall(
                &self.game,
                &self.folder,
                &setup,
                &mut done,
            )),
            _ => None,
        };
        match result {
            Some(Ok(message)) => out.insert("message".into(), json!(message)),
            Some(Err(error)) => out.insert("refused".into(), json!(error.0)),
            None => None,
        };
        let s = nucleo::status(&self.game, &self.folder, &self.data);
        out.insert(
            "status".into(),
            json!([s.code.name(), s.message, s.can_install, s.can_uninstall]),
        );
        out.insert("report".into(), json!(nucleo::report(&done)));
        out.insert(
            "describe".into(),
            json!(nucleo::describe(&self.game, &self.folder, &self.data)),
        );
        Value::Object(out)
    }

    fn file(&self, index: usize) -> PathBuf {
        under(&self.folder, self.game.files[index].rel)
    }

    fn is_original(&self) -> bool {
        self.game
            .files
            .iter()
            .enumerate()
            .all(|(i, f)| nucleo::sha(&get(&self.file(i))) == f.sha)
    }
}

/// Mesma situação, mesma recusa, mesma lista, passo a passo.
#[test]
fn same_situations_refusals_and_lists() {
    for index in 0..2 {
        let roots = [Temp::new("cena "), Temp::new("cena ")];
        let mut logs = Vec::new();
        for (side, root) in [Side::Rust, Side::Python].into_iter().zip(&roots) {
            let world = World::new(index, &root.0);
            let mut log = Vec::new();
            let mut step = |action: &str| {
                let out = world.act(side, action).to_string();
                log.push(out.replace(json!(text(&root.0)).to_string().trim_matches('"'), "RAIZ"));
            };
            step("status");
            step("uninstall"); // nada instalado
            step("install");
            step("install"); // por cima
            let last = world.game.files.len() - 1;
            let translated = get(&world.file(last));
            put(
                &world.file(last),
                &get(&synthetic().join(world.game.files[last].name)),
            );
            step("status"); // pela metade, ou original quando o jogo tem um arquivo só
            put(&world.file(last), &translated);
            step("uninstall");
            put(&world.file(0), b"outro arquivo qualquer");
            step("status");
            step("install");
            step("uninstall");
            fs::remove_file(world.file(0)).unwrap();
            step("status");
            step("install");
            logs.push(log);
        }
        for (number, (ours, theirs)) in logs[0].iter().zip(&logs[1]).enumerate() {
            assert_eq!(
                ours,
                &with_thousands(theirs),
                "jogo {index}, passo {number}"
            );
        }
    }
}

/// Instalar por um e voltar pelo outro, com o instalado.json de hoje, nos dois sentidos.
#[test]
fn install_by_one_undo_by_the_other() {
    for index in 0..2 {
        for (first, second) in [(Side::Rust, Side::Python), (Side::Python, Side::Rust)] {
            let root = Temp::new("convivio ");
            let world = World::new(index, &root.0);
            let case = format!("jogo {index}: {first:?} instala, {second:?} volta");
            assert!(
                world.act(first, "install").get("message").is_some(),
                "{case}"
            );
            let seen = world.act(second, "status");
            assert_eq!(seen["status"][0], "traduzido", "{case}: {seen}");
            // o outro instala por cima e a volta continua valendo
            assert!(
                world.act(second, "install").get("message").is_some(),
                "{case}"
            );
            assert_eq!(
                world.act(first, "status")["status"][0],
                "traduzido",
                "{case}"
            );
            let back = world.act(second, "uninstall");
            assert!(back.get("message").is_some(), "{case}: {back}");
            assert!(world.is_original(), "{case}");
            assert_eq!(
                world.act(first, "status")["status"][0],
                "original",
                "{case}"
            );
        }
    }
}

/// Os dois formatos antigos de anotação e a origem por pasta.
#[test]
fn old_notes_and_origin_by_folder() {
    // formatos antigos: o que o instalador de antes gravou tem que valer nos dois
    for (old, side) in [0, 1]
        .into_iter()
        .flat_map(|old| [Side::Rust, Side::Python].map(|side| (old, side)))
    {
        let root = Temp::new("antigo ");
        let world = World::new(1, &root.0);
        world.act(Side::Python, "install");
        let note = world.data.join("instalado.json");
        let mut json: Value = serde_json::from_slice(&get(&note)).unwrap();
        let map = json.as_object_mut().unwrap();
        map.remove("pastas");
        if old == 0 {
            map.remove("origens");
        }
        put(&note, json.to_string().as_bytes());
        let back = world.act(side, "uninstall");
        assert!(back.get("message").is_some(), "{old} {side:?}: {back}");
        assert!(world.is_original());
    }

    // duas cópias do KOTOR com o mesmo texto e bytes diferentes: cada uma volta aos seus, seja quem for que volte
    for (first, second) in [(Side::Rust, Side::Python), (Side::Python, Side::Rust)] {
        let root = Temp::new("duas ");
        let a = World::new(0, &root.join("A"));
        let data = a.data.clone();
        let mut b = World::new(0, &root.join("B"));
        b.data = data;
        // B é "de outra loja": mesmos textos, um byte sobrando. O SHA conhecido continua o de A.
        let mut other = get(&b.file(0));
        other.push(0); // sobra no fim: some ao montar, e a tradução das duas sai idêntica
        put(&b.file(0), &other);
        // o TEXT_SHA das entradas inventadas não é o de verdade: a cópia de B entra pela nossa regra
        let expected = kotor1::text_sha(&other).unwrap();
        assert!(kotor1::accepts(&other, &expected));
        let original_a = get(&a.file(0));
        let accepted: nucleo::Accepts = Box::new(move |_, data| kotor1::accepts(data, &expected));
        b.game.accepts = Some(accepted);
        assert!(a.act(first, "install").get("message").is_some());
        // só o Rust consegue receber um accepts trocado; a instalação de B é sempre por ele
        assert!(b.act(Side::Rust, "install").get("message").is_some());
        assert_eq!(
            get(&a.file(0)),
            get(&b.file(0)),
            "a tradução das duas é a mesma"
        );
        assert!(a.act(second, "uninstall").get("message").is_some());
        assert!(b.act(second, "uninstall").get("message").is_some());
        assert_eq!(get(&a.file(0)), original_a, "{first:?}/{second:?}");
        assert_eq!(get(&b.file(0)), other, "{first:?}/{second:?}");
    }
}

fn act_python(world: &World, action: &str, extra: Value) -> Value {
    let mut request = json!({
        "game": world.game.key, "shas": world.shas, "folder": world.folder.to_string_lossy(),
        "data": text(&world.data), "action": action,
    });
    for (key, value) in extra.as_object().expect("objeto") {
        request[key] = value.clone();
    }
    python(&["act", &request.to_string()])
}

/// Cópia de outra loja (mesmos textos, bytes diferentes) pelos dois: mesma situação e ida e volta cruzada.
#[test]
fn other_store_copy_through_python() {
    for (first, second) in [(Side::Rust, Side::Python), (Side::Python, Side::Rust)] {
        let root = Temp::new("loja ");
        let mut world = World::new(0, &root.0);
        let mut other = get(&world.file(0));
        other.push(0);
        put(&world.file(0), &other);
        let expected = kotor1::text_sha(&other).unwrap();
        let sha = expected.clone();
        world.game.accepts = Some(Box::new(move |_, data| kotor1::accepts(data, &sha)));
        let act = |side, action| match side {
            Side::Rust => world.act(Side::Rust, action),
            Side::Python => act_python(&world, action, json!({"text_sha": expected})),
        };
        let (ours, theirs) = (act(Side::Rust, "status"), act(Side::Python, "status"));
        assert_eq!(ours, theirs);
        assert_eq!(ours["status"][0], "outra_loja");
        assert!(act(first, "install").get("message").is_some(), "{first:?}");
        assert!(
            act(second, "uninstall").get("message").is_some(),
            "{second:?}"
        );
        assert_eq!(get(&world.file(0)), other);
    }
}

#[cfg(unix)]
#[test]
fn non_utf8_folder_through_python() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    for (first, second) in [(Side::Rust, Side::Python), (Side::Python, Side::Rust)] {
        let root = Temp::new("bytes ");
        let mut world = World::new(0, &root.0);
        let renamed = root
            .0
            .join(std::ffi::OsString::from_vec(b"jogo \xff".to_vec()));
        fs::rename(&world.folder, &renamed).unwrap();
        world.folder = renamed.clone();
        let hex: String = renamed
            .as_os_str()
            .as_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let original = get(&world.file(0));
        let act = |side, action| match side {
            Side::Rust => world.act(Side::Rust, action),
            Side::Python => act_python(&world, action, json!({"folder_hex": hex})),
        };
        assert!(act(first, "install").get("message").is_some(), "{first:?}");
        assert_eq!(
            act(second, "status")["status"][0],
            "traduzido",
            "{second:?}"
        );
        assert!(
            act(second, "uninstall").get("message").is_some(),
            "{second:?}"
        );
        assert_eq!(get(&world.file(0)), original);
    }
}

/// Arquivo estragado: a mesma situação e a mesma recusa.
#[test]
fn broken_game_files_through_python() {
    for index in 0..2 {
        let root = Temp::new("estragado ");
        let world = World::new(index, &root.0);
        let mut cut = get(&world.file(0));
        cut.truncate(cut.len() / 3);
        for broken in [
            cut,
            b"TLK V3.0\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff".to_vec(),
            Vec::new(),
        ] {
            put(&world.file(0), &broken);
            for action in ["status", "install", "uninstall"] {
                assert_eq!(
                    world.act(Side::Rust, action),
                    world.act(Side::Python, action),
                    "{index} {action}"
                );
            }
        }
    }
}

/// O mesmo conteúdo compactado com outro esforço, como faria outra biblioteca.
fn recompress(path: &Path, header: usize) -> Vec<u8> {
    let data = get(path);
    let mut out = data[..header].to_vec();
    let mut packer = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut packer, &inflate(&data[header..])).unwrap();
    out.extend(packer.finish().unwrap());
    put(path, &out);
    out
}

/// Achado 2: anotação perdida e cópia guardada. O Rust reconhece a tradução compactada de outro jeito (a do
/// Python pode sair assim). O contrário é um limite conhecido: o Python compara os bytes e recusa.
#[test]
fn lost_note_with_a_translation_from_the_other() {
    let root = Temp::new("sem anotação ");
    let world = World::new(1, &root.0);
    let note = world.data.join("instalado.json");
    assert!(world.act(Side::Python, "install").get("message").is_some());
    fs::remove_file(&note).unwrap();
    recompress(&world.file(0), 4);
    recompress(&world.file(1), 4100);
    let again = world.act(Side::Rust, "install");
    assert!(again.get("message").is_some(), "{again}");
    assert_eq!(world.act(Side::Python, "status")["status"][0], "traduzido");
    assert!(world.act(Side::Rust, "uninstall").get("message").is_some());
    assert!(world.is_original());

    assert!(world.act(Side::Rust, "install").get("message").is_some());
    fs::remove_file(&note).unwrap();
    recompress(&world.file(0), 4);
    assert!(world.act(Side::Python, "install").get("refused").is_some());

    // conteúdo diferente continua recusado
    let mut other = get(&world.file(0));
    other.truncate(other.len() - 1);
    put(&world.file(0), &other);
    assert!(world.act(Side::Rust, "install").get("refused").is_some());
}

/// Quem instalou pelo Python não pode ler "outra versão": o que conta é o conteúdo, não os bytes comprimidos.
#[test]
fn installed_by_either_is_recognised_as_this_version() {
    for index in 0..2 {
        for side in [Side::Python, Side::Rust] {
            let root = Temp::new("versao ");
            let world = World::new(index, &root.0);
            assert!(world.act(side, "install").get("message").is_some());
            let started = std::time::Instant::now();
            let same = nucleo::same_version(&world.game, &world.folder, &world.data);
            println!("jogo {index}: conferido em {:?}", started.elapsed());
            assert_eq!(same, Some(true), "jogo {index}, instalado por {side:?}");
        }
    }
}
