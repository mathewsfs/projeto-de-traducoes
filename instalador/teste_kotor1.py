"""Autoteste do jogos/kotor1.py: python3 -I -B instalador/teste_kotor1.py"""
import json
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import nucleo  # noqa: E402
from instalador.jogos import kotor1  # noqa: E402
import tlk  # noqa: E402


def row(text, res=b''):
    return {'flags': 7 if text else 0, 'res': res.ljust(16, b'\0'), 'vol': 0, 'pit': 0, 'len': 0.0,
            'text': text, 'empty_off': 0}


rows = [row('  Hello there.\n'), row(''), row('Bye', b'som01')]
orig = tlk.build(0, rows)
with tempfile.TemporaryDirectory() as d:
    tsv = os.path.join(d, 'ptbr.tsv')
    open(tsv, 'w', encoding='utf-8').write('0\tOlá, você.\\n\n2\tTchau\n')
    built, msg = kotor1.build({'dialog.tlk': orig}, translation=tsv)
lang, out = tlk.read(built['dialog.tlk'])
assert [r['text'] for r in out] == ['  Olá, você.\n', '', 'Tchau'], 'pontas em branco e quebra de linha preservadas'
assert out[2]['res'] == rows[2]['res'] and lang == 0, 'metadado de som não pode mudar'
assert '2 textos' in msg

expected = kotor1.text_sha(orig)
other = tlk.build(0, [row('  Hello there.\n', b'outro'), row(''), row('Bye', b'som01')])
assert other != orig and kotor1.accepts('dialog.tlk', other, expected), 'mesmo texto, bytes diferentes: aceita'
assert not kotor1.accepts('dialog.tlk', built['dialog.tlk'], expected), 'a própria tradução não é original'
assert not kotor1.accepts('dialog.tlk', tlk.build(1, rows), expected), 'outro idioma não é aceito'
assert not kotor1.accepts('dialog.tlk', b'lixo', expected), 'arquivo ilegível não é aceito'
assert kotor1.GAME.accepts is kotor1.accepts and kotor1.GAME.build is kotor1.build

real = os.path.expanduser('~/.local/share/kotor1-ptbr/original/dialog.tlk')
if os.path.exists(real):  # só monta na memória; nada é gravado no jogo
    data = nucleo.read(real)
    assert nucleo.sha(data) == kotor1.GAME.files[0].sha and kotor1.text_sha(data) == kotor1.TEXT_SHA
    built, _ = kotor1.build({'dialog.tlk': data})
    assert not kotor1.accepts('dialog.tlk', built['dialog.tlk'])
    saved = json.load(open(os.path.expanduser('~/.local/share/kotor1-ptbr/instalado.json')))
    assert nucleo.sha(built['dialog.tlk']) == saved['dialog.tlk'], 'a montagem mudou em relação ao que está instalado'
    print('ok (arquivo real): mesmo dialog.tlk de hoje, byte a byte')
else:
    print('pulado: sem o dialog.tlk real nesta máquina')
print('ok: kotor1.py monta, preserva som e pontas, e só aceita original com o mesmo texto')
