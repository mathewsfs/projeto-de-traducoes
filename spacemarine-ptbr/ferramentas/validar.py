"""Confere a tradução de um lote (ou de todos).

Uso:
  python3 -I ferramentas/validar.py 03        # confere lote 03 (junta saida/lote_03*.tsv)
  python3 -I ferramentas/validar.py todos     # confere os 10 lotes
Erros (ERRO) precisam ser corrigidos; avisos (aviso) são para olhar.
"""
import glob
import json
import os
import re
import sys

BASE = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
TAG = re.compile(r'%[A-Za-z0-9_]+%')
CHARS = set(json.load(open(os.path.join(BASE, 'ferramentas', 'caracteres_fonte.json'), encoding='utf-8')))
CHARS |= {' '}
# tabelas de glifos de teste da fonte (u03375 tem quebras de linha reais): ficam no original
IGNORAR = {'u03370', 'u03375'}


def read_tsv(path):
    out = []
    with open(path, encoding='utf-8') as fh:
        for n, line in enumerate(fh, 1):
            line = line.rstrip('\n').rstrip('\r')
            if not line.strip():
                continue
            if '\t' not in line:
                out.append((None, line, f'{os.path.basename(path)}:{n}'))
                continue
            k, v = line.split('\t', 1)
            out.append((k.strip(), v, f'{os.path.basename(path)}:{n}'))
    return out


def load_output(num):
    parts = sorted(glob.glob(os.path.join(BASE, 'traducao', 'saida', f'lote_{num}*.tsv')))
    rows = []
    for p in parts:
        rows += read_tsv(p)
    return parts, rows


def check(num):
    src = read_tsv(os.path.join(BASE, 'traducao', 'lotes', f'lote_{num}.tsv'))
    src = [r for r in src if r[0] is not None and r[0] not in IGNORAR]
    parts, out = load_output(num)
    errors, warns = [], []
    if not parts:
        return [f'lote {num}: nenhum arquivo de saída'], [], {}
    trans = {}
    for k, v, where in out:
        if k in IGNORAR:
            continue
        if k is None:
            errors.append(f'{where}: linha sem TAB: {v[:60]!r}')
            continue
        if k in trans:
            errors.append(f'{where}: chave repetida {k}')
        if '\t' in v:
            errors.append(f'{where}: TAB dentro da tradução ({k})')
        trans[k] = v
    src_keys = [k for k, _, _ in src]
    missing = [k for k in src_keys if k not in trans]
    extra = [k for k in trans if k not in set(src_keys)]
    if missing:
        errors.append(f'faltando {len(missing)} chaves: {missing[:10]}')
    if extra:
        errors.append(f'chaves que não existem no lote: {extra[:10]}')
    for k, en, _ in src:
        pt = trans.get(k)
        if pt is None:
            continue
        if not pt.strip():
            errors.append(f'{k}: tradução vazia')
            continue
        if sorted(TAG.findall(en)) != sorted(TAG.findall(pt)):
            errors.append(f'{k}: marcadores %..% diferentes: {TAG.findall(en)} -> {TAG.findall(pt)}')
        if en.count('\\n') != pt.count('\\n'):
            errors.append(f'{k}: quantidade de \\n diferente ({en.count(chr(92) + "n")} -> {pt.count(chr(92) + "n")})')
        for a, b in ('<>', '[]'):
            if en.count(a) != pt.count(a) or en.count(b) != pt.count(b):
                errors.append(f'{k}: quantidade de {a}{b} diferente')
        bad = sorted({c for c in pt if c not in CHARS})
        if bad:
            errors.append(f'{k}: caracteres que a fonte não tem: {bad}')
        letters_en = [c for c in en if c.isalpha()]
        if len(letters_en) > 3 and all(c.isupper() for c in letters_en):
            low = [c for c in TAG.sub('', pt) if c.isalpha() and c.islower()]
            if low:
                warns.append(f'{k}: original em MAIÚSCULAS, tradução tem minúsculas: {pt[:50]!r}')
        if len(en) <= 25 and len(pt) > max(len(en) * 1.6, len(en) + 8):
            warns.append(f'{k}: rótulo curto ficou longo ({len(en)} -> {len(pt)}): {en!r} -> {pt!r}')
        if pt == en and len(en.split()) >= 3 and not en.startswith('[dev]'):
            warns.append(f'{k}: igual ao inglês: {en[:60]!r}')
    return errors, warns, trans


def main():
    arg = sys.argv[1] if len(sys.argv) > 1 else 'todos'
    nums = [f'{i:02d}' for i in range(1, 11)] if arg == 'todos' else [f'{int(arg):02d}']
    total_err = 0
    for num in nums:
        errors, warns, trans = check(num)
        total_err += len(errors)
        print(f'== lote {num}: {len(trans)} traduzidas, {len(errors)} erros, {len(warns)} avisos')
        for e in errors[:80]:
            print('  ERRO', e)
        for w in warns[:40]:
            print('  aviso', w)
    sys.exit(1 if total_err else 0)


if __name__ == '__main__':
    main()
