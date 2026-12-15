"""Autoteste do hud.py: python3 -I -B ferramentas/teste_hud.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import hud  # noqa: E402

# o nome segue a mesma escolha por largura do swkotor.exe (0x597454)
assert [hud.name_for(w) for w in (800, 1024, 1280, 1600, 1920, 2560, 1422)] == [
    'mipc28x6', 'mipc210x7', 'mipc212x9', 'mipc216x12', 'mipc216x12', 'mipc28x6', 'mipc28x6']

# place(esquerda, topo, largura, altura, base, novo): cada controle segue o canto (ou o centro) em que já estava
base, new = (1600, 1200), (1920, 1080)
assert hud.place(6, 8, 118, 118, base, new) == (6, 8, 118, 118), 'canto de cima à esquerda não se mexe'
assert hud.place(1564, 4, 32, 32, base, new) == (1884, 4, 32, 32), 'canto de cima à direita acompanha a largura'
assert hud.place(6, 1136, 57, 57, base, new) == (6, 1016, 57, 57), 'canto de baixo à esquerda acompanha a altura'
assert hud.place(1415, 1137, 37, 60, base, new) == (1735, 1017, 37, 60), 'canto de baixo à direita acompanha os dois'
assert hud.place(735, 1163, 125, 35, base, new) == (895, 1043, 125, 35), 'o que está no meio continua no meio'
assert hud.place(3, 129, 1594, 933, base, new) == (3, 129, 1914, 813), 'moldura de tela inteira estica'
assert hud.place(1415, 1137, 37, 60, base, (2560, 1440)) == (2375, 1377, 37, 60)
assert hud.place(1415, 1137, 37, 60, base, base) == (1415, 1137, 37, 60), 'mesma resolução não muda nada'

# com o jogo instalado: o HUD de 1600x1200 de verdade, refeito para 1920x1080, tem que caber inteiro na tela
game = os.path.expanduser('~/Games/Heroic/Star Wars Knights of the Old Republic')
if os.path.exists(os.path.join(game, 'chitin.key')):
    original = hud.resource(game, hud.BASE)
    before = dict(hud.extents(original))
    assert before[''] == (0, 0, 1600, 1200) and before['BTN_OPT'] == (1564, 4, 32, 32), before['']
    built = hud.relayout(original, 1920, 1080)
    after = dict(hud.extents(built))
    assert len(built) == len(original) and set(after) == set(before)
    assert after[''] == (0, 0, 1920, 1080)
    assert after['BTN_OPT'] == (1884, 4, 32, 32) and after['BTN_CHAR1'] == (6, 1016, 57, 57)
    for tag, (left, top, width, height) in after.items():
        assert left + width <= 1920 and top + height <= 1080, f'{tag} ficou fora da tela: {after[tag]}'
        assert left >= min(before[tag][0], 0) and top >= min(before[tag][1], 0), f'{tag} saiu da tela: {after[tag]}'
    assert hud.relayout(original, 1600, 1200) == original
    print(f'ok: HUD do jogo refeito para 1920x1080 ({len(after) - 1} controles dentro da tela)')
else:
    print('ok: autoteste do HUD (jogo não encontrado)')
