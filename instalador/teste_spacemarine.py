"""Autoteste do jogos/spacemarine.py: python3 -I -B instalador/teste_spacemarine.py"""
import os
import struct
import sys
import tempfile
import zlib

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import deteccao, nucleo  # noqa: E402
from instalador.jogos import spacemarine  # noqa: E402


def pack(text):
    raw = text.encode('utf-16-le')
    return struct.pack('<I', len(raw)) + zlib.compress(raw)


def unpack(data):
    return zlib.decompress(data[4:]).decode('utf-16-le')


with tempfile.TemporaryDirectory() as d:
    tsv = os.path.join(d, 'ptbr.tsv')
    open(tsv, 'w', encoding='utf-8').write('k1\tOlá, irmão\n')
    built, n = spacemarine.build_ucs(pack('\ufeffk1\t  Hello \r\nk2\tBye\r\nsolta'), translation=tsv)
assert n == 1 and unpack(built) == '\ufeffk1\t  Olá, irmąo \r\nk2\tBye\r\nsolta', 'ã vira ą; resto intacto'
assert struct.unpack('<I', built[:4])[0] == len(zlib.decompress(built[4:]))
assert spacemarine.GAME.accepts is None, 'Space Marine só aceita o hash conhecido'

backup = os.path.expanduser('~/.local/share/spacemarine-ptbr/original')
game_dir = os.environ.get('SPACEMARINE_DIR') or deteccao.find(spacemarine.GAME)
if os.path.isdir(backup) and game_dir and nucleo.status(spacemarine.GAME, game_dir).code == 'traduzido':
    originals = {f.name: nucleo.read(os.path.join(backup, f.name)) for f in spacemarine.GAME.files}
    built, _ = spacemarine.build(originals)  # só na memória
    for f, skip in zip(spacemarine.GAME.files, (4, 4100)):
        installed = nucleo.read(nucleo.find_file(game_dir, f.rel))
        assert built[f.name][:skip] == installed[:skip], f'cabeçalho de {f.name} mudou'
        assert zlib.decompress(built[f.name][skip:]) == zlib.decompress(installed[skip:]), \
            f'{f.name}: conteúdo diferente do que está instalado'
    print('ok (arquivos reais): mesmo conteúdo descompactado do que está instalado')
else:
    print('pulado: sem os arquivos reais do Space Marine traduzidos nesta máquina')
print('ok: spacemarine.py monta o ucs.pc, troca til por ą/ę e mantém o que não foi traduzido')
