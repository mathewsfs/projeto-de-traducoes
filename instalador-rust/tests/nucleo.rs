//! Os casos de instalador/teste_nucleo.py.

mod comum;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use comum::*;
use traducoes_ptbr::nucleo::{self, Change, Code, Kind, Role};

const ORIGINAL: (Code, bool, bool) = (Code::Original, true, false);
const TRANSLATED: (Code, bool, bool) = (Code::Traduzido, true, true);
const TEXT: &str = "Dados/texto.dat";
const TWO: [(&str, &str); 2] = [("um.dat", "um.dat"), ("dois.dat", "travada/dois.dat")];
const TWO_RELS: [&str; 2] = ["um.dat", "travada/dois.dat"];

fn denied() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "em uso")
}

fn refused(result: Result<String, nucleo::InstallError>) -> String {
    result.expect_err("tinha que recusar").0
}

#[test]
fn round_trip_old_note_and_other_store() {
    let root = Temp::new("jogo çã ");
    let (data, g) = (root.join("dados"), game());
    let a = folder(&root.0, "Jogo A", ORIG_A, &[TEXT]);
    let path = under(&a, TEXT);

    // situações sem jogo
    assert_eq!(
        state(&g, Path::new(""), &data),
        (Code::SemPasta, false, false)
    );
    let wrong = nucleo::status(&g, &root.0, &data); // pasta errada: a de cima
    assert_eq!(wrong.code, Code::NaoEOJogo);
    assert!(wrong.message.contains(TEXT) && !wrong.can_install);

    // ida e volta
    assert_eq!(state(&g, &a, &data), ORIGINAL);
    assert_eq!(
        install(&g, &a, &data).unwrap(),
        "Tradução instalada: teste."
    );
    assert_eq!(get(&path), b"PTBR one");
    assert_eq!(get(&data.join("original").join("texto.dat")), ORIG_A);
    assert_eq!(state(&g, &a, &data), TRANSLATED);
    install(&g, &a, &data).unwrap(); // reinstalar por cima
    assert_eq!(
        uninstall(&g, &a, &data).unwrap(),
        "Jogo de volta ao original (inglês)."
    );
    assert_eq!(get(&path), ORIG_A);
    assert_eq!(state(&g, &a, &data), ORIGINAL);
    assert_eq!(
        refused(uninstall(&g, &a, &data)),
        "Não há tradução instalada nesta pasta."
    );

    // instalado.json antigo (só a chave do arquivo) continua valendo
    let old = root.join("dados-antigos");
    put(&old.join("original").join("texto.dat"), ORIG_A);
    let note = format!("{{\"texto.dat\": \"{}\"}}", nucleo::sha(b"PTBR one"));
    put(&old.join("instalado.json"), note.as_bytes());
    let o = folder(&root.0, "Jogo Antigo", b"PTBR one", &[TEXT]);
    assert_eq!(state(&g, &o, &old), TRANSLATED);
    uninstall(&g, &o, &old).unwrap();
    assert_eq!(get(&under(&o, TEXT)), ORIG_A);

    // outra loja: mesmo texto, bytes diferentes; cada pasta volta aos seus bytes
    let b = folder(&root.0, "Jogo B", ORIG_B, &[TEXT]);
    assert_eq!(state(&g, &b, &data), (Code::OutraLoja, true, false));
    install(&g, &a, &data).unwrap();
    install(&g, &b, &data).unwrap();
    uninstall(&g, &a, &data).unwrap();
    uninstall(&g, &b, &data).unwrap();
    assert_eq!(get(&path), ORIG_A);
    assert_eq!(get(&under(&b, TEXT)), ORIG_B);

    // desconhecido (inclusive a nossa tradução sem anotação): recusa, não toca, botões desligados
    let c = folder(&root.0, "Jogo C", b"PTBR one", &[TEXT]);
    let empty = root.join("dados-vazios");
    assert_eq!(state(&g, &c, &empty), (Code::Desconhecido, false, false));
    assert!(!empty.exists(), "olhar a situação não pode gravar nada");
    let message = refused(install(&g, &c, &empty));
    assert!(message.contains(&nucleo::sha(b"PTBR one")[..12]));
    assert!(message.contains("Repare na loja."));
    refused(uninstall(&g, &c, &empty));
    assert_eq!(get(&under(&c, TEXT)), b"PTBR one");

    // jogo aberto
    let open = |_: &str| true;
    let mut running = setup(&data);
    running.running = &open;
    let result = nucleo::install(&g, &a, &running, &mut Vec::new());
    assert_eq!(refused(result), "Feche o jogo antes de continuar.");

    // cópia guardada alterada: não volta por cima de nada
    install(&g, &a, &data).unwrap();
    let backup = data.join("original").join("texto.dat");
    put(&backup, b"estragada");
    assert!(refused(uninstall(&g, &a, &data)).contains("sumiu ou foi alterada"));
    assert_eq!(get(&path), b"PTBR one");
    put(&backup, ORIG_A);
    uninstall(&g, &a, &data).unwrap();

    // instalado.json quebrado vale como vazio
    put(&data.join("instalado.json"), b"{quebrado");
    assert_eq!(state(&g, &a, &data), ORIGINAL);

    // nome com maiúsculas diferentes
    let d = folder(&root.0, "Jogo D", ORIG_A, &["DADOS/Texto.DAT"]);
    let found = nucleo::find_file(&d, TEXT).expect("acha");
    assert_eq!(
        found.to_string_lossy().to_lowercase(),
        under(&d, "DADOS/Texto.DAT")
            .to_string_lossy()
            .to_lowercase()
    );
    assert!(nucleo::find_file(&d, "Dados/nada.dat").is_none());

    // montagem que falha (erro ou estouro) vira recusa e nada é gravado
    let mut bad = game();
    bad.build = Box::new(|_| Err("x".into()));
    assert!(refused(install(&bad, &a, &data)).contains("não é compatível"));
    bad.build = Box::new(|_| panic!("estouro de propósito"));
    assert!(refused(install(&bad, &a, &data)).contains("não é compatível"));
    assert_eq!(get(&path), ORIG_A);
}

#[test]
fn two_files_are_swapped_all_or_nothing() {
    let root = Temp::new("jogo çã ");
    let (data, g, two) = (root.join("dados"), game(), game_with(&TWO));

    // instalação pela metade é reconhecida e tem saída pelos dois botões
    let e = folder(&root.0, "Jogo E", ORIG_A, &TWO_RELS);
    install(&two, &e, &data).unwrap();
    put(&e.join("um.dat"), ORIG_A);
    assert_eq!(state(&two, &e, &data), (Code::Parcial, true, true));
    uninstall(&two, &e, &data).unwrap();
    assert_eq!(state(&two, &e, &data), ORIGINAL);

    // o segundo em pasta sem escrita: nada é trocado e não sobra temporário
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = e.join("travada");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
        let message = refused(install(&two, &e, &data));
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(message.contains("Sem permissão"), "{message}");
        assert_eq!(get(&e.join("um.dat")), ORIG_A);
        assert!(!leftovers(&e));
    }

    // a troca do segundo arquivo falha depois da do primeiro: o primeiro volta ao que era
    let second = under(&e, "travada/dois.dat");
    let broken = |from: &Path, to: &Path| {
        if to == second {
            return Err(denied());
        }
        fs::rename(from, to)
    };
    let mut failing = setup(&data);
    failing.replace = &broken;
    let result = nucleo::install(&two, &e, &failing, &mut Vec::new());
    assert!(refused(result).contains("Sem permissão"));
    assert_eq!(
        state(&two, &e, &data),
        ORIGINAL,
        "nenhum arquivo pode ficar trocado"
    );
    assert!(!leftovers(&e));

    // a nossa tradução com a anotação perdida, mas com a cópia guardada: instalar de novo reconhece e anota
    let a = folder(&root.0, "Jogo A", ORIG_A, &[TEXT]);
    install(&g, &a, &data).unwrap();
    fs::remove_file(data.join("instalado.json")).unwrap();
    assert_eq!(state(&g, &a, &data).0, Code::Desconhecido);
    install(&g, &a, &data).unwrap();
    assert_eq!(state(&g, &a, &data), TRANSLATED);
    uninstall(&g, &a, &data).unwrap();

    // antes do clique: arquivo, pasta, cópia, sem instalar nada, sem internet, com volta
    let text = nucleo::describe(&two, &e, &data);
    let parts = [
        "um.dat".to_string(),
        "dois.dat".to_string(),
        e.join("travada").display().to_string(),
        data.join("original").display().to_string(),
        "Nada é instalado no sistema".to_string(),
        "não acessa a internet".to_string(),
        "voltar atrás".to_string(),
    ];
    for part in parts {
        assert!(text.contains(&part), "{part}");
    }
    let without = nucleo::describe(&g, Path::new(""), &data);
    assert!(
        without.contains("pasta do jogo, em Dados"),
        "sem pasta: diz onde fica"
    );
}

/// (identidade do arquivo, hora da gravação, conteúdo) de tudo o que há na pasta.
type Snapshot = BTreeMap<PathBuf, (u64, std::time::SystemTime, Vec<u8>)>;

fn snapshot(dir: &Path, out: &mut Snapshot) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            snapshot(&path, out);
            continue;
        }
        let meta = fs::metadata(&path).unwrap();
        #[cfg(unix)]
        let id = std::os::unix::fs::MetadataExt::ino(&meta);
        #[cfg(not(unix))]
        let id = 0;
        out.insert(path.clone(), (id, meta.modified().unwrap(), get(&path)));
    }
}

#[test]
fn done_list_is_what_changed_on_disk() {
    let root = Temp::new("jogo çã ");
    let two = game_with(&TWO);
    let home = root.join("conta");
    let (data, h) = (
        home.join("dados"),
        folder(&home, "Jogo H", ORIG_A, &TWO_RELS),
    );
    let (um, dois) = (h.join("um.dat"), under(&h, "travada/dois.dat"));
    let note = data.join("instalado.json");
    let copies = [
        data.join("original").join("um.dat"),
        data.join("original").join("dois.dat"),
    ];
    let take = || {
        let mut all = Snapshot::new();
        snapshot(&home, &mut all);
        all
    };

    let run = |install: bool| -> BTreeSet<Change> {
        let (mut done, before) = (Vec::new(), take());
        std::thread::sleep(std::time::Duration::from_millis(20)); // a hora da gravação tem que mudar
        let action = if install {
            nucleo::install
        } else {
            nucleo::uninstall
        };
        action(&two, &h, &setup(&data), &mut done).unwrap();
        let after = take();
        assert!(
            before.keys().all(|path| after.contains_key(path)),
            "nada é apagado"
        );
        let listed: BTreeSet<_> = done.iter().map(|c| c.path.clone()).collect();
        assert_eq!(listed.len(), done.len());
        let written: BTreeSet<_> = after
            .iter()
            .filter(|(path, value)| before.get(*path) != Some(value))
            .map(|(path, _)| path.clone())
            .collect();
        assert_eq!(listed, written);
        let created: BTreeSet<_> = done
            .iter()
            .filter(|c| c.kind == Kind::Criado)
            .map(|c| c.path.clone())
            .collect();
        let new: BTreeSet<_> = after
            .keys()
            .filter(|path| !before.contains_key(*path))
            .cloned()
            .collect();
        assert_eq!(created, new);
        done.into_iter().collect()
    };

    let change = |kind, role, path: &PathBuf| Change {
        kind,
        role,
        path: path.clone(),
    };
    let first = BTreeSet::from([
        change(Kind::Trocado, Role::Jogo, &um),
        change(Kind::Trocado, Role::Jogo, &dois),
        change(Kind::Criado, Role::Anotacao, &note),
        change(Kind::Criado, Role::Copia, &copies[0]),
        change(Kind::Criado, Role::Copia, &copies[1]),
    ]);
    assert_eq!(run(true), first);
    let again = BTreeSet::from([
        change(Kind::Regravado, Role::Jogo, &um),
        change(Kind::Regravado, Role::Jogo, &dois),
        change(Kind::Atualizado, Role::Anotacao, &note),
    ]);
    assert_eq!(run(true), again, "reinstalar não cria a cópia de novo");
    let back = BTreeSet::from([
        change(Kind::Trocado, Role::Jogo, &um),
        change(Kind::Trocado, Role::Jogo, &dois),
    ]);
    assert_eq!(run(false), back);

    // falha no meio: a lista traz só o que ficou gravado
    let broken_run = |fails: &dyn Fn(&Path, usize) -> bool| -> BTreeSet<PathBuf> {
        let _ = fs::remove_dir_all(&data);
        let (mut done, before) = (Vec::new(), take());
        let seen = RefCell::new(Vec::<PathBuf>::new());
        let broken = |from: &Path, to: &Path| {
            seen.borrow_mut().push(to.to_path_buf());
            let times = seen.borrow().iter().filter(|p| *p == to).count();
            if fails(to, times) {
                return Err(denied());
            }
            fs::rename(from, to)
        };
        let mut failing = setup(&data);
        failing.replace = &broken;
        refused(nucleo::install(&two, &h, &failing, &mut done));
        let after = take();
        let changed: BTreeSet<_> = after
            .iter()
            .filter(|(path, value)| before.get(*path).is_none_or(|old| old.2 != value.2))
            .map(|(path, _)| path.clone())
            .collect();
        let listed: BTreeSet<_> = done.iter().map(|c| c.path.clone()).collect();
        assert_eq!(listed, changed, "{done:?}");
        assert!(!leftovers(&home));
        changed
    };
    let copies_set = BTreeSet::from(copies.clone());
    let mut copies_and_note = copies_set.clone();
    copies_and_note.insert(note.clone());
    assert_eq!(
        broken_run(&|to, _| to == copies[1]),
        BTreeSet::from([copies[0].clone()]),
        "parou na segunda cópia"
    );
    assert_eq!(
        broken_run(&|to, _| to == note),
        copies_set,
        "parou na anotação"
    );
    assert_eq!(
        broken_run(&|to, _| to == dois),
        copies_and_note,
        "troca recusada: o jogo voltou ao que era"
    );
    let mut stuck = copies_and_note.clone();
    stuck.insert(um.clone());
    assert_eq!(
        broken_run(&|to, n| to == dois || (to == um && n > 1)),
        stuck,
        "não deu para devolver o primeiro: a lista tem que dizer"
    );
    uninstall(&two, &h, &data).unwrap();
}

/// (jogo, dados, arquivo) numa subpasta própria.
fn fresh(root: &Path, name: &str, content: &[u8]) -> (PathBuf, PathBuf, PathBuf) {
    let base = root.join(name);
    let dir = folder(&base, "jogo", content, &[TEXT]);
    let file = under(&dir, TEXT);
    (dir, base.join("dados"), file)
}

#[test]
fn review_findings() {
    let root = Temp::new("revisão ");
    let root = &root.0;

    // E1: duas cópias com o mesmo texto e bytes diferentes geram a mesma tradução; cada uma volta aos seus bytes
    let mut same = game();
    same.build = Box::new(|_| {
        let built = [("texto.dat".to_string(), b"PTBR igual".to_vec())].into();
        Ok((built, "ok".into()))
    });
    let (a, data, pa) = fresh(root, "A", ORIG_A);
    let (b, _, pb) = fresh(root, "B", ORIG_B);
    install(&same, &a, &data).unwrap();
    install(&same, &b, &data).unwrap();
    install(&same, &a, &data).unwrap(); // reinstalar não pode trocar a origem de ninguém
    uninstall(&same, &a, &data).unwrap();
    uninstall(&same, &b, &data).unwrap();
    assert_eq!(
        (get(&pa), get(&pb)),
        (ORIG_A.to_vec(), ORIG_B.to_vec()),
        "cada cópia volta ao seu original"
    );
    install(&same, &b, &data).unwrap(); // pasta movida: empate, vale o primeiro original anotado (o de A)
    let moved = root.join("B").join("movida");
    fs::rename(&b, &moved).unwrap();
    uninstall(&same, &moved, &data).unwrap();
    assert_eq!(get(&under(&moved, TEXT)), ORIG_A);

    // anotação antiga (sem "pastas", com ou sem "origens"): instalar em B não muda para onde A volta
    let done = nucleo::sha(b"PTBR igual");
    let olds = [
        format!("{{\"texto.dat\": \"{done}\"}}"),
        format!(
            "{{\"texto.dat\": \"{done}\", \"origens\": {{\"{done}\": \"{}\"}}}}",
            nucleo::sha(ORIG_A)
        ),
    ];
    for (number, old) in olds.iter().enumerate() {
        for again in [false, true] {
            // com e sem reinstalar A depois de B
            let case = format!("antiga{number}{again}");
            let (a, data, pa) = fresh(root, &format!("{case}A"), b"PTBR igual");
            let (b, _, pb) = fresh(root, &format!("{case}B"), ORIG_B);
            put(&data.join("original").join("texto.dat"), ORIG_A);
            put(&data.join("instalado.json"), old.as_bytes());
            install(&same, &b, &data).unwrap();
            if again {
                install(&same, &a, &data).unwrap();
            }
            uninstall(&same, &a, &data).unwrap();
            uninstall(&same, &b, &data).unwrap();
            assert_eq!(
                (get(&pa), get(&pb)),
                (ORIG_A.to_vec(), ORIG_B.to_vec()),
                "{old} {again}"
            );
        }
    }

    // E6/F4: anotação válida como JSON mas com tipo errado, ou funda demais, vale como vazia
    let deep = "[".repeat(100_000) + &"]".repeat(100_000);
    let bads = [
        "{\"texto.dat\": [1]}",
        "{\"origens\": {\"a\": [1]}}",
        "{\"pastas\": [1]}",
        "{\"pastas\": {\"x\": [1]}}",
        &deep,
        "[1]",
        "null",
    ];
    for (number, bad) in bads.iter().enumerate() {
        let g = game();
        let (d, data, _) = fresh(root, &format!("json{number}"), ORIG_A);
        put(&data.join("instalado.json"), bad.as_bytes());
        assert_eq!(state(&g, &d, &data), ORIGINAL, "caso {number}");
        install(&g, &d, &data).unwrap();
        assert_eq!(state(&g, &d, &data), TRANSLATED, "caso {number}");
    }

    // E7: a cópia vai para o disco (fsync) e é relida antes de o jogo ser tocado
    let g = game();
    let (d, data, path) = fresh(root, "sync", ORIG_A);
    let events = RefCell::new(Vec::<Option<PathBuf>>::new()); // None = fsync
    let sync = |file: &File| {
        events.borrow_mut().push(None);
        file.sync_all()
    };
    let replace = |from: &Path, to: &Path| {
        events.borrow_mut().push(Some(to.to_path_buf()));
        fs::rename(from, to)
    };
    let mut watched = setup(&data);
    watched.sync = &sync;
    watched.replace = &replace;
    nucleo::install(&g, &d, &watched, &mut Vec::new()).unwrap();
    let events = events.into_inner();
    assert_eq!(events[0], None);
    assert!(events.iter().position(|e| *e == Some(path.clone())) > Some(0));

    let (d, data, path) = fresh(root, "estraga", ORIG_A);
    let copy = data.join("original").join("texto.dat");
    let spoil = |from: &Path, to: &Path| {
        fs::rename(from, to)?;
        if to == copy {
            fs::write(to, b"disco ruim")?;
        }
        Ok(())
    };
    let mut spoiled = setup(&data);
    spoiled.replace = &spoil;
    let message = refused(nucleo::install(&g, &d, &spoiled, &mut Vec::new()));
    assert!(message.contains("não confere"));
    assert_eq!(get(&path), ORIG_A, "cópia ruim: o jogo não é tocado");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // E8: o modo do arquivo trocado é mantido
        let (d, data, path) = fresh(root, "modo", ORIG_A);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o664)).unwrap();
        install(&g, &d, &data).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o664
        );
        // F3: um link plantado no nome do temporário não faz gravar fora
        let (d, data, path) = fresh(root, "link", ORIG_A);
        let outside = root.join("de-fora");
        put(&outside, b"intocado");
        let mut tmp = path.clone().into_os_string();
        tmp.push(".ptbr-tmp");
        std::os::unix::fs::symlink(&outside, tmp).unwrap();
        install(&g, &d, &data).unwrap();
        assert_eq!(get(&outside), b"intocado");
        assert_eq!(get(&path), b"PTBR one");
        assert!(!fs::symlink_metadata(&path).unwrap().is_symlink());
    }

    // E3: recusa por permissão sugere primeiro o que é simples; administrador por último
    let order: Vec<_> = [
        "Feche o jogo",
        "antivírus",
        "somente leitura",
        "administrador",
    ]
    .iter()
    .map(|part| nucleo::NO_PERMISSION.find(part).expect(part))
    .collect();
    assert!(order.is_sorted(), "{}", nucleo::NO_PERMISSION);
}

/// Novo: a anotação é um arquivo que qualquer um edita; a origem dela não pode escapar da pasta de cópias.
#[test]
fn origin_from_the_note_is_only_a_hash() {
    let root = Temp::new("anotação ");
    let g = game();
    let (d, data, path) = fresh(&root.0, "x", b"PTBR one");
    put(&data.join("fora").join("texto.dat"), ORIG_A);
    let note = format!(
        "{{\"origens\": {{\"{}\": \"../fora\"}}}}",
        nucleo::sha(b"PTBR one")
    );
    put(&data.join("instalado.json"), note.as_bytes());
    assert!(refused(uninstall(&g, &d, &data)).contains("sumiu ou foi alterada"));
    assert_eq!(get(&path), b"PTBR one");
}

/// E5a: a busca pelo jogo aberto acha um processo que existe (o próprio teste); F1: o tasklist é o do Windows.
#[test]
fn running_game() {
    let me = std::env::current_exe().unwrap();
    assert!(nucleo::game_running(
        &me.file_name().unwrap().to_string_lossy()
    ));
    assert!(!nucleo::game_running("nao-existe-7f3a.exe"));
    assert_eq!(nucleo::pgrep_pattern("swkotor.exe"), r"[s]wkotor\.exe");
    for (root, base) in [(None, r"C:\Windows"), (Some(r"D:\Win"), r"D:\Win")] {
        assert_eq!(
            nucleo::tasklist_path(root.map(Into::into)),
            Path::new(base).join("System32").join("tasklist.exe")
        );
    }
}

/// Novo: pasta com nome que não é UTF-8 é anotada como o Python anota, e lida de volta.
#[cfg(unix)]
#[test]
fn folder_name_that_is_not_utf8() {
    use std::os::unix::ffi::OsStrExt;
    let root = Temp::new("bytes ");
    let g = game();
    let name = std::ffi::OsStr::from_bytes(b"jogo \xff");
    let dir = root.0.join(name);
    put(&under(&dir, TEXT), ORIG_A);
    let data = root.join("dados");
    install(&g, &dir, &data).unwrap();
    let note = String::from_utf8(get(&data.join("instalado.json"))).unwrap();
    assert!(note.contains("jogo \\udcff"), "{note}");
    assert_eq!(state(&g, &dir, &data), TRANSLATED);
    uninstall(&g, &dir, &data).unwrap();
    assert_eq!(get(&under(&dir, TEXT)), ORIG_A);
}
