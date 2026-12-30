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
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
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
            !lock.contains(&format!("name = \"{name}\"")),
            "dependência de rede: {name}"
        );
    }
}
