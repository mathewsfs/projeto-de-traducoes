"""Instalador com janela das traduções pt-BR (Windows e Linux)."""
import os
import sys

__version__ = '1.0.0'
# empacotado pelo PyInstaller, os arquivos ficam em sys._MEIPASS com os mesmos caminhos do projeto
ROOT = getattr(sys, '_MEIPASS', None) or os.path.dirname(os.path.dirname(os.path.realpath(__file__)))

for _game in ('kotor1-ptbr', 'spacemarine-ptbr'):
    sys.path.insert(0, os.path.join(ROOT, _game, 'ferramentas'))
