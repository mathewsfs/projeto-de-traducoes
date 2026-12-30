//! O ícone: a bandeira se lê em todos os tamanhos, separada do balão, e a moldura do botão fica inteira.

use traducoes_ptbr::icone;

const GREEN: [u8; 4] = [0, 151, 57, 255];
const YELLOW: [u8; 4] = [254, 221, 0, 255];
const BLUE: [u8; 4] = [1, 33, 105, 255];
const FACE: [u8; 4] = [212, 208, 200, 255];
const DARK: [u8; 4] = [65, 65, 65, 255];

#[test]
fn the_flag_shows_at_every_size_with_its_border() {
    // os do .exe, o da janela e alguns que não são múltiplos de 16
    for size in [16, 20, 24, 32, 40, 48, 64, 100, 256] {
        let pixels = icone::rgba(size);
        assert_eq!(pixels.len(), (size * size * 4) as usize);
        let at = |x: u32, y: u32| -> [u8; 4] {
            let i = ((y * size + x) * 4) as usize;
            pixels[i..i + 4].try_into().unwrap()
        };
        let edge = |grid: u32| (grid * size).div_ceil(16);
        let flag_x = edge(8)..edge(15);
        let flag_y = edge(10)..edge(15);
        let count = |color| {
            flag_y
                .clone()
                .flat_map(|y| flag_x.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| at(x, y) == color)
                .count()
        };
        for color in [GREEN, YELLOW, BLUE] {
            assert!(count(color) >= 4, "{size}: {color:?}");
        }
        // verde nos cantos, azul no meio
        assert_eq!(at(flag_x.start, flag_y.start), GREEN, "{size}");
        assert_eq!(at(flag_x.end - 1, flag_y.end - 1), GREEN, "{size}");
        let middle = |r: &std::ops::Range<u32>| (r.start + r.end - 1) / 2;
        let (cx, cy) = (middle(&flag_x), middle(&flag_y));
        assert!(at(cx, cy + 1) == BLUE, "{size}");
        // a borda cinza, acima e à esquerda, tem pelo menos um pixel em cada linha e coluna
        for x in edge(7)..edge(15) {
            assert_eq!(at(x, flag_y.start - 1), FACE, "{size}: borda de cima, {x}");
        }
        for y in edge(9)..edge(15) {
            assert_eq!(
                at(flag_x.start - 1, y),
                FACE,
                "{size}: borda da esquerda, {y}"
            );
        }
        // a moldura do botão continua inteira
        for i in (size / 16).max(1)..size - 1 {
            assert_eq!(at(size - 1, i), DARK, "{size}");
            assert_eq!(at(i, size - 1), DARK, "{size}");
        }
    }
}
