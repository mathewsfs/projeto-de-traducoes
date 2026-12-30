"""Autoteste do testar.py e do comando kotor1-ptbr: python3 -I -B instalador/teste_testar.py"""
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.realpath(__file__)))


def run(*args, env=None):
    done = subprocess.run([sys.executable, '-I', '-B', '-X', 'utf8', *args], capture_output=True, encoding='utf-8',
                          env=env)
    return done.returncode, done.stdout + done.stderr


runner = os.path.join(ROOT, 'instalador', 'testar.py')
with tempfile.TemporaryDirectory() as root:
    empty, full = os.path.join(root, 'vazia'), os.path.join(root, 'cheia')
    os.makedirs(empty)
    os.makedirs(full)
    open(os.path.join(full, 'teste_x.py'), 'w').write('')
    code, out = run(runner, full, empty)
    assert code == 0 and 'nenhum teste em' in out and 'vazia' in out, out
    code, out = run(runner, full, os.path.join(root, 'nada'))
    assert code and 'não existe' in out, out
    code, out = run(runner, empty)
    assert code and 'Nenhum teste rodou' in out, out

# na esteira, o teste da janela não pode se pular por falta de tkinter
window = os.path.join(ROOT, 'instalador', 'teste_janela.py')
no_tk = 'import sys, runpy; sys.modules["tkinter"] = None; runpy.run_path(sys.argv[1], run_name="__main__")'
plain = {k: v for k, v in os.environ.items() if k != 'CI'}
code, out = run('-c', no_tk, window, env=plain)
assert code == 0 and 'pulado' in out, out
code, out = run('-c', no_tk, window, env={**plain, 'CI': 'true'})
assert code, 'na esteira, sem tkinter é falha'

# E2: o comando do KOTOR usa a cópia do Heroic, mesmo com o jogo também na Steam, e diz qual pasta usou
if os.name != 'nt':
    with tempfile.TemporaryDirectory() as home:
        steam = os.path.join(home, '.local/share/Steam/steamapps')
        heroic = os.path.join(home, 'Games/Heroic/Star Wars Knights of the Old Republic')
        for folder in (os.path.join(steam, 'common/swkotor'), heroic):
            os.makedirs(folder)
            for name in ('dialog.tlk', 'swkotor.exe'):
                open(os.path.join(folder, name), 'wb').write(b'falso')
        open(os.path.join(steam, 'libraryfolders.vdf'), 'w').write('')
        env = {k: v for k, v in os.environ.items() if k != 'KOTOR1_DIR'}
        command = os.path.join(ROOT, 'kotor1-ptbr', 'kotor1-ptbr')
        code, out = run(command, 'status', env={**env, 'HOME': home})
        assert code == 0 and f'Pasta do jogo: {heroic}' in out, out
        chosen = os.path.join(steam, 'common/swkotor')
        code, out = run(command, 'status', env={**env, 'HOME': home, 'KOTOR1_DIR': chosen})
        assert f'Pasta do jogo: {chosen}' in out, out

print('ok: testar.py não passa calado e o comando do KOTOR diz a pasta que usa')
