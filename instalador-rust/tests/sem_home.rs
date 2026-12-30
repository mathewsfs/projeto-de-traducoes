//! Achado 3: sem HOME (ou com ele vazio) a pasta de dados é a da conta do sistema, nunca um "~" ao lado do
//! programa. Um teste só neste arquivo: ele mexe no ambiente do processo.

#![cfg(unix)]

mod comum;

use comum::*;
use traducoes_ptbr::nucleo::{self, NO_HOME};

#[test]
fn without_home_uses_the_account_or_refuses() {
    let real = std::env::var_os("HOME").expect("o teste roda com HOME");
    for value in [None, Some("")] {
        match value {
            None => std::env::remove_var("HOME"),
            Some(empty) => std::env::set_var("HOME", empty),
        }
        let dir = nucleo::data_dir(&game());
        assert!(
            dir.is_absolute() && dir.ends_with(".local/share/teste-ptbr"),
            "{value:?}: {}",
            dir.display()
        );
    }
    std::env::set_var("HOME", real);

    // sem pasta nenhuma: recusa, sem gravar
    let root = Temp::new("sem pasta ");
    let dir = folder(&root.0, "Jogo", ORIG_A, &["Dados/texto.dat"]);
    let nowhere = std::path::Path::new("");
    let refused = install(&game(), &dir, nowhere).unwrap_err();
    assert_eq!(refused.0, NO_HOME);
    assert_eq!(get(&under(&dir, "Dados/texto.dat")), ORIG_A);
    assert!(
        !std::path::Path::new("original").exists()
            && !std::path::Path::new("instalado.json").exists()
    );
}
