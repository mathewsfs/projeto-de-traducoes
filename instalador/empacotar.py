"""Monta o programa de um arquivo só com o PyInstaller, igual aqui e na esteira: python instalador/empacotar.py"""
import os
import platform
import sys
import tarfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import ROOT, __version__  # noqa: E402

NAME = 'traducoes-ptbr'
ASSET_WINDOWS = f'{NAME}-windows.exe'
ASSET_LINUX = f'{NAME}-linux.tar.gz'
GAMES = ('kotor1-ptbr', 'spacemarine-ptbr')
# o PyInstaller traria estes junto da biblioteca padrão; de fora, o programa nem tem como acessar a internet
NETWORK_MODULES = ('_socket', '_ssl', 'ftplib', 'http', 'smtplib', 'socket', 'ssl', 'urllib.request', 'webbrowser')


def version_info(version):
    """Arquivo de versão do .exe: programa sem identificação levanta mais alarme de antivírus."""
    numbers = tuple(int(n) for n in version.split('.')) + (0,)
    strings = {'CompanyName': 'mathewsfs/projeto-de-traducoes',
               'FileDescription': 'Instalador das traduções pt-BR (projeto de fã)',
               'FileVersion': version, 'InternalName': NAME, 'OriginalFilename': ASSET_WINDOWS,
               'ProductName': 'Traduções pt-BR', 'ProductVersion': version}
    table = ', '.join(f'StringStruct({k!r}, {v!r})' for k, v in strings.items())
    return (f'VSVersionInfo(ffi=FixedFileInfo(filevers={numbers}, prodvers={numbers}), kids=['
            f"StringFileInfo([StringTable('041604b0', [{table}])]), "
            "VarFileInfo([VarStruct('Translation', [0x0416, 1200])])])\n")


def pyinstaller_args(system, version_file=None):
    args = [os.path.join(ROOT, 'instalador', '__main__.py'), '--name', NAME, '--onefile', '--windowed', '--noupx',
            '--clean', '--noconfirm', '--paths', ROOT]
    for game in GAMES:
        args += ['--paths', os.path.join(ROOT, game, 'ferramentas'),
                 # só o ptbr.tsv, pelo nome: a pasta traducao/ também guarda o texto original
                 '--add-data', f'{os.path.join(ROOT, game, "traducao", "ptbr.tsv")}{os.pathsep}{game}/traducao']
    for module in ('tlk', 'fonte', 'smfont'):
        args += ['--hidden-import', module]
    for module in NETWORK_MODULES:
        args += ['--exclude-module', module]
    if system == 'Windows':
        args += ['--version-file', version_file]
    return args


def main():
    from PyInstaller.__main__ import run
    system, dist, build = platform.system(), os.path.join(ROOT, 'dist'), os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    version_file = os.path.join(build, 'versao.txt')
    with open(version_file, 'w', encoding='utf-8') as fh:
        fh.write(version_info(__version__))
    run(pyinstaller_args(system, version_file) + ['--distpath', dist, '--workpath', build, '--specpath', build])
    if system == 'Windows':
        asset = os.path.join(dist, ASSET_WINDOWS)
        os.replace(os.path.join(dist, NAME + '.exe'), asset)
    else:  # o .tar.gz guarda a permissão de execução, que o navegador tira de arquivo solto
        asset = os.path.join(dist, ASSET_LINUX)

        def executable(info):
            info.mode, info.uid, info.gid, info.uname, info.gname = 0o755, 0, 0, '', ''
            return info
        with tarfile.open(asset, 'w:gz') as tar:
            tar.add(os.path.join(dist, NAME), arcname=NAME, filter=executable)
    return asset


if __name__ == '__main__':
    print(main())
