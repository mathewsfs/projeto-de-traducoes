//! O ícone do programa, desenhado aqui: um botão cinza com o balão de fala azul e a bandeira do Brasil no canto.
//! Nada de arte dos jogos.

const FACE: [u8; 4] = [212, 208, 200, 255];
const NAVY: [u8; 4] = [10, 36, 106, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const DARK: [u8; 4] = [65, 65, 65, 255];
const GREEN: [u8; 4] = [0, 151, 57, 255];
const YELLOW: [u8; 4] = [254, 221, 0, 255];
const BLUE: [u8; 4] = [1, 33, 105, 255];

/// Em 16 px a bandeira tem 7 x 5 pixels, e a conta vira uma cruz: desenhada à mão.
const SMALLEST: [&[u8; 7]; 5] = [b"GGYYYGG", b"GYBBBYG", b"YYBBBYY", b"GYBBBYG", b"GGYYYGG"];

/// Pixels RGBA de um ícone quadrado, de cima para baixo.
pub fn rgba(size: u32) -> Vec<u8> {
    let unit = (size / 16).max(1);
    // o desenho é uma grade de 16; a bandeira ocupa as colunas 8 a 14 e as linhas 10 a 14
    let edge = |grid: u32| (grid * size).div_ceil(16);
    let (left, right, top, bottom) = (edge(8), edge(15), edge(10), edge(15));
    let flag = Flag {
        width: (right - left) as f32,
        height: (bottom - top) as f32,
    };
    let color = |x: u32, y: u32| -> [u8; 4] {
        let (gx, gy) = (x * 16 / size, y * 16 / size);
        if x < unit || y < unit {
            WHITE
        } else if x >= size - unit || y >= size - unit {
            DARK
        } else if (left..right).contains(&x) && (top..bottom).contains(&y) {
            flag.color((x - left) as f32 + 0.5, (y - top) as f32 + 0.5)
        } else if gx >= 7 && gy >= 9 {
            FACE // a borda que separa a bandeira do balão
        } else if (3..13).contains(&gx) && (3..10).contains(&gy)
            || (4..7).contains(&gx) && (10..13).contains(&gy) && gx < 17 - gy
        {
            // duas linhas de "texto" dentro do balão
            if (5..11).contains(&gx) && (gy == 5 || gy == 7) {
                WHITE
            } else {
                NAVY
            }
        } else {
            FACE
        }
    };
    (0..size * size)
        .flat_map(|i| color(i % size, i / size))
        .collect()
}

struct Flag {
    width: f32,
    height: f32,
}

impl Flag {
    /// A cor no ponto, medido em pixels a partir do canto da bandeira.
    fn color(&self, x: f32, y: f32) -> [u8; 4] {
        if (self.width, self.height) == (7.0, 5.0) {
            return match SMALLEST[y as usize][x as usize] {
                b'B' => BLUE,
                b'Y' => YELLOW,
                _ => GREEN,
            };
        }
        let (dx, dy) = (x - self.width / 2.0, y - self.height / 2.0);
        let radius = self.height * 0.25;
        if dx * dx + dy * dy <= radius * radius {
            // a faixa branca só onde há pixels para ela, descendo para a direita
            let band =
                self.height >= 15.0 && (dy - dx * 0.25 + radius * 0.1).abs() <= radius * 0.13;
            return if band { WHITE } else { BLUE };
        }
        // pequeno, o losango encosta nas bordas para não sumir; maior, sobra a margem verde
        let reach = if self.width < 12.0 { 0.5 } else { 0.43 };
        if (dx / self.width).abs() + (dy / self.height).abs() <= reach {
            YELLOW
        } else {
            GREEN
        }
    }
}
