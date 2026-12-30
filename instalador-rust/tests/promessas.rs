//! O README promete que o programa não acessa a internet (a parte do teste_promessas.py que vale aqui).

use std::fs;
use std::path::Path;

fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else {
            out.push((
                path.display().to_string(),
                fs::read_to_string(&path).unwrap(),
            ));
        }
    }
}

#[test]
fn no_network_in_the_code_or_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut code = Vec::new();
    sources(&root.join("src"), &mut code);
    for (path, text) in code {
        for word in ["std::net", "TcpStream", "UdpSocket", "http://", "https://"] {
            assert!(!text.contains(word), "{path} usa {word}");
        }
    }
    // o que entra de fato nos dois executáveis (o Cargo.lock também lista o que só outros sistemas usariam)
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        let out = std::process::Command::new(env!("CARGO"))
            .args([
                "tree",
                "--offline",
                "--locked",
                "-e",
                "normal,build",
                "--prefix",
                "none",
            ])
            .args(["--target", target])
            .current_dir(root)
            .output()
            .expect("cargo tree");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let tree = String::from_utf8_lossy(&out.stdout);
        assert!(
            tree.lines().any(|line| line.starts_with("winit ")),
            "{target}: árvore vazia?"
        );
        for name in [
            "reqwest",
            "hyper",
            "ureq",
            "curl",
            "tokio",
            "mio",
            "socket2",
            "rustls",
            "openssl",
            "webbrowser",
        ] {
            assert!(
                !tree
                    .lines()
                    .any(|line| line.split(' ').next() == Some(name)),
                "{target}: dependência de rede: {name}"
            );
        }
    }
}

/// As licenças que acompanham o programa listam tudo o que o Cargo.lock compila para dentro dele.
#[test]
fn third_party_licenses_are_up_to_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = fs::read_to_string(root.join("LICENCAS-DE-TERCEIROS.txt")).unwrap();
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        let out = std::process::Command::new(env!("CARGO"))
            .args([
                "tree",
                "--offline",
                "--locked",
                "-e",
                "normal",
                "--prefix",
                "none",
            ])
            .args(["--target", target])
            .current_dir(root)
            .output()
            .expect("cargo tree");
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let mut words = line.split(' ');
            let (Some(name), Some(version)) = (words.next(), words.next()) else {
                continue;
            };
            if name != "traducoes-ptbr" {
                let label = format!("{name} {} (", version.trim_start_matches('v'));
                assert!(listed.contains(&label), "{label}: rode licencas.py");
            }
        }
    }
}

/// O que vai embutido sem LICENSE próprio nos crates: se o aviso sumir, a distribuição fica irregular.
#[test]
fn embedded_fonts_and_protocols_are_credited() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = fs::read_to_string(root.join("LICENCAS-DE-TERCEIROS.txt")).unwrap();
    for notice in [
        "Copyright 2022 The Noto Project Authors",
        "Copyright (c) 2009-2011, Understanding Limited",
        "Copyright (c) 2010-2011, Jakub Steiner",
        "SIL OPEN FONT LICENSE Version 1.1",
        "Protocolos do Wayland: ",
        "SPDX-License-Identifier: LGPL-2.1-or-later",
        "Kristian Høgsberg",
        "GNU LESSER GENERAL PUBLIC LICENSE",
        "END OF TERMS AND CONDITIONS",
        "estão em https://github.com/mathewsfs/projeto-de-traducoes",
    ] {
        assert!(listed.contains(notice), "falta o aviso: {notice}");
    }
}
