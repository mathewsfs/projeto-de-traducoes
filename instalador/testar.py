"""Roda os autotestes (teste_*.py) das pastas dadas: python3 -I -B instalador/testar.py [pasta...]"""
import glob
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))


def main(dirs):
    failed = []
    for path in sorted(p for d in dirs for p in glob.glob(os.path.join(ROOT, d, 'teste_*.py'))):
        print(f'== {os.path.relpath(path, ROOT)}', flush=True)
        if subprocess.run([sys.executable, '-I', '-B', '-X', 'utf8', path]).returncode:
            failed.append(os.path.basename(path))
    if failed:
        sys.exit('FALHOU: ' + ', '.join(failed))


if __name__ == '__main__':
    main(sys.argv[1:] or ['instalador'])
