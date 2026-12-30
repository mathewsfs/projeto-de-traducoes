"""O que o README promete tem que ser verdade: python3 -I -B instalador/teste_promessas.py"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
sys.path.insert(0, ROOT)
from instalador import empacotar  # noqa: E402

NETWORK = re.compile(r'^\s*(?:import|from)\s+(socket|urllib|http|ssl|requests|ftplib|smtplib|webbrowser)\b', re.M)
shipped = glob.glob(os.path.join(ROOT, 'instalador', '**', '*.py'), recursive=True) + [
    os.path.join(ROOT, 'kotor1-ptbr', 'ferramentas', 'tlk.py'),
    os.path.join(ROOT, 'spacemarine-ptbr', 'ferramentas', 'fonte.py'),
    os.path.join(ROOT, 'spacemarine-ptbr', 'ferramentas', 'smfont.py')]
for path in shipped:
    found = NETWORK.search(open(path, encoding='utf-8').read())
    assert not found, f'{path} importa {found.group(1)}: o README promete que o programa não acessa a internet'

readme = open(os.path.join(ROOT, 'README.md'), encoding='utf-8').read()
base = 'https://github.com/mathewsfs/projeto-de-traducoes/releases/latest/download/'
for asset in (empacotar.ASSET_WINDOWS, empacotar.ASSET_LINUX):
    assert base + asset in readme, f'o README não aponta para {asset}'
assert '## Instalar sem terminal' in readme and '### É seguro?' in readme
assert 'Executar assim mesmo' in readme, 'o aviso do Windows precisa estar explicado'
for doc in ('README.md', 'kotor1-ptbr/README.md', 'spacemarine-ptbr/README.md', 'instalador/notas-da-versao.md'):
    text = open(os.path.join(ROOT, *doc.split('/')), encoding='utf-8').read()
    assert '/var/mnt' not in text and '/var/home' not in text, f'{doc} tem caminho pessoal'
print('ok: sem módulo de rede no que é empacotado; README aponta para os arquivos certos')
