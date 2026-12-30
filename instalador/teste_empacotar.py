"""Autoteste do empacotar.py: python3 -I -B instalador/teste_empacotar.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.realpath(__file__))))
from instalador import empacotar  # noqa: E402

info = empacotar.version_info('1.2.3')
assert 'filevers=(1, 2, 3, 0)' in info and 'Traduções pt-BR' in info and 'projeto de fã' in info

for system in ('Windows', 'Linux'):
    args = empacotar.pyinstaller_args(system, version_file='v.txt')
    assert args[0].endswith('__main__.py') and '--onefile' in args and '--windowed' in args
    assert '--noupx' in args, 'UPX aumenta alarme falso de antivírus'
    data = [args[i + 1] for i, a in enumerate(args) if a == '--add-data']
    assert len(data) == 2 and all('ptbr.tsv' in d for d in data), 'os dois ptbr.tsv vão dentro'
    assert not [a for a in args if 'ingles' in a or 'lotes' in a], 'texto original nunca é empacotado'
    excluded = {args[i + 1] for i, a in enumerate(args) if a == '--exclude-module'}
    assert {'socket', '_socket', 'ssl', 'http', 'urllib.request'} <= excluded, 'o pacote não leva rede'
    assert ('--version-file' in args) == (system == 'Windows')
assert empacotar.ASSET_WINDOWS.endswith('.exe') and empacotar.ASSET_LINUX.endswith('.tar.gz')
print('ok: empacotar.py monta os argumentos certos e nunca leva o texto original')
