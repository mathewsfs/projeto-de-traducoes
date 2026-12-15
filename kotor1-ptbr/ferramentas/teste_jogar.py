"""Autoteste do jogar.py: python3 -I -B ferramentas/teste_jogar.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import jogar  # noqa: E402

ini = b'[Graphics Options]\r\nV-Sync=0\r\nHeight=960\r\nWidth=1280\r\nFullScreen=0\r\n\r\n[Game Options]\r\nX=1\r\n'
new = jogar.set_ini(ini, {'Width': 2560, 'Height': 1440, 'FullScreen': 1, 'V-Sync': 1})
assert new == (b'[Graphics Options]\r\nV-Sync=1\r\nHeight=1440\r\nWidth=2560\r\nFullScreen=1\r\n\r\n'
               b'[Game Options]\r\nX=1\r\n'), new
try:
    jogar.set_ini(ini, {'Largura': 1})
except ValueError:
    pass
else:
    raise AssertionError('deveria recusar chave que não existe no ini')

mons = 'Monitors: 2\n 0: +*HDMI-A-1 2560/601x1080/254+1920+0  HDMI-A-1\n 1: +DP-3 1920/477x1080/268+0+0  DP-3\n'
assert jogar.monitor(mons, 'DP-3') == (1, 'DP-3', 1920, 1080)
assert jogar.monitor(mons, 'DP-9') == (0, 'HDMI-A-1', 2560, 1080), 'monitor ausente: usa o primeiro (principal)'
assert jogar.monitor('Monitors: 0\n', 'DP-3') is None

assert jogar.internal_size(1920, 1080, 1440) == (2560, 1440)
assert jogar.internal_size(1920, 1080, 720) == (1920, 1080), 'nunca abaixo do monitor, como o gs4k'
assert jogar.internal_size(2560, 1080, 1440) == (3414, 1440), 'largura sempre par'
print('ok: contas do jogar (ini, monitor, resolução interna)')
