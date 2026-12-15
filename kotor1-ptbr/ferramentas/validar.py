"""Confere a tradução de um lote (ou de todos).

Uso:
  python3 -I ferramentas/validar.py 03        # confere o lote 03 (junta saida/lote_03*.tsv)
  python3 -I ferramentas/validar.py todos     # confere todos os lotes
  python3 -I ferramentas/validar.py teste     # confere saida/lote_teste.tsv (teste dos acentos)
Erros (ERRO) precisam ser corrigidos; avisos (aviso) são para olhar.
"""
import glob
import os
import re
import sys
from collections import Counter

BASE = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
# códigos do jogo (o jogo troca por um valor ou ícone; copiar idêntico). Lista fechada, conferida contra todos os <...> do dialog.tlk:
# <CUSTOMn>, <FullName>, <FirstName>, <abutton>/<whbutton>..., <ActionDown>/<DefaultAction>, <TargetMiddleAct>..., <DEFAULTChg>..., <Equip>, <Pause>.
# Qualquer outro <...> (<Sigh>, <snore>, < Enter text here >) é texto comum e se traduz.
TOKEN = re.compile(r'<(?:CUSTOM\d+|FullName|FirstName|[A-Za-z]*button|[A-Za-z]*Action[A-Za-z]*|[A-Za-z]*Act|[A-Za-z]*Chg|Equip|Pause)>')


def codes(s):
    return TOKEN.findall(s)

# o que a fonte do jogo desenha: ASCII imprimível e as letras acentuadas do Latin-1 (as aspas e o apóstrofo são os retos)
ALLOWED = set(chr(c) for c in range(32, 127)) | set('ÀÁÂÃÄÅÇÈÉÊËÌÍÎÏÑÒÓÔÕÖÙÚÛÜÝàáâãäåçèéêëìíîïñòóôõöùúûüýÿªº')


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


def check(name, src_path, out_paths):
    src = [r for r in read_tsv(src_path) if r[0] is not None]
    errors, warns, trans = [], [], {}
    if not out_paths:
        return [f'lote {name}: nenhum arquivo de saída'], [], {}
    for p in out_paths:
        for k, v, where in read_tsv(p):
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
    if missing and name != 'teste':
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
        if Counter(codes(en)) != Counter(codes(pt)):
            errors.append(f'{k}: códigos <..> diferentes: {codes(en)} -> {codes(pt)}')
        if en.count('\\n') != pt.count('\\n'):
            errors.append(f'{k}: quantidade de \\n diferente ({en.count(chr(92) + "n")} -> {pt.count(chr(92) + "n")})')
        if '\\' in pt.replace('\\n', ''):
            errors.append(f'{k}: barra invertida solta')
        if re.search(r'<[A-Za-z]+/[A-Za-z]+>', pt):
            errors.append(f'{k}: token de gênero <a/b> (o jogo troca pelo gênero do jogador; não funciona em português): reescreva a frase em forma neutra, sem ele')
        for a, b in ('[]', '{}', '()'):
            if en.count(a) != pt.count(a) or en.count(b) != pt.count(b):
                errors.append(f'{k}: quantidade de {a}{b} diferente')
        bad = sorted({c for c in pt if c not in ALLOWED and c != '\\'})
        if bad:
            errors.append(f'{k}: caracteres que a fonte não tem: {bad}')
        body_en = TOKEN.sub('', en)
        letters_en = [c for c in body_en if c.isalpha()]
        if len(letters_en) > 3 and all(c.isupper() for c in letters_en):
            low = [c for c in TOKEN.sub('', pt) if c.isalpha() and c.islower()]
            if low:
                warns.append(f'{k}: original em MAIÚSCULAS, tradução tem minúsculas: {pt[:50]!r}')
        if len(en) <= 25 and len(pt) > max(len(en) * 1.6, len(en) + 8):
            warns.append(f'{k}: rótulo curto ficou longo ({len(en)} -> {len(pt)}): {en!r} -> {pt!r}')
        if pt == en and len(en.split()) >= 3:
            warns.append(f'{k}: igual ao inglês: {en[:60]!r}')
    return errors, warns, trans


def main():
    arg = sys.argv[1] if len(sys.argv) > 1 else 'todos'
    T = os.path.join(BASE, 'traducao')
    if arg == 'teste':
        jobs = [('teste', None)]
    elif arg == 'todos':
        jobs = [(os.path.basename(p)[5:-4], p) for p in sorted(glob.glob(os.path.join(T, 'lotes', 'lote_[0-9]*.tsv')))]
    else:
        jobs = [(f'{int(arg):02d}', os.path.join(T, 'lotes', f'lote_{int(arg):02d}.tsv'))]
    total_err = 0
    for name, src in jobs:
        if name == 'teste':  # o teste confere contra todos os lotes juntos
            tmp = [r for p in sorted(glob.glob(os.path.join(T, 'lotes', 'lote_[0-9]*.tsv'))) for r in read_tsv(p)]
            src_path = os.path.join(T, 'saida', '.lotes-todos.tmp')
            open(src_path, 'w', encoding='utf-8').write(''.join(f'{k}\t{v}\n' for k, v, _ in tmp))
            outs = [os.path.join(T, 'saida', 'lote_teste.tsv')] if os.path.exists(os.path.join(T, 'saida', 'lote_teste.tsv')) else []
            errors, warns, trans = check('teste', src_path, outs)
            os.remove(src_path)
        else:
            errors, warns, trans = check(name, src, sorted(glob.glob(os.path.join(T, 'saida', f'lote_{name}*.tsv'))))
        total_err += len(errors)
        print(f'== lote {name}: {len(trans)} traduzidas, {len(errors)} erros, {len(warns)} avisos')
        for e in errors[:80]:
            print('  ERRO', e)
        for w in warns[:40]:
            print('  aviso', w)
    sys.exit(1 if total_err else 0)


if __name__ == '__main__':
    main()
