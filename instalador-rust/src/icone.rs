//! O ícone do programa, desenhado aqui: um botão cinza com o balão de fala azul. Nada de arte dos jogos.

/// Pixels RGBA de um ícone quadrado, de cima para baixo.
pub fn rgba(size: u32) -> Vec<u8> {
    let unit = (size / 16).max(1);
    let color = |x: u32, y: u32| -> [u8; 4] {
        let (gx, gy) = (x / unit, y / unit);
        if x < unit || y < unit {
            [255, 255, 255, 255]
        } else if x >= size - unit || y >= size - unit {
            [65, 65, 65, 255]
        } else if (3..13).contains(&gx) && (3..10).contains(&gy)
            || (4..7).contains(&gx) && (10..13).contains(&gy) && gx < 17 - gy
        {
            // duas linhas de "texto" dentro do balão
            if (5..11).contains(&gx) && (gy == 5 || gy == 7) {
                [255, 255, 255, 255]
            } else {
                [10, 36, 106, 255]
            }
        } else {
            [212, 208, 200, 255]
        }
    };
    (0..size * size)
        .flat_map(|i| color(i % size, i / size))
        .collect()
}
