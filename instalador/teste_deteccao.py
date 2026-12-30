"""Autoteste do deteccao.py: python3 -I -B instalador/teste_deteccao.py"""
import dataclasses
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import deteccao, nucleo  # noqa: E402

VDF = '"libraryfolders"\n{\n\t"0"\n\t{\n\t\t"path"\t\t"%s"\n\t}\n\t"1"\n\t{\n\t\t"path"\t\t"%s"\n\t}\n}\n'


def touch(*parts):
    os.makedirs(os.path.dirname(os.path.join(*parts)), exist_ok=True)
    open(os.path.join(*parts), 'wb').close()


assert deteccao.parse_vdf('\t"path"\t\t"D:\\\\SteamLibrary"\n') == ['D:\\SteamLibrary']  # Windows, barras escapadas

with tempfile.TemporaryDirectory(prefix='steam çã ') as root:
    steam, lib = os.path.join(root, 'Steam'), os.path.join(root, 'Outro Disco', 'SteamLibrary')
    os.makedirs(os.path.join(steam, 'steamapps'))
    open(os.path.join(steam, 'steamapps', 'libraryfolders.vdf'), 'w', encoding='utf-8').write(
        VDF % (steam.replace('\\', '\\\\'), lib.replace('\\', '\\\\')))
    missing_root = os.path.join(root, 'não existe')
    assert deteccao.steam_libraries([steam, missing_root, steam]) == [steam, lib]

    g = nucleo.Game(key='t', title='T', files=(nucleo.GameFile('a.dat', 'dados/a.dat', '0' * 64),),
                    process='t.exe', build=None, repair='', steam_dir='Jogo T', markers=('t.exe',))
    assert deteccao.find(g, [steam]) is None
    d = os.path.join(lib, 'steamapps', 'common', 'Jogo T')
    touch(d, 'dados', 'a.dat')
    assert deteccao.find(g, [steam]) is None  # falta o marcador t.exe
    touch(d, 't.exe')
    assert deteccao.find(g, [steam]) == d

    other = os.path.join(root, 'GOG Games', 'Jogo T')
    touch(other, 'dados', 'a.dat')
    touch(other, 't.exe')
    g2 = dataclasses.replace(g, steam_dir='', other_dirs=(os.path.join(root, 'nada'), other))
    assert deteccao.find(g2, []) == other

print('ok: deteccao.py lê as bibliotecas da Steam e só aceita pasta com os arquivos do jogo')
