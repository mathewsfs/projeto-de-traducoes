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

# E2: nos comandos de terminal, a cópia já traduzida vem primeiro; sem nenhuma, a do Heroic (other_dirs)
with tempfile.TemporaryDirectory() as root:
    steam, heroic, data = (os.path.join(root, n) for n in ('Steam', 'Heroic', 'dados'))
    os.makedirs(os.path.join(steam, 'steamapps'))
    open(os.path.join(steam, 'steamapps', 'libraryfolders.vdf'), 'w', encoding='utf-8').write(
        VDF % (steam.replace('\\', '\\\\'), steam.replace('\\', '\\\\')))
    in_steam = os.path.join(steam, 'steamapps', 'common', 'Jogo')
    g = nucleo.Game(key='t', title='T', files=(nucleo.GameFile('a.dat', 'a.dat', nucleo.sha(b'ORIG')),),
                    process='t.exe', build=lambda o: ({'a.dat': b'PTBR'}, 'ok'), repair='', steam_dir='Jogo',
                    other_dirs=(heroic,))
    for folder in (in_steam, heroic):
        os.makedirs(folder)
        open(os.path.join(folder, 'a.dat'), 'wb').write(b'ORIG')
    assert deteccao.find(g, [steam]) == in_steam, 'a janela continua com a Steam primeiro'
    assert deteccao.find_for_terminal(g, [steam], data) == heroic
    nucleo.install(g, in_steam, data, running=lambda p: False)
    assert deteccao.find_for_terminal(g, [steam], data) == in_steam, 'a traduzida vem primeiro'
    assert deteccao.find_for_terminal(g, [steam], data, translated_first=False) == heroic, 'para abrir o jogo'

print('ok: deteccao.py lê as bibliotecas da Steam e só aceita pasta com os arquivos do jogo')
