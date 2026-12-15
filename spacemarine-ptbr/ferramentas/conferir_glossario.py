"""Confere a terminologia do glossário em todas as traduções (depois de juntar).

Uso: python3 -I ferramentas/conferir_glossario.py [--lista]
"""
import os
import re
import sys

BASE = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
T = os.path.join(BASE, 'traducao')

# (regex no inglês, regex que deve aparecer no português)
RULES = [
    (r'\bCaptain\b', r'(?i)\bcapitão\b|\bcapitã'),
    (r'\bLieutenant\b', r'(?i)\btenente\b'),
    (r'\bSergeant\b', r'(?i)\bsargento\b'),
    (r'\bInquisitor\b', r'(?i)\binquisidor'),
    (r'\bEmperor\b', r'(?i)\bimperador'),
    (r'\bImperial Guard\b', r'(?i)\bguarda imperial\b'),
    (r'\bBolters?\b', r'\bBolters?\b'),
    (r'\bOrks?\b', r'\bOrks?\b'),
    (r'\bUltramarines?\b', r'\bUltramarines?\b'),
    (r'\bSpace Marines?\b', r'\bSpace Marines?\b'),
    (r'\bWarp\b', r'\bWarp\b'),
    (r'\bChainswords?\b', r'\bChainswords?\b'),
    (r'\bTitans?\b', r'\bTitans?\b'),
    (r'\bManufactorum\b', r'\bManufactorum\b'),
    (r'\bDaemons?\b', r'\b[Dd]aemons?\b'),
    (r'\bThunder Hammer\b', r'\bThunder Hammer\b'),
    (r'\bJump Pack\b', r'\bJump Pack\b'),
    (r'\bServo[- ][Ss]kull', r'(?i)\bservo[- ]skull'),
    (r'\bPower Source\b', r'(?i)\bfonte de energia\b'),
    (r'\bFury\b', r'(?i)\bfúria\b'),
    (r'\bMultiplayer\b', r'(?i)\bmultijogador\b'),
]
FORBIDDEN = [
    (r'(?i)\bfuzileiros? espa', 'Space Marine traduzido'),
    (r'(?i)\borcs?\b', 'Ork virou Orc'),
    (r'(?i)\bdemônios?\b', 'Daemon traduzido'),
    (r'(?i)\bdisforme\b|\bimaterium\b', 'Warp traduzido'),
    (r'(?i)\bespada[- ]serra\b|\bmotosserra', 'Chainsword traduzido'),
    (r'(?i)\btitãs?\b', 'Titan traduzido'),
]


def read(path):
    with open(path, encoding='utf-8') as fh:
        return dict(line.rstrip('\n').split('\t', 1) for line in fh if '\t' in line)


def main():
    en = read(os.path.join(T, 'ingles.tsv'))
    pt = read(os.path.join(T, 'ptbr.tsv'))
    show = '--lista' in sys.argv
    problems = 0
    for src, dst in RULES:
        bad = [i for i, e in en.items() if i in pt and re.search(src, e) and not e.startswith('[dev]')
               and not re.search(dst, pt[i])]
        hits = sum(1 for i, e in en.items() if i in pt and re.search(src, e))
        if bad:
            problems += len(bad)
            print(f'{src}: {len(bad)} de {hits} sem o termo esperado')
            if show:
                for i in bad[:12]:
                    print(f'   {i}: {en[i][:70]!r} -> {pt[i][:70]!r}')
    for rx, why in FORBIDDEN:
        bad = [i for i, p in pt.items() if re.search(rx, p)]
        if bad:
            problems += len(bad)
            print(f'PROIBIDO ({why}): {len(bad)}')
            if show:
                for i in bad[:12]:
                    print(f'   {i}: {en[i][:70]!r} -> {pt[i][:70]!r}')
    print('total de pontos a olhar:', problems)


if __name__ == '__main__':
    main()
