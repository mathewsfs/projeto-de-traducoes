"""Autoteste do resolucao.py: python3 -I -B ferramentas/teste_resolucao.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import resolucao  # noqa: E402

# executável de mentira com os bytes originais nos pontos certos e lixo ao redor
fake = bytearray(b'\xcc' * (resolucao.offset(0x5F4000)))
for va, old, _, _ in resolucao.PATCHES:
    fake[resolucao.offset(va):resolucao.offset(va) + len(old)] = old
fake = bytes(fake)

assert resolucao.state(fake) == 'original'
patched = resolucao.apply(fake)
assert resolucao.state(patched) == 'patched' and patched != fake and len(patched) == len(fake)
assert sum(a != b for a, b in zip(fake, patched)) <= sum(len(o) for _, o, _, _ in resolucao.PATCHES)
assert resolucao.apply(patched, revert=True) == fake, 'reverter não devolve o original byte a byte'
for bad in (patched, fake[:-1] + b'\x00', b'\x00' * len(fake)):  # já aplicado / lixo
    try:
        resolucao.apply(bad)
    except ValueError:
        continue
    if bad is patched or resolucao.state(bad) != 'original':
        raise AssertionError('deveria recusar executável fora do estado original')

# executável com uma versão anterior do patch (só os três primeiros pontos): aplicar completa, reverter desfaz tudo
older = bytearray(fake)
for va, old, new, _ in resolucao.PATCHES[:3]:
    older[resolucao.offset(va):resolucao.offset(va) + len(old)] = new
older = bytes(older)
assert len(resolucao.PATCHES) == 4 and resolucao.state(older) == 'parcial'
assert resolucao.apply(older) == patched and resolucao.apply(older, revert=True) == fake

# se o jogo estiver instalado, os bytes esperados têm que estar lá
exe = os.path.expanduser('~/Games/Heroic/Star Wars Knights of the Old Republic/swkotor.exe')
if os.path.exists(exe):
    real = resolucao.state(open(exe, 'rb').read())
    assert real in ('original', 'patched', 'parcial'), f'swkotor.exe do jogo não bate com o esperado: {real}'
    print(f'ok: patch confere no swkotor.exe do jogo ({real})')
else:
    print('ok: autoteste do patch (jogo não encontrado)')
