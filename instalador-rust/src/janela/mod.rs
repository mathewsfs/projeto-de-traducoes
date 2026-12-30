//! A janela do instalador: a mesma aparência de instalador clássico da janela em Python, desenhada aqui mesmo.
//!
//! `model` guarda o estado e as regras, `view` desenha e diz onde está cada coisa, `input` trata teclado e mouse;
//! só `app` conhece o sistema de janelas.
pub mod app;
pub mod canvas;
pub mod clipboard;
pub mod fonts;
pub mod input;
pub mod model;
pub mod view;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
