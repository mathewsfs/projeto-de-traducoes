"""Autoteste do empacotar.py: python3 -I -B instalador/teste_empacotar.py"""
import os
import re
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
# F2: tudo que vai para o .exe é travado por versão e hash, inclusive as dependências indiretas
folder = os.path.dirname(os.path.realpath(__file__))
text = open(os.path.join(folder, 'requirements.txt'), encoding='utf-8').read().replace('\\\n', ' ')
pins = [line for line in text.splitlines() if line and not line.startswith('#')]
assert all('==' in line and '--hash=sha256:' in line for line in pins), pins
assert {line.split('==')[0] for line in pins} == {'altgraph', 'packaging', 'pefile', 'pillow', 'pyinstaller',
                                                  'pyinstaller-hooks-contrib', 'pywin32-ctypes', 'setuptools'}
workflow = open(os.path.join(folder, '..', '.github', 'workflows', 'instalador.yml'), encoding='utf-8').read()
assert '--require-hashes' in workflow
# valor sem aspas com ": " torna o YAML inválido, e o GitHub recusa a esteira inteira sem rodar nada
broken = [line.strip() for line in workflow.splitlines()
          if re.match(r'\s*(- )?(run|name|if|shell): [^\'"|>\s].*(: |:$)', line)]
assert not broken, broken
print('ok: empacotar.py monta os argumentos certos e nunca leva o texto original')
