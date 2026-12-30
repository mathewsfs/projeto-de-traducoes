"""Roda os autotestes (teste_*.py) das pastas dadas: python3 -I -B instalador/testar.py [pasta...]"""
import glob
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))


def main(dirs):
    failed, tests = [], []
    for d in dirs:
        folder = os.path.join(ROOT, d)
        if not os.path.isdir(folder):
            sys.exit(f'FALHOU: a pasta {d} não existe')
        found = glob.glob(os.path.join(glob.escape(folder), 'teste_*.py'))
        if not found:
            print(f'== nenhum teste em {d}', flush=True)
        tests += found
    if not tests:
        sys.exit('FALHOU: Nenhum teste rodou')
    for path in sorted(tests):
        # relpath só dentro do projeto: no Windows ele estoura entre discos diferentes
        print(f'== {os.path.relpath(path, ROOT) if path.startswith(ROOT + os.sep) else path}', flush=True)
        if subprocess.run([sys.executable, '-I', '-B', '-X', 'utf8', path]).returncode:
            failed.append(os.path.basename(path))
    if failed:
        sys.exit('FALHOU: ' + ', '.join(failed))


if __name__ == '__main__':
    main(sys.argv[1:] or ['instalador'])
