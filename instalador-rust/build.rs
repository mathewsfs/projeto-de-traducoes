//! No Windows, põe no .exe o ícone, a informação de versão e o manifesto. O arquivo .res é montado aqui mesmo,
//! sem ferramenta de fora: o ligador do MSVC o aceita como qualquer outro objeto.

#[path = "src/icone.rs"]
mod icone;

use std::path::PathBuf;

const PORTUGUESE_BRAZIL: u16 = 0x0416;
const ICON_SIZES: [u32; 4] = [16, 32, 48, 64];

/// Pede o usuário comum (nunca administrador) e avisa que a janela sabe a escala de cada monitor.
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
    </windowsSettings>
  </application>
</assembly>
"#;

fn words(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn utf16(text: &str) -> Vec<u8> {
    words(&text.encode_utf16().chain([0]).collect::<Vec<_>>())
}

fn pad(out: &mut Vec<u8>) {
    out.resize(out.len().next_multiple_of(4), 0);
}

/// Um recurso do .res, com tipo e nome numéricos.
fn resource(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    let language = if kind == 0 { 0 } else { PORTUGUESE_BRAZIL };
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    out.extend(words(&[0xFFFF, kind, 0xFFFF, name]));
    out.extend(0u32.to_le_bytes());
    out.extend(words(&[if kind == 0 { 0 } else { 0x1030 }, language]));
    out.extend([0; 8]);
    out.extend(data);
    pad(out);
}

/// Imagem de um ícone: cabeçalho de bitmap, BGRA de baixo para cima e a máscara (vazia, o alfa vale).
fn bitmap(size: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for value in [40, size, size * 2] {
        out.extend(value.to_le_bytes());
    }
    out.extend(words(&[1, 32]));
    out.extend([0; 24]);
    let rgba = icone::rgba(size);
    for row in rgba.chunks(size as usize * 4).rev() {
        for pixel in row.chunks(4) {
            out.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    let mask_row = size.div_ceil(32) * 4;
    out.resize(out.len() + (mask_row * size) as usize, 0);
    out
}

/// Um nó da informação de versão: tamanho, nome, valor e filhos, cada parte alinhada em 4 bytes.
fn node(key: &str, value: &[u8], text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    // o tamanho do valor é em letras nos textos e em bytes no resto
    let length = if text { value.len() / 2 } else { value.len() };
    let mut out = words(&[0, length as u16, u16::from(text)]);
    out.extend(utf16(key));
    pad(&mut out);
    out.extend(value);
    for child in children {
        pad(&mut out);
        out.extend(child);
    }
    let total = out.len() as u16;
    out[..2].copy_from_slice(&total.to_le_bytes());
    out
}

fn version_info(version: &str) -> Vec<u8> {
    let mut parts = version.split('.').map(|n| n.parse().unwrap_or(0));
    let mut next = || -> u32 { parts.next().unwrap_or(0) };
    let (high, low) = (next() << 16 | next(), next() << 16);
    let fixed: Vec<u8> = [
        0xFEEF04BD, 0x10000, high, low, high, low, 0x3F, 0, 0x40004, 1, 0, 0, 0,
    ]
    .iter()
    .flat_map(|v: &u32| v.to_le_bytes())
    .collect();
    // os mesmos textos do instalador em Python
    let strings = [
        ("CompanyName", "mathewsfs/projeto-de-traducoes"),
        (
            "FileDescription",
            "Instalador das traduções pt-BR (projeto de fã)",
        ),
        ("FileVersion", version),
        ("InternalName", "traducoes-ptbr"),
        ("OriginalFilename", "traducoes-ptbr-windows.exe"),
        ("ProductName", "Traduções pt-BR"),
        ("ProductVersion", version),
    ]
    .map(|(key, value)| node(key, &utf16(value), true, &[]));
    let table = node("041604b0", &[], true, &strings);
    let translation = node(
        "Translation",
        &words(&[PORTUGUESE_BRAZIL, 1200]),
        false,
        &[],
    );
    node(
        "VS_VERSION_INFO",
        &fixed,
        false,
        &[
            node("StringFileInfo", &[], true, &[table]),
            node("VarFileInfo", &[], true, &[translation]),
        ],
    )
}

fn resources(version: &str) -> Vec<u8> {
    let mut out = Vec::new();
    resource(&mut out, 0, 0, &[]); // o .res começa com um recurso vazio
    let mut group = words(&[0, 1, ICON_SIZES.len() as u16]);
    for (id, size) in (1..).zip(ICON_SIZES) {
        let image = bitmap(size);
        resource(&mut out, 3, id, &image);
        group.extend([size as u8, size as u8, 0, 0]);
        group.extend(words(&[1, 32]));
        group.extend((image.len() as u32).to_le_bytes());
        group.extend(id.to_le_bytes());
    }
    resource(&mut out, 14, 1, &group);
    resource(&mut out, 16, 1, &version_info(version));
    resource(&mut out, 24, 1, MANIFEST.as_bytes());
    out
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icone.rs");
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" || var("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let path = PathBuf::from(var("OUT_DIR")).join("traducoes.res");
    std::fs::write(&path, resources(&var("CARGO_PKG_VERSION"))).expect("grava o .res");
    println!("cargo:rustc-link-arg-bins={}", path.display());
    // o manifesto vai dentro do .res; o ligador não põe o dele
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
    // as DLLs importadas vêm só do System32, nunca da pasta do .exe (a de downloads). Não usamos
    // SetDefaultDllDirectories: valeria para o processo todo e barraria as extensões do diálogo de pasta
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
}
