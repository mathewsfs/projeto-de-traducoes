"""Extrai o texto do dialog.tlk original para traducao/ingles.tsv e divide as frases únicas em lotes.

Uso: python3 -I ferramentas/extrair.py [dialog.tlk] [--chars 60000]
Sem argumento usa a cópia original guardada pelo instalador, ou o jogo (se ainda estiver em inglês).
  traducao/ingles.tsv         id<TAB>texto, um por entrada com texto (quebra de linha vira \\n)
  traducao/lotes/lote_NN.tsv  chave uNNNNN<TAB>frase única (sem espaços nas pontas), na ordem em que aparece no jogo,
                              para as falas da mesma conversa ficarem juntas no mesmo lote
"""
import glob
import os
import sys

BASE = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))
sys.path.insert(0, os.path.join(BASE, 'ferramentas'))
import tlk  # noqa: E402

GAME = os.environ.get('KOTOR1_DIR', os.path.expanduser('~/Games/Heroic/Star Wars Knights of the Old Republic'))
ORIGINAL = os.path.expanduser('~/.local/share/kotor1-ptbr/original/dialog.tlk')


def esc(text):
    assert '\\' not in text and '\t' not in text and '\r' not in text
    return text.replace('\n', '\\n')


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    chars = int(sys.argv[sys.argv.index('--chars') + 1]) if '--chars' in sys.argv else 60000
    if '--chars' in sys.argv:
        args = [a for a in args if a != str(chars)]
    path = args[0] if args else (ORIGINAL if os.path.exists(ORIGINAL) else os.path.join(GAME, 'dialog.tlk'))
    _, rows = tlk.read(open(path, 'rb').read())
    T = os.path.join(BASE, 'traducao')
    unique, order = {}, []
    with open(os.path.join(T, 'ingles.tsv'), 'w', encoding='utf-8') as out:
        for i, r in enumerate(rows):
            if not r['text']:
                continue
            out.write(f'{i}\t{esc(r["text"])}\n')
            s = esc(r['text']).strip()
            if s and s not in unique:
                unique[s] = f'u{len(order):05d}'
                order.append(s)
    for old in glob.glob(os.path.join(T, 'lotes', 'lote_*.tsv')):
        os.remove(old)
    batches, cur, size = [], [], 0
    for s in order:
        if cur and size + len(s) > chars:
            batches.append(cur)
            cur, size = [], 0
        cur.append(s)
        size += len(s)
    batches.append(cur)
    for n, b in enumerate(batches, 1):
        with open(os.path.join(T, 'lotes', f'lote_{n:02d}.tsv'), 'w', encoding='utf-8') as out:
            for s in b:
                out.write(f'{unique[s]}\t{s}\n')
    print(f'{sum(1 for r in rows if r["text"])} entradas com texto, {len(order)} frases únicas, '
          f'{len(batches)} lotes de até {chars} caracteres (média {len(order) // len(batches)} frases)')


if __name__ == '__main__':
    main()
