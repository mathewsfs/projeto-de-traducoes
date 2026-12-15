"""Junta traducao/saida/lote_*.tsv (chaves uNNNNN = frases únicas) em traducao/ptbr.tsv (id do jogo -> texto).

Uso: python3 -I ferramentas/juntar.py
"""
import glob
import os

BASE = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
T = os.path.join(BASE, 'traducao')
# tabelas de glifos de teste da fonte: ficam no original
IGNORAR = {'u03370', 'u03375'}


def read_tsv(path):
    rows = []
    with open(path, encoding='utf-8') as fh:
        for line in fh:
            line = line.rstrip('\n').rstrip('\r')
            if '\t' in line:
                k, v = line.split('\t', 1)
                rows.append((k.strip(), v))
    return rows


def main():
    key_of_text = {}
    for path in sorted(glob.glob(os.path.join(T, 'lotes', 'lote_*.tsv'))):
        for k, en in read_tsv(path):
            key_of_text[en] = k
    pt_of_key = {}
    for path in sorted(glob.glob(os.path.join(T, 'saida', 'lote_*.tsv'))):
        for k, pt in read_tsv(path):
            if pt.strip() and k not in IGNORAR:
                pt_of_key[k] = pt.strip()
    total = translated = 0
    missing = []
    with open(os.path.join(T, 'ptbr.tsv'), 'w', encoding='utf-8') as out:
        for gid, en in read_tsv(os.path.join(T, 'ingles.tsv')):
            total += 1
            k = key_of_text.get(en.strip())
            pt = pt_of_key.get(k)
            if pt is None:
                missing.append(gid)
                continue
            out.write(f'{gid}\t{pt}\n')
            translated += 1
    print(f'{translated} de {total} ids com tradução; faltando {len(missing)}: {missing[:15]}')


if __name__ == '__main__':
    main()
