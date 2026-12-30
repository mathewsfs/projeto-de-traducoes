//! Os casos de instalador/teste_janela.py e os da janela nova, sem tela: estado, posições, teclado e mouse.

mod comum;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use comum::*;
use traducoes_ptbr::janela::app::Writing;
use traducoes_ptbr::janela::canvas::{Canvas, ERROR, FACE, OK, SELECT};
use traducoes_ptbr::janela::clipboard::{Backend, Clipboard};
use traducoes_ptbr::janela::fonts::{Face, Fallback, Fonts};
use traducoes_ptbr::janela::input::{Input, Key, Request};
use traducoes_ptbr::janela::model::{Action, Focus, Games, Model, Popup, NO_DIALOG};
use traducoes_ptbr::janela::view::{self, Layout, Pressed, Screen};
use traducoes_ptbr::nucleo::Game;

fn games() -> Games {
    Arc::new(|| {
        let mut second = game();
        second.title = "Outro Jogo";
        vec![game_with(&[("texto.dat", "texto.dat")]), second]
    })
}

struct Scene {
    root: Temp,
    model: Model,
    fonts: Fonts,
    input: Input,
}

impl Scene {
    fn new(found: bool) -> Self {
        let root = Temp::new("janela çã ");
        let folder = folder(&root.0, "Jogo A", ORIG_A, &["texto.dat"]);
        let find =
            move |game: &Game| (found && game.title == "Jogo de Teste").then(|| folder.clone());
        let model = Model::new(
            games(),
            Box::new(find),
            Some(root.join("dados")),
            Arc::new(|_| false),
        );
        Scene {
            root,
            model,
            fonts: Fonts::default(),
            input: Input::default(),
        }
    }

    fn folder(&self) -> PathBuf {
        self.root.join("Jogo A")
    }

    fn file(&self) -> PathBuf {
        self.folder().join("texto.dat")
    }

    fn run(&mut self, action: Action) {
        let job = self.model.start(action).expect("botão ligado");
        self.model.finish(job.run());
        self.check();
    }

    /// A conferência que a janela roda fora da sua linha.
    fn check(&mut self) {
        while let Some(check) = self.model.take_check() {
            self.model.checked(check.run());
        }
    }

    fn layout(&mut self) -> Layout {
        view::layout(&self.model, &mut self.fonts, 1.0, None, 1400)
    }

    fn key(&mut self, key: Key) -> Request {
        self.shift_ctrl(key, false, false)
    }

    fn shift_ctrl(&mut self, key: Key, shift: bool, ctrl: bool) -> Request {
        let layout = self.layout();
        self.input.key(&mut self.model, &layout, key, shift, ctrl)
    }

    fn click(&mut self, x: i32, y: i32) -> Request {
        let layout = self.layout();
        self.input
            .motion(&mut self.model, &layout, &mut self.fonts, x, y);
        let first = self.input.press(&mut self.model, &layout, &mut self.fonts);
        let second = self.input.release(&self.model, &layout);
        if first == Request::Nothing {
            second
        } else {
            first
        }
    }
}

#[test]
fn explains_installs_and_goes_back() {
    let mut scene = Scene::new(false);
    let model = &scene.model;
    assert!(model.status.message.contains("Escolha a pasta"));
    assert!(!model.enabled(Focus::Install) && !model.enabled(Focus::Uninstall));
    assert_eq!(
        model.focus,
        Focus::Browse,
        "nada para instalar: foco no Procurar"
    );

    scene.model.set_folder(&scene.root.0.clone()); // pasta errada: a de cima
    assert!(scene.model.status.message.contains("não parece ser"));
    assert!(!scene.model.enabled(Focus::Install));
    assert_eq!(scene.model.default_button(), Some(Focus::Browse));
    scene.model.set_focus(Focus::Text);
    assert_eq!(
        scene.model.default_button(),
        None,
        "botão desligado não é o padrão"
    );

    let pasted = format!("  \"{}\" ", scene.folder().display()); // colada com aspas e espaços
    scene.model.set_folder(Path::new(&pasted));
    assert!(scene.model.status.message.contains("original"));
    assert!(scene.model.enabled(Focus::Install) && !scene.model.enabled(Focus::Uninstall));
    assert_eq!(scene.model.default_button(), Some(Focus::Install));
    let data = scene.root.join("dados");
    for part in [
        "texto.dat".to_string(),
        scene.folder().display().to_string(),
        data.join("original").display().to_string(),
        "Nada é instalado no sistema".into(),
        "não acessa a internet".into(),
        "voltar atrás".into(),
    ] {
        assert!(scene.model.content.contains(&part), "{part}");
    }

    let note = data.join("instalado.json");
    let copy = data.join("original").join("texto.dat");
    let shown = |model: &Model, path: &Path| model.content.contains(&path.display().to_string());
    scene.run(Action::Install);
    let file = scene.file();
    assert!(shown(&scene.model, &file) && shown(&scene.model, &copy) && shown(&scene.model, &note));
    assert!(scene.model.content.contains("Criado: cópia do original"));
    assert!(scene.model.content.contains("Criado: anotação"));
    assert!(scene
        .model
        .content
        .starts_with("Tradução instalada: teste."));
    assert_eq!(get(&file), b"PTBR one");
    assert_eq!(scene.model.status.message, "Tradução instalada.");
    assert!(scene.model.enabled(Focus::Uninstall));

    assert!(!scene.model.enabled(Focus::Install), "já instalada");
    scene.run(Action::Uninstall);
    scene.run(Action::Install); // instalar outra vez: a cópia não é criada de novo e a anotação já existia
    assert!(!shown(&scene.model, &copy));
    assert!(scene.model.content.contains("já estava guardada"));
    assert!(scene.model.content.contains("Atualizado: anotação"));
    assert!(!scene.model.content.contains("Criado"));

    scene.model.running = Arc::new(|_| true); // jogo aberto: a recusa aparece na janela
    scene.run(Action::Uninstall);
    assert!(scene.model.content.starts_with("Feche o jogo"));
    assert!(scene.model.failed, "a recusa fica marcada");
    assert!(scene
        .model
        .content
        .contains("Nenhum arquivo foi criado ou alterado"));
    assert_eq!(get(&file), b"PTBR one");
    scene.model.running = Arc::new(|_| false);
    scene.run(Action::Uninstall);
    assert_eq!(get(&file), ORIG_A);
    assert!(shown(&scene.model, &file) && !shown(&scene.model, &note));
    assert!(scene.model.content.contains("Nada foi criado nem apagado"));

    // falha depois de guardar a cópia: a janela diz o que ficou gravado (arquivo travado para escrita)
    fs::remove_file(&copy).unwrap();
    fs::remove_file(&note).unwrap();
    fs::create_dir(scene.folder().join("texto.dat.ptbr-tmp")).unwrap(); // não dá para criar o temporário
    scene.run(Action::Install);
    assert!(
        scene.model.content.contains("Antes de parar"),
        "{}",
        scene.model.content
    );
    assert!(shown(&scene.model, &copy) && shown(&scene.model, &note));
    assert!(!shown(&scene.model, &file));

    scene.model.set_folder(&scene.folder()); // mexer na pasta volta à explicação
    assert!(scene
        .model
        .content
        .starts_with("O que \"Instalar tradução\" faz"));
}

#[test]
fn found_folder_comes_filled_and_busy_blocks_a_second_click() {
    let mut scene = Scene::new(true);
    assert_eq!(scene.model.field.folder(), scene.folder());
    assert_eq!(scene.model.focus, Focus::Install);
    let job = scene.model.start(Action::Install).expect("botão ligado");
    assert!(
        scene.model.start(Action::Install).is_none(),
        "segundo clique no meio"
    );
    assert!(!scene.model.enabled(Focus::Install) && !scene.model.enabled(Focus::Browse));
    let before = scene.model.field.text();
    scene.model.set_focus(Focus::Entry);
    scene.key(Key::Text("x".into()));
    scene.input.paste(&mut scene.model, "y");
    scene.model.select_game(1);
    assert_eq!((scene.model.field.text(), scene.model.game), (before, 0));
    scene.model.finish(job.run());
    assert!(!scene.model.busy && scene.model.enabled(Focus::Uninstall));
}

#[test]
fn unexpected_panic_is_shown() {
    let root = Temp::new("estouro ");
    let dir = folder(&root.0, "Jogo", ORIG_A, &["texto.dat"]);
    let games: Games = Arc::new(|| vec![game_with(&[("texto.dat", "texto.dat")])]);
    let mut model = Model::new(
        games,
        Box::new(move |_| Some(dir.clone())),
        Some(root.join("dados")),
        Arc::new(|_| panic!("estouro de propósito")),
    );
    let job = model.start(Action::Install).unwrap();
    model.finish(job.run());
    assert!(model
        .content
        .starts_with("Erro inesperado: estouro de propósito"));
    assert!(model.failed && !model.busy);
}

#[test]
fn keyboard_tab_order_enter_space_escape() {
    let mut scene = Scene::new(true);
    let mut seen = Vec::new();
    for _ in 0..6 {
        scene.key(Key::Tab);
        seen.push(scene.model.focus);
    }
    use Focus::*;
    assert_eq!(
        seen,
        [Combo, Entry, Browse, Text, Install, Combo],
        "o botão desligado fica de fora"
    );
    scene.shift_ctrl(Key::Tab, true, false);
    assert_eq!(scene.model.focus, Install);
    assert_eq!(scene.key(Key::Enter), Request::Start(Action::Install));
    assert_eq!(scene.key(Key::Space), Request::Start(Action::Install));
    scene.model.set_focus(Browse);
    assert_eq!(scene.key(Key::Enter), Request::Browse);
    assert_eq!(scene.key(Key::Escape), Request::Nothing);

    // a lista abre pelo teclado; Esc fecha sem trocar; Enter troca de jogo
    scene.model.set_focus(Combo);
    scene.key(Key::Down);
    assert_eq!(scene.model.popup, Some(Popup::Games { marked: 0 }));
    scene.key(Key::Down);
    scene.key(Key::Escape);
    assert_eq!((scene.model.popup.clone(), scene.model.game), (None, 0));
    scene.key(Key::Space);
    scene.key(Key::Down);
    scene.key(Key::Enter);
    assert_eq!(scene.model.game, 1);
    assert_eq!(scene.model.field.text(), "", "jogo não achado: campo vazio");
}

#[test]
fn field_editing_clipboard_and_undo() {
    let mut scene = Scene::new(true);
    scene.model.set_focus(Focus::Browse);
    scene.shift_ctrl(Key::Tab, true, false);
    assert_eq!(scene.model.focus, Focus::Entry);
    let path = scene.folder().display().to_string();
    assert_eq!(
        scene.model.field.selected(),
        path,
        "chegar pelo Tab seleciona tudo"
    );
    assert_eq!(
        scene.shift_ctrl(Key::Ctrl('c'), false, true),
        Request::Copy(path.clone())
    );
    assert_eq!(
        scene.shift_ctrl(Key::Ctrl('x'), false, true),
        Request::Copy(path.clone())
    );
    assert_eq!(scene.model.field.text(), "");
    assert!(scene.model.status.message.contains("Escolha a pasta"));
    assert_eq!(
        scene.shift_ctrl(Key::Ctrl('v'), false, true),
        Request::Paste
    );
    scene.input.paste(&mut scene.model, &format!("{path}\n"));
    assert_eq!(scene.model.field.text(), path);
    assert!(scene.model.enabled(Focus::Install));

    for letter in ["ã", "é", "ç"] {
        scene.key(Key::Text(letter.into()));
    }
    assert_eq!(scene.model.field.text(), format!("{path}ãéç"));
    scene.shift_ctrl(Key::Ctrl('z'), false, true); // as letras seguidas saem juntas
    assert_eq!(scene.model.field.text(), path);
    scene.shift_ctrl(Key::Ctrl('z'), false, true); // o colar
    scene.shift_ctrl(Key::Ctrl('z'), false, true); // o recortar
    assert_eq!(scene.model.field.text(), path);

    scene.key(Key::End);
    scene.shift_ctrl(Key::Left, true, false);
    scene.shift_ctrl(Key::Left, true, false);
    assert_eq!(scene.model.field.selected(), " A");
    scene.key(Key::Delete);
    assert!(scene.model.field.text().ends_with("Jogo"));
    scene.key(Key::Backspace);
    assert!(scene.model.field.text().ends_with("Jog"));
    scene.shift_ctrl(Key::Ctrl('a'), false, true);
    assert_eq!(scene.model.field.selected(), scene.model.field.text());
}

#[test]
fn mouse_clicks_double_click_menu_and_text_copy() {
    let mut scene = Scene::new(true);
    let layout = scene.layout();
    let center = |r: traducoes_ptbr::janela::canvas::Rect| (r.x + r.w / 2, r.y + r.h / 2);
    let (x, y) = center(layout.install);
    assert_eq!(scene.click(x, y), Request::Start(Action::Install));
    let (x, y) = center(layout.uninstall);
    assert_eq!(scene.click(x, y), Request::Nothing, "desligado");

    // soltar fora do botão não aciona
    let (x, y) = center(layout.browse);
    scene
        .input
        .motion(&mut scene.model, &layout, &mut scene.fonts, x, y);
    scene
        .input
        .press(&mut scene.model, &layout, &mut scene.fonts);
    assert_eq!(scene.input.pressed(&scene.model, &layout), Pressed::Browse);
    scene
        .input
        .motion(&mut scene.model, &layout, &mut scene.fonts, 5, 5);
    assert_eq!(scene.input.pressed(&scene.model, &layout), Pressed::Nothing);
    assert_eq!(scene.input.release(&scene.model, &layout), Request::Nothing);

    // lista aberta pelo mouse
    scene.click(layout.combo.x + 100, layout.combo.y + 10);
    assert!(matches!(scene.model.popup, Some(Popup::Games { .. })));
    let items = layout.popup_items(&scene.model, &mut scene.fonts).1;
    scene.click(items[1].1.x + 3, items[1].1.y + 3);
    assert_eq!((scene.model.game, scene.model.popup.is_none()), (1, true));
    scene.model.select_game(0);

    // clique duplo na caixa de texto seleciona a palavra; o menu copia
    let layout = scene.layout();
    let (x, y) = (layout.text.x + 14, layout.text.y + 24);
    scene.click(x, y);
    scene.click(x, y);
    assert_eq!(
        scene.shift_ctrl(Key::Ctrl('c'), false, true),
        Request::Copy("O".into())
    );
    scene.shift_ctrl(Key::Ctrl('a'), false, true);
    let Request::Copy(all) = scene.shift_ctrl(Key::Ctrl('c'), false, true) else {
        panic!("tinha que copiar tudo")
    };
    assert!(all.starts_with("O que \"Instalar tradução\" faz:\n"));
    assert!(
        all.contains(&format!("\n{}", scene.folder().display())),
        "caminho sem o recuo"
    );

    let layout = scene.layout();
    scene.input.motion(
        &mut scene.model,
        &layout,
        &mut scene.fonts,
        200,
        layout.entry.y + 10,
    );
    scene.input.right_click(&mut scene.model, &layout);
    let labels: Vec<_> = layout
        .popup_items(&scene.model, &mut scene.fonts)
        .1
        .into_iter()
        .map(|item| item.0)
        .collect();
    assert_eq!(labels, ["Recortar", "Copiar", "Colar", "Selecionar tudo"]);
    scene.key(Key::Escape);
    scene.input.motion(
        &mut scene.model,
        &layout,
        &mut scene.fonts,
        200,
        layout.text.y + 10,
    );
    scene.input.right_click(&mut scene.model, &layout);
    assert_eq!(
        layout.popup_items(&scene.model, &mut scene.fonts).1.len(),
        2
    );
}

#[test]
fn small_screen_scrolls() {
    let mut scene = Scene::new(true);
    let layout = view::layout(&scene.model, &mut scene.fonts, 1.0, None, 520);
    let bar = layout.scrollbar.as_ref().expect("não cabe: tem barra");
    assert!(layout.height <= 520 && layout.scroll_max > 0);
    assert!(
        layout.install.bottom() <= layout.height,
        "os botões não caem para fora"
    );
    let (x, y) = (bar.thumb.x + 4, bar.thumb.y + 4);
    let input = &mut scene.input;
    input.wheel(&mut scene.model, &layout, -1.0);
    assert!(scene.model.scroll > 0);
    input.wheel(&mut scene.model, &layout, 100.0);
    assert_eq!(scene.model.scroll, 0);
    input.motion(&mut scene.model, &layout, &mut scene.fonts, x, y);
    input.press(&mut scene.model, &layout, &mut scene.fonts);
    input.motion(&mut scene.model, &layout, &mut scene.fonts, x, y + 1000);
    assert_eq!(scene.model.scroll, layout.scroll_max, "arrastar até o fim");
    input.release(&scene.model, &layout);
}

/// Medidas da janela aprovada a 96 dpi, o caminho quebrado com recuo e cor, e o erro com borda.
#[test]
fn layout_colors_and_scales() {
    let mut scene = Scene::new(true);
    let layout = scene.layout();
    assert_eq!(layout.width, 729);
    assert_eq!(
        (
            layout.combo.y,
            layout.entry.y,
            layout.status.y,
            layout.frame.y
        ),
        (39, 109, 155, 192)
    );
    assert_eq!(layout.height, layout.install.bottom() + 14);

    // caminho comprido: todas as linhas dele mantêm o recuo e a cor
    let long = scene
        .root
        .0
        .join("uma pasta bem comprida ".repeat(4).trim())
        .join("outra pasta comprida ".repeat(5).trim());
    put(&long.join("texto.dat"), ORIG_A);
    scene.model.set_folder(&long);
    let layout = scene.layout();
    let path: Vec<_> = layout.lines.iter().filter(|l| l.indent > 0).collect();
    assert!(path.len() > 2 && path.iter().all(|l| l.indent == 18 && l.color == 0x404040));
    for line in &layout.lines {
        let text: String = line.chars.iter().collect();
        let width = scene.fonts.width(text.trim_end(), line.face, 1.0);
        assert!(width <= layout.text.w - 24 - line.indent, "{text}");
    }

    for scale in [1.25, 1.5, 1.75, 2.0] {
        let big = view::layout(&scene.model, &mut scene.fonts, scale, None, 4000);
        assert_eq!(big.width, (729.0 * scale).round() as i32);
        assert!(big.entry.right() < big.browse.x && big.uninstall.right() <= big.width);
    }

    let pixels = |scene: &mut Scene, active: bool| {
        let layout = scene.layout();
        let mut pixels = vec![0; (layout.width * layout.height) as usize];
        let mut canvas = Canvas::new(&mut pixels, layout.width, layout.height, 1.0);
        let screen = Screen {
            active,
            pressed: Pressed::Nothing,
        };
        view::draw(
            &mut canvas,
            &mut scene.fonts,
            &scene.model,
            &layout,
            &screen,
        );
        (pixels, layout)
    };
    let at = |p: &(Vec<u32>, Layout), x: i32, y: i32| p.0[(y * p.1.width + x) as usize];
    scene.model.set_folder(&scene.root.0.clone());
    let wrong = pixels(&mut scene, false);
    assert_eq!(
        at(&wrong, wrong.1.status.x, wrong.1.status.y),
        ERROR,
        "erro com borda, não só com cor de texto"
    );
    scene.model.set_folder(&scene.folder());
    let right = pixels(&mut scene, false);
    assert_eq!(at(&right, right.1.status.x, right.1.status.y), FACE);
    scene.model.set_focus(Focus::Combo);
    let focused = pixels(&mut scene, true);
    assert_eq!(
        at(&focused, focused.1.combo.x + 3, focused.1.combo.y + 4),
        SELECT,
        "foco visível na lista"
    );
}

#[test]
fn missing_letters_do_not_break_the_path() {
    let mut scene = Scene::new(true);
    let dir = scene.root.join("jogo 中文 \u{10ffff}");
    put(&dir.join("texto.dat"), ORIG_A);
    scene.model.set_folder(&dir);
    assert!(
        scene.fonts.advance('\u{10ffff}', Face::Regular, 1.0) > 0,
        "quadradinho"
    );
    assert_eq!(scene.model.field.folder(), dir);
    scene.run(Action::Install);
    assert_eq!(get(&dir.join("texto.dat")), b"PTBR one");
    scene.model.set_focus(Focus::Entry);
    scene.shift_ctrl(Key::Ctrl('a'), false, true);
    assert_eq!(
        scene.shift_ctrl(Key::Ctrl('c'), false, true),
        Request::Copy(dir.display().to_string())
    );
}

#[test]
fn without_a_folder_dialog_it_says_to_paste() {
    let mut scene = Scene::new(false);
    scene.model.no_dialog();
    assert_eq!(scene.model.status.message, NO_DIALOG);
    let layout = scene.layout();
    assert!(layout.status_lines.len() >= 2, "a frase quebra em linhas");
}

#[cfg(unix)]
#[test]
fn chosen_folder_with_non_utf8_name() {
    use std::os::unix::ffi::OsStrExt;
    let mut scene = Scene::new(true);
    let dir = scene.root.0.join(std::ffi::OsStr::from_bytes(b"jogo \xff"));
    put(&dir.join("texto.dat"), ORIG_A);
    scene.model.set_folder(&dir);
    assert!(
        scene.model.enabled(Focus::Install),
        "{}",
        scene.model.status.message
    );
    assert_eq!(
        traducoes_ptbr::nucleo::missing(scene.model.current(), &scene.model.field.folder()),
        None
    );
}

/// Área de transferência que trava ou estoura: quem chama nunca espera nem cai.
#[test]
fn a_stuck_or_broken_clipboard_never_blocks_the_window() {
    struct Bad;
    impl Backend for Bad {
        fn copy(&mut self, text: String) {
            assert!(text != "estoura", "estouro de propósito");
        }
        fn paste(&mut self) -> Option<String> {
            std::thread::sleep(Duration::from_secs(600)); // o outro programa nunca responde
            None
        }
    }
    let (sent, pasted) = mpsc::channel();
    let clipboard = Clipboard::start(|| Bad, move |text| sent.send(text).unwrap());
    let started = Instant::now();
    clipboard.copy("estoura".into());
    clipboard.copy("segue".into());
    clipboard.paste();
    clipboard.copy("presa atrás".into());
    drop(clipboard); // espera um instante e segue sem ela
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(pasted.try_recv().is_err());

    struct Good(String);
    impl Backend for Good {
        fn copy(&mut self, text: String) {
            assert!(text != "estoura", "estouro de propósito");
            self.0 = text;
        }
        fn paste(&mut self) -> Option<String> {
            Some(self.0.clone())
        }
    }
    let (sent, pasted) = mpsc::channel();
    let clipboard = Clipboard::start(|| Good(String::new()), move |t| sent.send(t).unwrap());
    clipboard.copy("caminho".into());
    clipboard.copy("estoura".into());
    clipboard.paste();
    assert_eq!(
        pasted.recv_timeout(Duration::from_secs(5)).unwrap(),
        "caminho"
    );
}

/// Gerenciador de ladrilhos ignora o tamanho mínimo: nada pode estourar, e tudo tem que ser alcançável.
#[test]
fn small_windows_draw_and_stay_usable() {
    let mut scene = Scene::new(true);
    for (width, height) in [
        (640, 615),
        (400, 615),
        (100, 615),
        (729, 200),
        (640, 100),
        (100, 100),
        (1, 1),
    ] {
        for scale in [1.0, 1.5] {
            for focus in [Focus::Combo, Focus::Install, Focus::Uninstall] {
                let layout = view::layout(
                    &scene.model,
                    &mut scene.fonts,
                    scale,
                    Some((width, height)),
                    1400,
                );
                scene.model.focus = focus;
                scene.model.popup = (focus == Focus::Combo).then_some(Popup::Games { marked: 0 });
                let pan = layout.reveal(focus, (0, 0));
                let mut pixels = vec![0; (width * height) as usize];
                let mut canvas = Canvas::new(&mut pixels, width, height, scale);
                canvas.pan(pan.0, pan.1);
                let screen = Screen {
                    active: true,
                    pressed: Pressed::Nothing,
                };
                view::draw(
                    &mut canvas,
                    &mut scene.fonts,
                    &scene.model,
                    &layout,
                    &screen,
                );
                if focus != Focus::Combo && width >= 400 && height >= 100 {
                    let button = if focus == Focus::Install {
                        layout.install
                    } else {
                        layout.uninstall
                    };
                    let inside = button.x >= pan.0
                        && button.right() <= pan.0 + width
                        && button.y >= pan.1
                        && button.bottom() <= pan.1 + height;
                    assert!(
                        inside,
                        "{width}x{height} {scale}: {button:?} fora ({pan:?})"
                    );
                }
                assert!(layout.install.right() <= layout.width);
                assert!(layout.uninstall.right() <= layout.width);
                assert!(layout.install.right() <= layout.uninstall.x);
                assert!(layout.install.bottom() <= layout.height);
            }
        }
    }
    // a roda fora da caixa de texto rola o desenho
    scene.model.popup = None;
    let layout = view::layout(&scene.model, &mut scene.fonts, 1.0, Some((640, 300)), 1400);
    assert!(layout.pan_max().1 > 0);
    scene.input.wheel(&mut scene.model, &layout, -100.0);
    assert_eq!(scene.model.pan.1, layout.pan_max().1);
    // no tamanho natural nada se desloca
    let natural = scene.layout();
    assert_eq!(natural.pan_max(), (0, 0));
    assert!(!natural.narrow);
}

#[test]
fn an_open_folder_dialog_blocks_writing_but_never_forever() {
    let mut scene = Scene::new(true);
    let ticket = scene.model.browse().expect("Procurar ligado");
    assert!(scene.model.start(Action::Install).is_none());
    assert!(!scene.model.enabled(Focus::Browse) && scene.model.browse().is_none());
    scene.model.dialog_answer(ticket, None, false);
    assert!(scene.model.enabled(Focus::Install));

    // o diálogo que não responde: digitar (ou trocar de jogo) solta os botões, e a resposta atrasada não vale
    let ticket = scene.model.browse().unwrap();
    scene.model.set_focus(Focus::Entry);
    scene.key(Key::End);
    scene.key(Key::Text("x".into()));
    scene.key(Key::Backspace);
    assert!(scene.model.enabled(Focus::Install) && scene.model.enabled(Focus::Browse));
    let before = scene.model.field.text();
    let job = scene.model.start(Action::Install).unwrap();
    scene
        .model
        .dialog_answer(ticket, Some(scene.root.0.clone()), false);
    scene.model.finish(job.run());
    assert_eq!(scene.model.field.text(), before);

    let old = scene.model.browse().unwrap();
    scene.model.select_game(1);
    assert!(scene.model.browsing.is_none());
    let new = scene.model.browse().unwrap();
    assert_ne!(old, new);
    scene
        .model
        .dialog_answer(old, Some(scene.root.0.clone()), false);
    assert_eq!(
        scene.model.browsing,
        Some(new),
        "a resposta velha não fecha o novo"
    );
}

/// Um pânico na janela (desenho, teclado) não pode cortar a gravação: o processo espera por ela.
#[test]
fn a_panic_in_the_window_waits_for_the_writing() {
    let (done, finished) = mpsc::channel();
    let result = std::panic::catch_unwind(move || {
        let mut writing = Writing::default();
        writing.start(move || {
            std::thread::sleep(Duration::from_millis(200));
            done.send(()).unwrap();
        });
        panic!("estouro de propósito");
    });
    assert!(result.is_err());
    finished.try_recv().expect("a gravação terminou antes");
}

/// Fonte do sistema lenta, presa ou grande demais: a janela desenha o quadradinho e segue.
#[test]
fn a_slow_or_stuck_system_font_never_blocks_the_window() {
    fn candidates(c: char) -> Vec<PathBuf> {
        vec![PathBuf::from(format!("fonte-{}", u32::from(c)))]
    }
    fn stuck(_: &Path) -> Option<fontdue::Font> {
        std::thread::sleep(Duration::from_secs(3600));
        None
    }
    let (arrived, arrivals) = mpsc::channel();
    let mut fonts = Fonts::with_fallback(Fallback {
        candidates,
        load: stuck,
        wait: Duration::from_millis(200),
    });
    fonts.on_arrival(Box::new(move || {
        let _ = arrived.send(());
    }));
    let started = Instant::now();
    // duas letras que a Noto não tem
    let width = fonts.width("\u{4e2d}\u{6587}", Face::Regular, 1.0);
    assert!(width > 0);
    assert!(
        started.elapsed() < Duration::from_millis(150),
        "esperou a fonte"
    );
    for _ in 0..2 {
        arrivals
            .recv_timeout(Duration::from_secs(5))
            .expect("desistiu no prazo e avisou");
    }
    assert_eq!(fonts.width("\u{4e2d}\u{6587}", Face::Regular, 1.0), width);

    // grande demais não é lida
    let root = Scene::new(false).root;
    let big = root.0.join("enorme.ttf");
    fs::File::create(&big).unwrap().set_len(25 << 20).unwrap();
    assert!((Fallback::default().load)(&big).is_none());
}

/// Rolar sem mover o mouse muda o que está debaixo do ponteiro: vale o que se vê.
#[test]
fn a_click_after_panning_hits_what_is_under_the_pointer_now() {
    let mut scene = Scene::new(true);
    let layout = view::layout(&scene.model, &mut scene.fonts, 1.0, Some((640, 300)), 1400);
    scene.model.pan = layout.clamp_pan((0, i32::MAX));
    let button = layout.install;
    let (x, y) = (
        button.x + 5 - scene.model.pan.0,
        button.y + 5 - scene.model.pan.1,
    );
    scene
        .input
        .motion(&mut scene.model, &layout, &mut scene.fonts, x, y);
    scene
        .input
        .press(&mut scene.model, &layout, &mut scene.fonts);
    assert_eq!(scene.input.pressed(&scene.model, &layout), Pressed::Install);
    assert_eq!(
        scene.input.release(&scene.model, &layout),
        Request::Start(Action::Install)
    );
    // a roda leva o botão para longe; o clique no mesmo lugar não instala mais
    scene.input.wheel(&mut scene.model, &layout, 100.0);
    assert_eq!(scene.model.pan.1, 0);
    scene
        .input
        .press(&mut scene.model, &layout, &mut scene.fonts);
    assert_eq!(scene.input.release(&scene.model, &layout), Request::Nothing);
}

#[test]
fn a_window_a_pixel_short_gets_no_scrollbar() {
    let mut scene = Scene::new(true);
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        for extra in 0..24 {
            // alturas de conteúdo variadas, para pegar as que enchem a última linha
            scene.model.content = format!("Título:{}", "\nlinha".repeat(extra));
            let natural = view::layout(&scene.model, &mut scene.fonts, scale, None, 4000);
            for short in [1, 2] {
                let size = Some((natural.width, natural.height - short));
                let layout = view::layout(&scene.model, &mut scene.fonts, scale, size, 4000);
                assert!(
                    layout.scrollbar.is_none() && layout.scroll_max == 0,
                    "{scale} {extra} {short}"
                );
                assert_eq!(layout.pan_max(), (0, 0));
            }
        }
    }
}

/// Touchpad manda pixels, a roda manda linhas: a decisão entre deslocar e rolar é a mesma.
#[test]
fn a_touchpad_pans_a_small_window_like_the_wheel() {
    let mut scene = Scene::new(true);
    scene.model.content = "linha\n".repeat(60);
    let layout = view::layout(&scene.model, &mut scene.fonts, 1.0, Some((640, 300)), 1400);
    // fora da caixa: leva até os botões
    scene.input.touch(&mut scene.model, &layout, -10_000.0);
    assert_eq!(
        (scene.model.pan.1, scene.model.scroll),
        (layout.pan_max().1, 0)
    );
    scene.input.touch(&mut scene.model, &layout, 10_000.0);
    assert_eq!(scene.model.pan.1, 0);
    // sobre a caixa: rola o texto
    let (x, y) = (layout.text.x + 5, layout.text.y + 5);
    scene
        .input
        .motion(&mut scene.model, &layout, &mut scene.fonts, x, y);
    scene.input.touch(&mut scene.model, &layout, -30.0);
    assert_eq!((scene.model.pan.1, scene.model.scroll), (0, 30));
}

/// Os dois jogos falsos, com a "tradução" deste programa marcada pela versão dada.
fn versioned(version: &'static str) -> Games {
    Arc::new(move || {
        let mut first = game_with(&[("texto.dat", "texto.dat"), ("fonte.dat", "fonte.dat")]);
        first.build = Box::new(move |originals| {
            let built = replace_orig(originals)
                .into_iter()
                .map(|(name, mut content)| {
                    content.extend(version.as_bytes());
                    (name, content)
                })
                .collect();
            Ok((built, "Tradução instalada: teste.".into()))
        });
        let mut second = game_with(&[("texto.dat", "texto.dat")]);
        second.title = "Outro Jogo";
        vec![first, second]
    })
}

fn open_at(root: &Temp, version: &'static str) -> Model {
    let dir = root.join("Jogo");
    let mut model = Model::new(
        versioned(version),
        Box::new(move |game| (game.title == "Jogo de Teste").then(|| dir.clone())),
        Some(root.join("dados")),
        Arc::new(|_| false),
    );
    while let Some(check) = model.take_check() {
        model.checked(check.run());
    }
    model
}

fn installed_game() -> Temp {
    let root = Temp::new("instalado ");
    folder(&root.0, "Jogo", ORIG_A, &["texto.dat", "fonte.dat"]);
    let mut model = open_at(&root, " v1");
    let job = model.start(Action::Install).expect("botão ligado");
    model.finish(job.run());
    root
}

/// Instalar, voltar, sinal verde.
fn buttons(model: &Model) -> (bool, bool, bool) {
    (
        model.enabled(Focus::Install),
        model.enabled(Focus::Uninstall),
        model.installed,
    )
}

const OTHER: &str = "A tradução instalada é de outra versão. Para trocar pela deste programa, \
                     clique em \"Instalar tradução\".";

#[test]
fn an_installed_translation_turns_install_off_and_shows_the_mark() {
    let root = installed_game();
    let model = open_at(&root, " v1");
    assert_eq!(model.status.message, "Tradução instalada.");
    assert_eq!(buttons(&model), (false, true, true));
    assert_ne!(model.focus, Focus::Uninstall);
    assert_ne!(model.focus, Focus::Install);
}

#[test]
fn a_translation_of_another_version_can_be_replaced() {
    let root = installed_game();
    let model = open_at(&root, " v2");
    assert_eq!(model.status.message, OTHER);
    assert_eq!(buttons(&model), (true, true, false));
}

#[test]
fn a_half_installed_or_original_game_is_as_before() {
    let root = installed_game();
    put(&root.join("Jogo").join("fonte.dat"), ORIG_A);
    let model = open_at(&root, " v1");
    assert!(model.status.message.starts_with("Instalação incompleta"));
    assert_eq!(buttons(&model), (true, true, false));
    put(&root.join("Jogo").join("texto.dat"), ORIG_A);
    let model = open_at(&root, " v1");
    assert_eq!(model.status.message, "Jogo em inglês (original).");
    assert_eq!(buttons(&model), (true, false, false));
    assert_eq!(model.focus, Focus::Install);
}

#[test]
fn without_the_saved_original_nothing_is_claimed() {
    let root = installed_game();
    fs::remove_dir_all(root.join("dados").join("original")).unwrap();
    let model = open_at(&root, " v1");
    assert_eq!(model.status.message, "Tradução instalada.");
    assert_eq!(buttons(&model), (true, true, false));
}

#[test]
fn a_disabled_button_never_keeps_or_gets_the_focus() {
    let mut scene = Scene::new(true);
    assert_eq!(scene.model.focus, Focus::Install);
    let job = scene.model.start(Action::Install).unwrap();
    scene.model.finish(job.run());
    // enquanto confere, instalar já fica desligado e o foco saiu dele sem cair em "Voltar"
    assert!(!scene.model.enabled(Focus::Install));
    assert_eq!(scene.model.focus, Focus::Text);
    scene.check();
    assert_eq!(buttons(&scene.model), (false, true, true));
    assert_eq!(scene.model.focus, Focus::Text);
    assert_eq!(scene.key(Key::Enter), Request::Nothing);
    assert_eq!(scene.key(Key::Space), Request::Nothing);
    assert_eq!(scene.model.default_button(), None);

    // voltar com o foco no botão: ele desliga, e um segundo Enter não reinstala
    scene.model.set_focus(Focus::Uninstall);
    scene.run(Action::Uninstall);
    assert_eq!(scene.model.focus, Focus::Text);
    assert_eq!(scene.key(Key::Enter), Request::Nothing);

    // a resposta de uma conferência antiga não vale para o jogo de agora
    scene.run(Action::Install);
    scene.model.set_folder(&scene.folder());
    let old = scene.model.take_check().expect("instalado: confere");
    scene.model.set_focus(Focus::Install);
    scene.model.select_game(1);
    scene.model.checked(old.run());
    assert!(!scene.model.installed);
    assert!(!scene.model.enabled(Focus::Install));
    assert_eq!(scene.model.focus, Focus::Text);
}

/// O confere verde só aparece com a tradução deste programa inteira, em qualquer escala, antes da frase.
#[test]
fn the_green_mark_is_drawn_only_when_installed() {
    let mut scene = Scene::new(true);
    for installed in [false, true] {
        if installed {
            scene.run(Action::Install);
        }
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let layout = view::layout(&scene.model, &mut scene.fonts, scale, None, 4000);
            let (width, height) = (layout.width, layout.height);
            let mut pixels = vec![0; (width * height) as usize];
            let mut canvas = Canvas::new(&mut pixels, width, height, scale);
            let screen = Screen {
                active: true,
                pressed: Pressed::Nothing,
            };
            view::draw(
                &mut canvas,
                &mut scene.fonts,
                &scene.model,
                &layout,
                &screen,
            );
            let green: Vec<(i32, i32)> = (0..pixels.len())
                .filter(|&i| pixels[i] == OK)
                .map(|i| (i as i32 % width, i as i32 / width))
                .collect();
            assert_eq!(!green.is_empty(), installed, "{scale}");
            if installed {
                let across = green.iter().map(|p| p.0).max().unwrap()
                    - green.iter().map(|p| p.0).min().unwrap()
                    + 1;
                assert_eq!(across, (13.0 * scale).round() as i32, "{scale}");
                assert!(
                    green.iter().all(|&(x, y)| layout.status.contains(x, y)),
                    "{scale}"
                );
            }
        }
    }
}

/// A loja devolve o inglês com a janela aberta: ao voltar para ela, a situação é outra.
#[test]
fn coming_back_to_the_window_sees_what_changed_outside() {
    let mut scene = Scene::new(true);
    scene.run(Action::Install);
    let result = scene.model.content.clone();
    scene.model.look_again();
    scene.check();
    assert_eq!(scene.model.content, result, "nada mudou: o resultado fica");
    assert!(scene.model.installed);

    put(&scene.file(), ORIG_A);
    // com o diálogo de pasta aberto não se mexe
    let ticket = scene.model.browse().unwrap();
    scene.model.look_again();
    assert!(scene.model.installed);
    scene.model.dialog_answer(ticket, None, false);
    scene.model.look_again();
    assert_eq!(scene.model.status.message, "Jogo em inglês (original).");
    assert_eq!(buttons(&scene.model), (true, false, false));
}

#[test]
fn the_mark_and_the_missing_dialog_notice_do_not_mix() {
    let mut scene = Scene::new(true);
    scene.run(Action::Install);
    assert!(scene.model.shows_mark());
    let ticket = scene.model.browse().unwrap();
    scene.model.dialog_answer(ticket, None, true);
    assert_eq!(scene.model.status.message, NO_DIALOG);
    assert!(!scene.model.shows_mark());

    // a resposta de "outra versão" não apaga o aviso
    let root = installed_game();
    let dir = root.join("Jogo");
    let mut model = Model::new(
        versioned(" v2"),
        Box::new(move |_| Some(dir.clone())),
        Some(root.join("dados")),
        Arc::new(|_| false),
    );
    let check = model.take_check().unwrap();
    let ticket = model.browse().unwrap();
    model.dialog_answer(ticket, None, true);
    model.checked(check.run());
    assert_eq!(model.status.message, NO_DIALOG);
    assert!(model.enabled(Focus::Install));
}

/// Quem já usou o Procurar escolheu onde está: a resposta da conferência não puxa o foco para Instalar.
#[test]
fn using_browse_keeps_the_focus_from_jumping_to_install() {
    let root = installed_game();
    let other = installed_game();
    // a outra pasta, com os dados dela junto
    let dir = root.join("Jogo");
    let mut model = Model::new(
        versioned(" v2"),
        Box::new(move |_| Some(dir.clone())),
        Some(root.join("dados")),
        Arc::new(|_| false),
    );
    assert_eq!(model.focus, Focus::Browse);
    let first = model.take_check().unwrap();
    let ticket = model.browse().unwrap();
    model.dialog_answer(ticket, Some(other.join("Jogo")), false);
    model.checked(first.run());
    while let Some(check) = model.take_check() {
        model.checked(check.run());
    }
    assert_eq!(model.focus, Focus::Browse);
}
