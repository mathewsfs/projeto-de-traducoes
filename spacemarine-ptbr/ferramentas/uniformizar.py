"""Uniformiza termos que saíram diferentes entre os lotes (aplica em traducao/saida/*.tsv).

Cada regra: (regex no inglês, texto antigo no português, texto novo). Só mexe em linhas cujo
inglês casa com a regex. Uso: python3 -I ferramentas/uniformizar.py
"""
import glob
import os
import re

BASE = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
T = os.path.join(BASE, 'traducao')

RULES = [
    (r'Loyalist', 'os Leais', 'os Legalistas'),
    (r'Loyalist', 'Os Leais', 'Os Legalistas'),
    (r'Loyalist', 'Leais', 'Legalistas'),
    (r'Loyalist', 'o Leal', 'o Legalista'),
    (r'Loyalist', 'O Leal', 'O Legalista'),
    (r'Dying of the Light', 'O Apagar da Luz', 'A Luz que se Apaga'),
    (r'Dying of the Light', 'A Luz Agonizante', 'A Luz que se Apaga'),
    (r'Dying of the Light', 'A Morte da Luz', 'A Luz que se Apaga'),
    (r'^(\d+ - |Part I - |I - |)Planetfall$', 'Desembarque Planetário', 'Desembarque'),
    (r'^Squadmate$', 'Companheiro de Esquadrão', 'Aliado'),
    (r'Spire of Madness', 'Spire da Loucura', 'Torre da Loucura'),
    (r'Spire of Madness', 'SPIRE DA LOUCURA', 'TORRE DA LOUCURA'),
    (r'(?<!Orbital )\b[Ss]pire\b', 'Aproximação do Spire', 'Aproximação da Torre'),
    (r'(?<!Orbital )\b[Ss]pire\b', 'Rumo ao Spire', 'Rumo à Torre'),
    (r'(?<!Orbital )\b[Ss]pire\b', 'A Spire', 'A torre'),
    (r'(?<!Orbital )\b[Ss]pire\b', 'a Spire', 'a torre'),
    (r'Warp [Dd]evice', 'dispositivo Warp', 'dispositivo de Warp'),
    (r'Warp [Dd]evice', 'dispositivo do Warp', 'dispositivo de Warp'),
    (r'Warp [Dd]evice', 'Dispositivo Warp', 'Dispositivo de Warp'),
    (r'Warp [Dd]evice', 'Dispositivo do Warp', 'Dispositivo de Warp'),
    (r'\bRifle\b', 'Rifle que', 'Fuzil que'),
    (r'\bRifle\b', 'Mestre de Rifles', 'Mestre de Fuzis'),
    (r'Warp Gate', 'o Warp Gate', 'o Portal do Warp'),
    (r'Warp Gate', 'O Warp Gate', 'O Portal do Warp'),
    (r'[Dd]ropship', 'nave de desembarque', 'nave de pouso'),
    (r'[Dd]ropship', 'Dropship Ork', 'Nave de pouso Ork'),
    (r'Hab Center', 'no Hab Center', 'no Centro Habitacional'),
]


def main():
    en_by_key = {}
    for path in glob.glob(os.path.join(T, 'lotes', 'lote_*.tsv')):
        for line in open(path, encoding='utf-8'):
            if '\t' in line:
                k, v = line.rstrip('\n').split('\t', 1)
                en_by_key[k] = v
    changed = 0
    for path in sorted(glob.glob(os.path.join(T, 'saida', 'lote_*.tsv'))):
        lines = open(path, encoding='utf-8').read().split('\n')
        for n, line in enumerate(lines):
            if '\t' not in line:
                continue
            k, pt = line.split('\t', 1)
            en = en_by_key.get(k.strip(), '')
            new = pt
            for rx, old, rep in RULES:
                if re.search(rx, en) and old in new and (rep not in new or rep in old):
                    new = new.replace(old, rep)
            if new != pt:
                print(f'{k}: {pt!r} -> {new!r}')
                lines[n] = f'{k}\t{new}'
                changed += 1
        open(path, 'w', encoding='utf-8').write('\n'.join(lines))
    print('linhas alteradas:', changed)


if __name__ == '__main__':
    main()
